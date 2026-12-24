//! Start (step 1) of the Shape (SH-1, SH-1a): the cards add and remove refuges in the plane;
//! nothing here starts an entry of its own.
use super::overview::StartFrom;
use super::{CreateModel, menu};
use crate::dashboard::format::Dating;

impl CreateModel {
    /// A preset card on Start: add that preset's refuge (SH-1a) when the Shape has none of it,
    /// else remove that refuge only (its people stay). `Err` is the text of why not (RF-S1 at 8
    /// refuges, or a preset that cannot be chosen, with nothing changed).
    pub fn start_toggle_preset(&mut self, name: &str) -> Result<(), String> {
        let preset = self
            .offered_presets()
            .into_iter()
            .find(|p| *p == name)
            .ok_or_else(|| refugium_words::create::no_refuge_is_called(name))?;
        if let Some(r) = self
            .plane
            .refuges
            .iter()
            .find(|r| r.catalog == Some(preset))
            .map(|r| r.id)
        {
            self.remove_refuge(r);
            return Ok(());
        }
        let title = super::cards::preset_card(preset, Dating::Unknown)
            .map(|c| c.title)
            .unwrap_or_else(|| self.default_new_name());
        let title = if self.plane.name_check(&title, None).is_none() {
            title
        } else {
            self.default_new_name()
        };
        self.add_refuge_as(&title, StartFrom::Preset(preset), menu::Band::Middle)
            .map(|_| ())
    }

    /// "Build my own" on Start: add one empty own refuge and stay on Start.
    pub fn start_build_my_own(&mut self) -> Result<menu::RefugeId, String> {
        let name = self.default_new_name();
        self.add_refuge_as(&name, StartFrom::BuildMyOwn, menu::Band::Middle)
    }

    /// Why Start's add control `name` (a preset card, or the Build my own card) is disabled.
    pub fn start_add_reason(&self, name: &str) -> Option<&'static str> {
        let added = self
            .plane
            .refuges
            .iter()
            .any(|r| r.catalog.is_some_and(|c| c == name));
        if added {
            return None;
        }
        super::preset_refusal(name).or_else(|| self.add_gate())
    }

    /// The title of the list of the refuges added so far.
    pub fn start_list_title(&self) -> &'static str {
        refugium_words::create::REFUGES_IN_THIS_REFUGIUM
    }
}
