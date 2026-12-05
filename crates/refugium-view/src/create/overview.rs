//! The overview's model (architect-mrgui-file-handling): a Refugium's refuges as the overview
//! lists them, Check, and the per-refuge rename, delete and add that write nothing themselves
//! (the saveload session writes after them).

use super::menu::derive::{Seats, template};
use super::menu::path::PathKind;
use super::menu::plane::{MAX_REFUGES, Plane};
use super::menu::{self, Band, RefugeId};
use super::{CreateModel, Entry, RowId, preset_entry};
use crate::dashboard::format::Dating;
use refugium_node::node::{Node, NodeState};

/// WORDING FH-26: add disabled for a preset the plane cannot express (the text lives in
/// `saveload::texts`; this is the same constant).
pub use crate::saveload::texts::{FH_18 as DELETE_LAST_REASON, FH_26 as PRESET_CANNOT_ADD};

/// One row of the overview: a refuge (a preset draft has one row, `id` `None`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefugeRow {
    /// The refuge; `None` for a preset draft's one row.
    pub id: Option<RefugeId>,
    /// Its name (a preset draft: the preset's title).
    pub name: String,
    /// The distinct people ticked across its paths (a preset draft: its seats).
    pub keys: usize,
    /// The longest wait among its paths as step 3 prints it; `None` for no wait.
    pub wait: Option<String>,
    /// With no wait: the Not before every path carries (the first path's), as step 3 prints it.
    pub not_before: Option<String>,
    /// Whether it has any path (a preset draft counts as having them).
    pub has_paths: bool,
}

impl RefugeRow {
    /// FH-05: "<name> . <k> keys . <wait> wait" ("1 key"; "no wait"; "no paths yet").
    pub fn text(&self) -> String {
        if !self.has_paths {
            return format!("{} . no paths yet", self.name);
        }
        let keys = if self.keys == 1 {
            "1 key".to_owned()
        } else {
            format!("{} keys", self.keys)
        };
        match &self.wait {
            Some(w) => format!("{} . {keys} . {w} wait", self.name),
            // A preset's one row cannot say when its heirs spend: it states no wait either way.
            None if self.id.is_none() => format!("{} . {keys}", self.name),
            None => match &self.not_before {
                Some(nb) => format!("{} . {keys} . not before {nb}", self.name),
                None => format!("{} . {keys} . no wait", self.name),
            },
        }
    }
}

/// Where a Check item is fixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoesTo {
    /// The Refugium row's Edit, at this step (2 people, 4 keys, 5 ticks, hand-back and node).
    Refugium(u8),
    /// That refuge's Edit, at step 3.
    Refuge(RefugeId),
    /// On the overview itself (add or delete a refuge): no button.
    Overview,
}

/// One thing Check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckItem {
    /// The gate's own text.
    pub text: String,
    /// Where it is fixed.
    pub goes_to: GoesTo,
}

/// What a new refuge starts from (add dialog stage 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartFrom {
    /// A preset the plane expresses exactly.
    Preset(&'static str),
    /// Build my own: an empty refuge.
    BuildMyOwn,
    /// A copy of an existing refuge.
    Copy(RefugeId),
}

/// One path of a preset as the plane would hold it: kind, people, keys.
type PresetPath = (PathKind, Vec<u32>, Option<u32>);

/// The paths of preset `name` as the plane would hold them.
pub(super) fn preset_paths(name: &str) -> Option<Vec<PresetPath>> {
    let base = name.strip_suffix("-tr").unwrap_or(name);
    Some(match base {
        "owner-heir" => vec![
            (PathKind::Multisig, vec![0], None),
            (PathKind::PrimaryHeir, vec![1], None),
        ],
        "2of3-heir" => vec![
            (PathKind::Multisig, vec![0, 1, 2], Some(2)),
            (PathKind::PrimaryHeir, vec![3], None),
        ],
        "3of5-2heirs" => vec![
            (PathKind::Multisig, vec![0, 1, 2, 3, 4], Some(3)),
            (PathKind::PrimaryHeir, vec![5], None),
            (PathKind::SecondaryHeir, vec![6], None),
        ],
        _ => return None,
    })
}

