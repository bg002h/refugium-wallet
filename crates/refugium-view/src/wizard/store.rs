//! What the profile's store holds for the wizard at the next start (UI §10.3;
//! plan U3's next-start plate guidance).
//!
//! TODO(plan A2, A9): the per-plate "engraving completed" mark lives in A2's
//! encrypted profile store and survives a restart (A9's persistence test). Until
//! A2 exists the store is a fixture ([`crate::fixtures::wizard`]).

use super::texts;
use super::view::PlateMark;

/// One setup's plate marks, as the store keeps them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredSetup {
    /// The setup code.
    pub code: String,
    /// Every plate's mark.
    pub plates: Vec<PlateMark>,
}

/// The profile store's wizard records.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DraftStore {
    /// Every setup with plate marks.
    pub setups: Vec<StoredSetup>,
}

impl DraftStore {
    /// UI §10.3: at the next start, while a setup has a plate whose engraving
    /// was started in step 6 and is not marked "engraving completed", the
    /// guidance for each such plate; none otherwise (plan U3 Done-when, RC28-M4).
    pub fn next_start_guidance(&self) -> Vec<String> {
        self.setups
            .iter()
            .flat_map(|s| {
                s.plates
                    .iter()
                    .filter(|p| p.unfinished())
                    .map(|p| texts::plate_guidance(&s.code, &p.label))
            })
            .collect()
    }
}
