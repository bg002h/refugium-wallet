//! Build my own's plane (S4-4): bands, refuges, their names.

use super::path::{Path, PathId, PathKind};
use super::{Band, RefugeId};
use crate::create::RowId;

/// The most refuges one card holds (mr's 8 shapes).
pub const MAX_REFUGES: usize = 8;

/// One refuge.
#[derive(Clone, Debug)]
pub struct Refuge {
    pub(crate) id: RefugeId,
    pub(crate) band: Band,
    pub(crate) name: String,
    /// The exact catalog template, when this refuge was seeded from a preset.
    pub(in crate::create) catalog: Option<&'static str>,
    /// In the order added (the template's order, S4-8).
    pub(crate) paths: Vec<Path>,
    /// Advanced's "Slot table" pill: `classic` when true, else `none`.
    pub(crate) classic: bool,
}

/// The refuges of the card.
#[derive(Clone, Debug, Default)]
pub struct Plane {
    /// In the order added.
    pub(in crate::create) refuges: Vec<Refuge>,
    pub(in crate::create) next_id: u32,
    pub(in crate::create) next_path: u32,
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

    pub(in crate::create) fn get(&self, id: RefugeId) -> Option<&Refuge> {
        self.refuges.iter().find(|r| r.id == id)
    }

    /// The default name in `band`: the first of "<band>", "<band> 2", ... no
    /// refuge on the card is named.
    fn default_name(&self, band: Band) -> String {
        let title = band.title();
        std::iter::once(title.to_owned())
            .chain((2u32..).map(|n| format!("{title} {n}")))
            .take(MAX_REFUGES + 1)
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
        self.refuges.push(Refuge {
            id,
            band,
            name,
            catalog: None,
            paths: Vec::new(),
            classic: false,
        });
        Some(id)
    }

    /// Set a refuge's slot table; whether it changed.
    pub fn set_classic(&mut self, id: RefugeId, classic: bool) -> bool {
        match self.refuges.iter_mut().find(|r| r.id == id) {
            Some(r) if r.classic != classic => {
                r.classic = classic;
                true
            }
            _ => false,
        }
    }

    /// Add an empty refuge named `name` to `band`; `None` at the cap.
    pub fn add_named(&mut self, band: Band, name: &str) -> Option<RefugeId> {
        let id = self.add(band)?;
        self.set_name(id, name);
        Some(id)
    }

    /// Add a copy of refuge `from` named `name`: the same band, slot table and paths, each path
    /// with a new id; the original is not touched. `None` at the cap or for no such refuge.
    pub fn copy_refuge(&mut self, from: RefugeId, name: &str) -> Option<RefugeId> {
        if self.refuges.len() >= MAX_REFUGES {
            return None;
        }
        let src = self.get(from)?.clone();
        let id = RefugeId(self.next_id);
        self.next_id += 1;
        let mut paths = Vec::with_capacity(src.paths.len());
        for p in &src.paths {
            let mut q = p.clone();
            q.id = PathId(self.next_path);
            self.next_path += 1;
            paths.push(q);
        }
        self.refuges.push(Refuge {
            id,
            band: src.band,
            name: name.to_owned(),
            paths,
            catalog: src.catalog,
            classic: src.classic,
        });
        Some(id)
    }

    /// Set every refuge's slot table to none; whether one was classic.
    pub fn clear_classic(&mut self) -> bool {
        let mut any = false;
        for r in &mut self.refuges {
            any |= std::mem::take(&mut r.classic);
        }
        any
    }

    /// Whether a refuge's slot table is classic.
    pub fn classic(&self, id: RefugeId) -> bool {
        self.refuges.iter().any(|r| r.id == id && r.classic)
    }

    /// The refuges of a band, in the order added.
    pub fn band_ids(&self, band: Band) -> Vec<RefugeId> {
        self.refuges
            .iter()
            .filter(|r| r.band == band)
            .map(|r| r.id)
            .collect()
    }

