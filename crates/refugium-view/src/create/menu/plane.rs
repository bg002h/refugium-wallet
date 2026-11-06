//! Build my own's plane (S4-4): bands, refuges, their names.

use super::{Band, RefugeId};

/// The most refuges one card holds (mr's 8 shapes).
pub const MAX_REFUGES: usize = 8;

/// One refuge.
#[derive(Clone, Debug)]
pub struct Refuge {
    pub(crate) id: RefugeId,
    pub(crate) band: Band,
    pub(crate) name: String,
}

/// The refuges of the card.
#[derive(Clone, Debug, Default)]
pub struct Plane {
    /// In the order added.
    refuges: Vec<Refuge>,
    next_id: u32,
}

impl Plane {
    /// The refuges in plane order: by band, then the order added.
    pub fn ordered(&self) -> Vec<&Refuge> {
        let mut v: Vec<&Refuge> = self.refuges.iter().collect();
        v.sort_by_key(|r| r.band);
        v
    }

    /// The ids in plane order.
    pub fn ids(&self) -> Vec<RefugeId> {
        self.ordered().into_iter().map(|r| r.id).collect()
    }

    fn get(&self, id: RefugeId) -> Option<&Refuge> {
        self.refuges.iter().find(|r| r.id == id)
    }

    /// The default name in `band`: the first of "<band>", "<band> 2", ... no
    /// refuge on the card is named.
    fn default_name(&self, band: Band) -> String {
        let title = band.title();
        std::iter::once(title.to_owned())
            .chain((2u32..).map(|n| format!("{title} {n}")))
            .find(|n| !self.refuges.iter().any(|r| &r.name == n))
            .unwrap_or_else(|| title.to_owned())
    }

    /// Add an empty refuge to `band`; `None` at the cap.
    pub fn add(&mut self, band: Band) -> Option<RefugeId> {
        if self.refuges.len() >= MAX_REFUGES {
            return None;
        }
        let id = RefugeId(self.next_id);
        self.next_id += 1;
        let name = self.default_name(band);
        self.refuges.push(Refuge { id, band, name });
        Some(id)
    }

    /// A refuge's name as typed.
    pub fn name(&self, id: RefugeId) -> String {
        self.get(id).map(|r| r.name.clone()).unwrap_or_default()
    }

    /// Type a refuge's name; whether it changed.
    pub fn set_name(&mut self, id: RefugeId, name: &str) -> bool {
        match self.refuges.iter_mut().find(|r| r.id == id) {
            Some(r) if r.name != name => {
                r.name = name.to_owned();
                true
            }
            _ => false,
        }
    }

    /// The first name rule the refuge's name breaks.
    pub fn name_refusal(&self, id: RefugeId) -> Option<String> {
        let name = self.get(id)?.name.as_str();
        if name.is_empty() {
            return Some(super::NAME_EMPTY.to_owned());
        }
        if name.chars().count() > 40 {
            return Some(super::NAME_LONG.to_owned());
        }
        if name.trim() != name {
            return Some(super::NAME_OUTER_SPACE.to_owned());
        }
        if name.chars().any(char::is_control) {
            return Some(super::NAME_CONTROL.to_owned());
        }
        let ordered = self.ordered();
        let at = ordered.iter().position(|r| r.id == id)?;
        if ordered[..at].iter().any(|r| r.name == name) {
            return Some(crate::wizard::texts::fill(
                super::NAME_DUPLICATE,
                &[("<name>", name)],
            ));
        }
        None
    }
}
