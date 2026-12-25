//! A preset's refuge as the plane holds it (SH-1a): the catalog's paths, its signers filled by
//! first use across the catalog refuges already in the Shape.
use super::{CreateModel, Role, SlotTable, menu};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Signer {
    SoloOwner,
    Owner(u8),
    RelativeHeir,
    DeadlineHeir,
}

fn signers(preset: &str) -> &'static [Signer] {
    use Signer::{DeadlineHeir, Owner, RelativeHeir, SoloOwner};
    match preset.strip_suffix("-tr").unwrap_or(preset) {
        "owner-heir" => &[SoloOwner, DeadlineHeir],
        "2of3-heir" => &[Owner(1), Owner(2), Owner(3), DeadlineHeir],
        "3of5-2heirs" => &[
            Owner(1),
            Owner(2),
            Owner(3),
            Owner(4),
            Owner(5),
            RelativeHeir,
            DeadlineHeir,
        ],
        _ => refugium_words::create::only_named_preset_cards_have_signers(),
    }
}

/// Rewrite complete @ tokens, including multi-digit seats.
pub(super) fn remap_template(template: &str, seats: &[usize]) -> Option<String> {
    use std::fmt::Write;
    let mut parts = template.split('@');
    let mut out = parts.next()?.to_owned();
    for part in parts {
        let end = part.bytes().take_while(u8::is_ascii_digit).count();
        let seat = seats.get(part[..end].parse::<usize>().ok()?)?;
        write!(out, "@{seat}{}", &part[end..]).ok()?;
    }
    Some(out)
}

impl CreateModel {
    /// SH-1a: add preset `preset`'s catalog refuge named `name` to the plane, with its paths
    /// (read-only, `catalog` = the preset), and fill its signers by first use. A signer kind
    /// (Owner(n), SoloOwner, RelativeHeir, DeadlineHeir) already filled in a catalog refuge of
    /// the plane takes that same person; a new kind, taken in signer order, takes the creator
    /// when the creator is on no catalog refuge's path and the kind is an owner kind, else a new
    /// person (Cosigner for an owner kind, Heir for an heir kind). The map is read from the
    /// plane each time; own refuges' people are never reused; nothing new is saved. `None` for
    /// an unknown preset or at the cap, with nothing changed.
    pub(super) fn add_preset_refuge(
        &mut self,
        preset: &'static str,
        band: menu::Band,
        name: &str,
    ) -> Option<menu::RefugeId> {
        let spec = super::overview::preset_paths(preset)?;
        if self.plane.refuges.len() >= menu::plane::MAX_REFUGES {
            return None;
        }
        let kinds = signers(preset);
        // Each signer kind's person in the catalog refuges of the plane, by first use.
        let mut known: Vec<(Signer, super::RowId)> = Vec::new();
        // Everyone on a path of a catalog refuge (the creator is free only when not here).
        let mut on_catalog: Vec<super::RowId> = Vec::new();
        for r in &self.plane.refuges {
            let Some(q) = r.catalog else {
                continue;
            };
            let (qkinds, qspec) = (signers(q), super::overview::preset_paths(q)?);
            for (path, (_, local, _)) in r.paths.iter().zip(qspec) {
                on_catalog.extend(path.people().iter().copied());
                for (who, li) in path.people().iter().zip(local) {
                    let kind = *qkinds.get(li as usize)?;
                    if !known.iter().any(|(k, _)| *k == kind) {
                        known.push((kind, *who));
                    }
                }
            }
        }
        let creator = self
            .people
            .ids()
            .into_iter()
            .find(|i| self.people.has(*i, Role::Creator));
        let r = self.plane.add_named(band, name)?;
        let mut who: Vec<super::RowId> = Vec::new();
        for kind in kinds {
            let found = known.iter().find(|(k, _)| k == kind).map(|(_, p)| *p);
            let id = if let Some(id) = found {
                id
            } else {
                let owner = matches!(kind, Signer::Owner(_) | Signer::SoloOwner);
                let free = creator.filter(|c| owner && !on_catalog.contains(c));
                let id = free.unwrap_or_else(|| {
                    let id = self.people.add();
                    let role = if owner { Role::Cosigner } else { Role::Heir };
                    self.people.tick(id, role, true);
                    id
                });
                on_catalog.push(id);
                known.push((*kind, id));
                id
            };
            who.push(id);
        }
        for (kind, local, keys) in spec {
            let participants = local.iter().map(|i| who[*i as usize]).collect();
            let p = self.plane.add_path(r, kind, participants, None)?;
            self.plane.path_mut(p)?.set_catalog_terms(preset, keys);
            if let super::heir_date::DateAnswer::Take(h) = self.heir_date {
                let path = self.plane.path_mut(p)?;
                if path.catalog_deadline {
                    let _ = path.apply_catalog_value(h);
                }
            }
        }
        // The slot table the pill shows, read before this refuge counts as a preset's.
        let classic = self.slot_table() == SlotTable::Classic;
        self.plane.refuges.last_mut()?.catalog = Some(preset);
        self.plane.set_classic(r, classic);
        // MOH A3: the owner-heir card's rows start named Owner and Heir (a typed name is kept).
        if preset == "owner-heir" {
            for id in who {
                if self.people.name(id).is_empty() {
                    let name = if self.people.has(id, Role::Heir) {
                        "Heir"
                    } else {
                        "Owner"
                    };
                    self.people.set_name(id, name);
                }
            }
        }
        Some(r)
    }
}