impl CreateModel {
    /// The overview's refuge rows, in plane order (a preset draft: one row named by the preset's
    /// title).
    pub fn overview_rows(&self) -> Vec<RefugeRow> {
        if self.entry == Entry::Preset {
            return self
                .preset_names()
                .map(|p| {
                    let name = super::cards::preset_card(p, Dating::Unknown)
                        .map_or_else(|| p.to_owned(), |c| c.title);
                    RefugeRow {
                        id: None,
                        name,
                        keys: Self::preset_roles(p).len(),
                        wait: None,
                        not_before: None,
                        has_paths: true,
                    }
                })
                .collect();
        }
        self.plane
            .ordered()
            .into_iter()
            .map(|r| {
                let mut people: Vec<RowId> = Vec::new();
                for p in &r.paths {
                    for x in p.people() {
                        if !people.contains(x) {
                            people.push(*x);
                        }
                    }
                }
                let wait = r
                    .paths
                    .iter()
                    .filter_map(|p| p.wait_phrase_of(self.now))
                    .max_by_key(|(secs, _)| *secs)
                    .map(|(_, text)| text);
                // Every path locked by a Not before: no path spends at once.
                let nbs: Vec<String> = r
                    .paths
                    .iter()
                    .filter_map(|p| p.nb_phrase_of(self.now))
                    .collect();
                let not_before =
                    (wait.is_none() && !r.paths.is_empty() && nbs.len() == r.paths.len())
                        .then(|| nbs[0].clone());
                RefugeRow {
                    id: Some(r.id),
                    name: r.name.clone(),
                    keys: people.len(),
                    wait,
                    not_before,
                    has_paths: !r.paths.is_empty(),
                }
            })
            .collect()
    }

    /// The names of the seats whose key record deleting refuge `id` would clear (found on a
    /// copy, so nothing changes here); `None` when it clears none or cannot be deleted.
    pub fn delete_clears_seats(&self, id: RefugeId) -> Option<String> {
        let mut after = self.clone();
        after.cleared = None;
        after.delete_refuge(id).ok()?;
        after.cleared_seat_names().filter(|n| !n.is_empty())
    }

    /// FH-03's line: "<n> people . epoch length <blocks> (<seconds>)": the epoch is a fixed
    /// constant of the build (menu/derive.rs), shown read-only (D16).
    pub fn refugium_line(&self) -> String {
        let n = if self.entry == Entry::BuildMyOwn {
            self.people.ids().len()
        } else {
            self.rows.len()
        };
        let who = if n == 1 {
            "1 person".to_owned()
        } else {
            format!("{n} people")
        };
        let blocks = menu::derive::DELTA_BLOCKS_LINE.trim_start_matches("delta-blocks ");
        let secs = menu::derive::DELTA_SECONDS_LINE.trim_start_matches("delta-seconds ");
        format!(
            "{who} . epoch length {} blocks ({} seconds)",
            menu::path::commas(blocks.parse().unwrap_or(0)),
            menu::path::commas(secs.parse().unwrap_or(0)),
        )
    }

    /// The first name rule `name` breaks as a refuge's name, the duplicate rule against every
    /// refuge but `except`.
    pub fn refuge_name_check(&self, name: &str, except: Option<RefugeId>) -> Option<String> {
        self.plane.name_check(name, except)
    }

    /// Rename refuge `id`: refused with the existing name rules (nothing changes); `Ok(changed)`.
    pub fn rename_refuge(&mut self, id: RefugeId, name: &str) -> Result<bool, String> {
        if self.entry != Entry::BuildMyOwn || !self.plane.ids().contains(&id) {
            return Ok(false);
        }
        if let Some(t) = self.plane.name_check(name, Some(id)) {
            return Err(t);
        }
        let before = self.plane.name(id);
        self.set_refuge_name(id, name);
        Ok(before != name)
    }

