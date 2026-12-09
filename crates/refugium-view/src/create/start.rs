//! Start (step 1) of the Shape (SH-1, SH-1a): the cards add and remove refuges in the plane;
//! nothing here starts an entry of its own.
use super::{CreateModel, menu};

impl CreateModel {
    /// A preset card on Start: add that preset's refuge (SH-1a) when the Shape has none of it,
    /// else remove that refuge only (its people stay). `Err` is the text of why not (RF-S1 at 8
    /// refuges, with nothing changed).
    pub fn start_toggle_preset(&mut self, _name: &str) -> Result<(), String> {
        unimplemented!("RW-1-B: Start's preset card")
    }

    /// "Build my own" on Start: add one empty own refuge and stay on Start.
    pub fn start_build_my_own(&mut self) -> Result<menu::RefugeId, String> {
        unimplemented!("RW-1-B: Start's Build my own")
    }

    /// Why Start's add control `name` (a preset card, or the Build my own card) is disabled.
    pub fn start_add_reason(&self, _name: &str) -> Option<&'static str> {
        unimplemented!("RW-1-B: Start's add controls")
    }

    /// The title of the list of the refuges added so far.
    pub fn start_list_title(&self) -> &'static str {
        unimplemented!("RW-1-B: Start's list title")
    }
}