    /// A refuge's band.
    pub fn band(&self, id: RefugeId) -> Option<Band> {
        self.get(id).map(|r| r.band)
    }

    /// Remove a refuge and its paths; whether it existed.
    pub fn remove(&mut self, id: RefugeId) -> bool {
        let n = self.refuges.len();
        self.refuges.retain(|r| r.id != id);
        self.refuges.len() != n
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

    /// The first name rule `name` breaks as a refuge's name, the duplicate rule against every
    /// refuge but `except` (earlier or later in plane order).
    pub fn name_check(&self, name: &str, except: Option<RefugeId>) -> Option<String> {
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
        if self
            .refuges
            .iter()
            .any(|r| Some(r.id) != except && r.name == name)
        {
            return Some(crate::wizard::texts::fill(
                super::NAME_DUPLICATE,
                &[("<name>", name)],
            ));
        }
        None
    }

    /// The paths of a refuge, in the order added.
    pub fn paths(&self, id: RefugeId) -> Vec<PathId> {
        self.get(id)
            .map(|r| r.paths.iter().map(|p| p.id).collect())
            .unwrap_or_default()
    }

    /// A path.
    pub fn path(&self, id: PathId) -> Option<&Path> {
        self.refuges
            .iter()
            .flat_map(|r| &r.paths)
            .find(|p| p.id == id)
    }

    /// A path, to change.
    pub fn path_mut(&mut self, id: PathId) -> Option<&mut Path> {
        self.refuges
            .iter_mut()
            .filter(|r| r.catalog.is_none())
            .flat_map(|r| r.paths.iter_mut())
            .find(|p| p.id == id)
    }

    /// The refuge a path is in.
    pub fn refuge_of(&self, id: PathId) -> Option<RefugeId> {
        self.refuges
            .iter()
            .find(|r| r.paths.iter().any(|p| p.id == id))
            .map(|r| r.id)
    }

    /// A path's number in its refuge, from 1.
    pub fn path_number(&self, id: PathId) -> Option<usize> {
        let r = self.get(self.refuge_of(id)?)?;
        r.paths.iter().position(|p| p.id == id).map(|i| i + 1)
    }

    /// Add a path with its type's defaults to a refuge.
    pub fn add_path(
        &mut self,
        refuge: RefugeId,
        kind: PathKind,
        people: Vec<RowId>,
        wait: Option<u32>,
    ) -> Option<PathId> {
        let id = PathId(self.next_path);
        let r = self.refuges.iter_mut().find(|r| r.id == refuge)?;
        if r.catalog.is_some() {
            return None;
        }
        r.paths.push(Path::new(id, kind, people, wait));
        self.next_path += 1;
        Some(id)
    }

    /// Remove a path; whether it existed.
    pub fn remove_path(&mut self, id: PathId) -> bool {
        let mut gone = false;
        for r in &mut self.refuges {
            if r.catalog.is_some() {
                continue;
            }
            let n = r.paths.len();
            r.paths.retain(|p| p.id != id);
            gone |= r.paths.len() != n;
        }
        gone
    }

    /// Remove every path `person` is on; the refuge names (plane order, each
    /// once) and the count of paths removed.
    pub fn remove_paths_of(&mut self, person: RowId) -> (usize, Vec<String>) {
        let mut count = 0;
        let mut hit: Vec<RefugeId> = Vec::new();
        for r in &mut self.refuges {
            if r.catalog.is_some() {
                continue;
            }
            let n = r.paths.len();
            r.paths.retain(|p| !p.people.contains(&person));
            if r.paths.len() != n {
                count += n - r.paths.len();
                hit.push(r.id);
            }
        }
        let names = self
            .ordered()
            .into_iter()
            .filter(|r| hit.contains(&r.id))
            .map(|r| r.name.clone())
            .collect();
        (count, names)
    }
}