    /// Why Delete is disabled (FH-18): the last refuge, or a preset draft's one refuge.
    pub fn delete_gate(&self) -> Option<&'static str> {
        if self.entry == Entry::Preset && !self.extra_presets.is_empty() {
            return Some("To remove a preset, open Start and uncheck it under Add another preset.");
        }
        (self.entry == Entry::Preset || self.plane.ids().len() <= 1).then_some(DELETE_LAST_REASON)
    }

    /// Delete refuge `id` (as `remove_refuge`: the plane change clears the keys it clears).
    pub fn delete_refuge(&mut self, id: RefugeId) -> Result<(), &'static str> {
        if let Some(why) = self.delete_gate() {
            return Err(why);
        }
        if !self.plane.ids().contains(&id) {
            return Ok(());
        }
        self.remove_refuge(id);
        Ok(())
    }

    /// The text of preset `name` as the plane would write it, or `None` for a preset with no
    /// plane form (the parity row compares it with `TEMPLATE_PRESETS`).
    pub fn preset_plane_text(name: &str) -> Option<String> {
        let spec = preset_paths(name)?;
        let mut plane = Plane::default();
        let id = plane.add(Band::Middle)?;
        let mut seats = Seats::default();
        for (kind, people, keys) in spec {
            let ids: Vec<RowId> = people.iter().map(|n| RowId(*n)).collect();
            let at: Vec<usize> = people.iter().map(|n| *n as usize).collect();
            let p = plane.add_path(id, kind, ids, None)?;
            if let Some(k) = keys {
                plane.path_mut(p)?.set_keys(k);
            }
            seats.paths.push(at);
        }
        let r = plane.ordered().into_iter().next()?;
        Some(template(r, &seats, 0, 0, 0))
    }

    /// The presets the plane cannot express exactly: they are not offered in the add dialog.
    pub fn presets_not_offered(&self) -> Vec<&'static str> {
        self.offered_presets()
            .into_iter()
            .filter(|p| {
                Self::preset_plane_text(p).as_deref() != preset_entry(p).map(|(_, t, _)| *t)
            })
            .collect()
    }

    /// Why "+ Add a refuge" is disabled, the first that applies: a preset draft whose preset
    /// the plane cannot express (FH-26), the cap (CAP_REASON).
    pub fn add_gate(&self) -> Option<&'static str> {
        if self.entry == Entry::Preset {
            // A preset draft converts only when its preset is expressible: none is.
            return self
                .preset
                .is_none_or(|p| {
                    Self::preset_plane_text(p).as_deref() != preset_entry(p).map(|(_, t, _)| *t)
                })
                .then_some(PRESET_CANNOT_ADD);
        }
        (self.plane.ids().len() >= MAX_REFUGES).then_some(menu::CAP_REASON)
    }

    /// Stage 2's choices: the presets the plane expresses, Build my own, then a copy of each
    /// refuge in plane order.
    pub fn add_choices(&self) -> Vec<StartFrom> {
        let not = self.presets_not_offered();
        let mut v: Vec<StartFrom> = self
            .offered_presets()
            .into_iter()
            .filter(|p| !not.contains(p))
            .map(StartFrom::Preset)
            .collect();
        v.push(StartFrom::BuildMyOwn);
        v.extend(self.plane.ids().into_iter().map(StartFrom::Copy));
        v
    }

    /// "Refuge N": N the refuge count plus one, raised until no refuge has that name.
    pub fn default_new_name(&self) -> String {
        let mut n = self.plane.ids().len() + 1;
        loop {
            let name = format!("Refuge {n}");
            if self.plane.name_check(&name, None).is_none() {
                return name;
            }
            n += 1;
        }
    }

    /// Add the refuge the dialog described (one atomic step): the typed `name`, `from`, and
    /// `band` (a copy keeps its original's). The plane change clears what it clears today.
    pub fn add_refuge_as(
        &mut self,
        name: &str,
        from: StartFrom,
        band: Band,
    ) -> Result<RefugeId, String> {
        if let Some(why) = self.add_gate() {
            return Err(why.to_owned());
        }
        if let Some(t) = self.plane.name_check(name, None) {
            return Err(t);
        }
        let id = match from {
            StartFrom::BuildMyOwn => self.plane.add_named(band, name),
            StartFrom::Copy(src) => self.plane.copy_refuge(src, name),
            StartFrom::Preset(p) => {
                if self.presets_not_offered().contains(&p) {
                    return Err(PRESET_CANNOT_ADD.to_owned());
                }
                None
            }
        };
        let id = id.ok_or_else(|| menu::CAP_REASON.to_owned())?;
        self.plane_changed();
        Ok(id)
    }

    /// The people and refuge items of Check: what a minted file can still show.
    pub fn check_settled(&self) -> Vec<CheckItem> {
        let mut v = Vec::new();
        let bmo = self.entry == Entry::BuildMyOwn;
        let people = if bmo {
            self.people.gate()
        } else {
            self.step2_gate()
        };
        if let Some(text) = people.reason.filter(|_| !people.enabled) {
            v.push(CheckItem {
                text,
                goes_to: GoesTo::Refugium(2),
            });
        }
        if bmo {
            for it in self.refuges_gate_items() {
                let goes_to = it.refuge.map_or(GoesTo::Overview, GoesTo::Refuge);
                v.push(CheckItem {
                    text: it.text,
                    goes_to,
                });
            }
        }
        v
    }

    /// Build my own's step number `n` (2 people, 3 refuges, 4 keys, 5 Check and mint) as this
    /// entry numbers it: a preset has no refuges step, so 4 is 3 and 5 is 4.
    pub fn step_for(&self, n: u8) -> u8 {
        if self.entry == Entry::BuildMyOwn || n < 4 {
            n
        } else {
            n - 1
        }
    }

    /// Every check Mint would run, all of them and not only the first, in the gate's order; a
    /// minted file (`minted`) lists only the people and refuge items, which it can still have.
    /// The running-job line is not a problem and is skipped. Writes nothing.
    pub fn check_all(&self, node: &Node, minted: bool) -> Vec<CheckItem> {
        let mut v = Vec::new();
        let bmo = self.entry == Entry::BuildMyOwn;
        if !minted
            && bmo
            && self.any_make(menu::seeds::Make::is_sitting)
            && self.sitting.read.is_none()
        {
            v.push(CheckItem {
                text: super::W2_M_01.to_owned(),
                goes_to: GoesTo::Refugium(5),
            });
        }
        v.extend(self.check_settled());
        if minted {
            return v;
        }
        if !self.sibling {
            v.push(CheckItem {
                text: if bmo {
                    menu::BMO_MINT_WAITS_OTHER_CARDS
                } else {
                    super::MINT_WAITS_OTHER_CARDS
                }
                .to_owned(),
                goes_to: GoesTo::Refugium(5),
            });
        }
        if self.first_word_checks().iter().any(|c| !c.ticked) {
            v.push(CheckItem {
                text: super::MINT_WAITS_FIRST_WORDS.to_owned(),
                goes_to: GoesTo::Refugium(5),
            });
        }
        // Key records and a synced node share one text in the gate; one line says it, where the
        // holder can act first (the keys at step 4, else the node at step 5).
        if !self.all_records() {
            v.push(CheckItem {
                text: super::mint_waits(node.state().name()),
                goes_to: GoesTo::Refugium(4),
            });
        } else if node.state() != &NodeState::Synced {
            v.push(CheckItem {
                text: super::mint_waits(node.state().name()),
                goes_to: GoesTo::Refugium(5),
            });
        }
        v
    }
}
