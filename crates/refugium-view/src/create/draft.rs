//! The Create draft (SPEC_gui_save_load_v0 SL-4, plan D-5, D-6).

use super::CreateModel;

impl CreateModel {
    /// The draft record's bytes: the UTF-8 of the D-6 JSON.
    pub fn to_draft(&self) -> Vec<u8> {
        unimplemented!()
    }

    /// Load `draft` into this model (D-5); `false` (T14) leaves it unchanged.
    #[must_use]
    pub fn from_draft(&mut self, draft: &[u8]) -> bool {
        let _ = draft;
        unimplemented!()
    }

    /// Whether Create has input (SL-0): step 1 has a card chosen.
    pub fn has_input(&self) -> bool {
        unimplemented!()
    }
}
