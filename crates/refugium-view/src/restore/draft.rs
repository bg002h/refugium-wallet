//! The Restore draft (SPEC_gui_save_load_v0 SL-10, D-10): Restore's card
//! strings, card digest, plates, seat checks and the step shown, as records.

use std::time::Duration;

use refugium_node::node::Node;

use super::RestoreModel;
use crate::saveload::format::Record;

impl RestoreModel {
    /// The draft's records: 0x0004 card text, 0x0005 card digest, one 0x0006 per
    /// plate, one 0x0007 per seat check, 0x0008 the step (D-10). The name record is
    /// the saver's.
    pub fn to_draft(&self) -> Vec<Record> {
        unimplemented!()
    }

    /// Load a Restore draft's `records` (D-10); `false` (T14) leaves the model
    /// unchanged.
    #[must_use]
    pub fn from_draft(&mut self, records: &[Record]) -> bool {
        let _ = records;
        unimplemented!()
    }

    /// Load a finished setup's `records` into steps 2 to 4 and open step 5, or
    /// step 3 when it holds no plate (SL-10); `false` (T14) leaves the model
    /// unchanged.
    #[must_use]
    pub fn from_setup(&mut self, records: &[Record]) -> bool {
        let _ = records;
        unimplemented!()
    }

    /// Whether Restore has input (SL-10): any card, digest, plate or seat-check
    /// text.
    pub fn has_input(&self) -> bool {
        unimplemented!()
    }

    /// Check's set id, when step 6 shows Watching at clock value `now` (SL-10's
    /// finishing).
    pub fn watching_set_id(&self, node: &Node, now: Duration) -> Option<String> {
        let _ = (node, now);
        unimplemented!()
    }
}
