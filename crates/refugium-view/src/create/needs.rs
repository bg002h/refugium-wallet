//! Warning F (S4-6): a refuge that nobody can spend from without one certain person, and the tick
//! that Continue waits for.

use super::menu::checks::{Item, NEEDS_TICK, needed_always};
use super::menu::path::join_names;
use super::menu::plane::Refuge;
use super::{CreateModel, menu};
use refugium_words::create as words;

/// A tick that was set, with what it was set for: the refuge, and its people and paths as they
/// were then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Ticked {
    refuge: menu::RefugeId,
    basis: String,
}

/// The tick under a refuge's Warning F.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeedsTick {
    /// Its label.
    pub label: String,
    /// Whether it is set.
    pub ticked: bool,
}

impl CreateModel {
    /// The titles of the people that every way to spend from `r` needs.
    fn needed_names(&self, r: &Refuge) -> Vec<String> {
        needed_always(r, &self.people)
            .into_iter()
            .map(|p| self.people.title(p))
            .collect()
    }

    /// What a tick of `r` is set for: its paths with every field, and its people's titles and roles
    /// (a role decides which seed signs).
    fn needs_basis(&self, r: &Refuge) -> String {
        let people: Vec<_> = r
            .paths
            .iter()
            .flat_map(|p| p.people())
            .map(|p| (self.people.title(*p), self.people.roles(*p)))
            .collect();
        format!("{:?} {people:?}", r.paths)
    }

    fn needs_ticked_for(&self, r: &Refuge) -> bool {
        self.needs_ticked
            .iter()
            .any(|t| t.refuge == r.id && t.basis == self.needs_basis(r))
    }

    /// The tick under Warning F; `None` while the refuge has no such warning.
    pub fn needs_tick(&self, id: menu::RefugeId) -> Option<NeedsTick> {
        let r = self.plane.refuges.iter().find(|r| r.id == id)?;
        let names = self.needed_names(r);
        (!names.is_empty()).then(|| NeedsTick {
            label: words::i_understand_these_coins_need(join_names(&names)),
            ticked: self.needs_ticked_for(r),
        })
    }

    /// Set the tick under Warning F or take it back. It changes nothing of the wallet.
    pub fn set_needs_tick(&mut self, id: menu::RefugeId, on: bool) {
        self.needs_ticked.retain(|t| t.refuge != id);
        if !on || self.needs_tick(id).is_none() {
            return;
        }
        if let Some(r) = self.plane.refuges.iter().find(|r| r.id == id) {
            let basis = self.needs_basis(r);
            self.needs_ticked.push(Ticked { refuge: id, basis });
        }
    }

    /// Set the tick of every refuge that has Warning F: for a model read from an approval, which
    /// is written only once they were set.
    pub(super) fn tick_every_need(&mut self) {
        for id in self.plane.ids() {
            self.set_needs_tick(id, true);
        }
    }

    /// After a change of the people, the keys or the paths: a tick set for something else goes.
    pub(super) fn drop_old_needs_ticks(&mut self) {
        let kept: Vec<Ticked> = self
            .needs_ticked
            .iter()
            .filter(|t| {
                self.plane
                    .refuges
                    .iter()
                    .any(|r| r.id == t.refuge && self.needs_basis(r) == t.basis)
            })
            .cloned()
            .collect();
        self.needs_ticked = kept;
    }

    /// The refuges whose tick is set, for the draft.
    pub(super) fn needs_ticked_ids(&self) -> Vec<u32> {
        self.needs_ticked.iter().map(|t| t.refuge.0).collect()
    }

    /// Step 3's gate: each refuge whose tick is not set, in plane order. A finished setup, whose
    /// card exists, is asked nothing.
    pub(super) fn needs_items(&self) -> Vec<Item> {
        if self.minted.is_some() {
            return Vec::new();
        }
        self.plane
            .ordered()
            .into_iter()
            .filter_map(|r| {
                let tick = self.needs_tick(r.id).filter(|t| !t.ticked)?;
                Some(Item {
                    n: NEEDS_TICK,
                    text: words::read_the_warning_and_tick(&r.name, tick.label),
                    refuge: Some(r.id),
                    path: None,
                })
            })
            .collect()
    }
}
