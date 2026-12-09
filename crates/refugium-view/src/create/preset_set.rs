//! Named presets in one card. Share corresponding quorum keys and heirs with
//! the same lock. Allocate card seats in first-use order, as the codec requires.
use super::{CreateModel, Entry, Role, SlotTable, cards, menu, preset_entry, seats};
use crate::dashboard::format::Dating;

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
        _ => unreachable!("only named preset cards have signers"),
    }
}

#[derive(Debug, Clone)]
pub(super) struct Layout {
    signers: Vec<Signer>,
    shapes: Vec<(&'static str, Vec<usize>)>,
}

impl Layout {
    fn new(names: impl Iterator<Item = &'static str>) -> Self {
        let mut signers = Vec::new();
        let mut shapes = Vec::new();
        for name in names {
            let mapping = signers_for_shape(name, &mut signers);
            shapes.push((name, mapping));
        }
        Self { signers, shapes }
    }

    pub(super) fn shape_seats(&self, k: usize) -> Vec<usize> {
        let mut seats = self
            .shapes
            .get(k)
            .map(|(_, s)| s.clone())
            .unwrap_or_default();
        seats.sort_unstable();
        seats
    }

    fn roles(&self) -> Vec<super::Role> {
        use super::Role;
        let owners = self
            .signers
            .iter()
            .filter(|s| matches!(s, Signer::Owner(_) | Signer::SoloOwner))
            .count();
        let mut roles = vec![Role::Creator];
        roles.extend(std::iter::repeat_n(
            Role::Cosigner,
            owners.saturating_sub(1),
        ));
        roles.extend(std::iter::repeat_n(Role::Heir, self.signers.len() - owners));
        roles
    }

    pub(super) fn len(&self) -> usize {
        self.signers.len()
    }

    pub(super) fn name(&self, seat: usize) -> Option<String> {
        Some(match self.signers.get(seat)? {
            Signer::SoloOwner => "Solo owner".into(),
            Signer::Owner(n) => format!("Quorum key {n}"),
            Signer::RelativeHeir => "Heir after the deposit wait".into(),
            Signer::DeadlineHeir => "Heir after the epoch deadline".into(),
        })
    }

    pub(super) fn heir_refusal(&self, filled: &[usize]) -> Vec<usize> {
        for (name, mapping) in &self.shapes {
            let local = (0..mapping.len())
                .filter(|i| filled.contains(&mapping[*i]))
                .collect::<Vec<_>>();
            let hit = seats::heir_any_time_seats(name, &local);
            if !hit.is_empty() {
                return hit.into_iter().map(|i| mapping[i]).collect();
            }
        }
        Vec::new()
    }

    pub(super) fn file(&self, slot: SlotTable) -> Option<String> {
        let mut blocks = Vec::new();
        for (name, mapping) in &self.shapes {
            let line = if mapping.iter().copied().eq(0..mapping.len()) {
                format!("preset {name}")
            } else {
                let (_, template, _) = preset_entry(name)?;
                format!("template {}", remap_template(template, mapping)?)
            };
            blocks.push(format!(
                "{line}\nslots {}\ndelta-blocks 52560\nname {name}",
                slot.name()
            ));
        }
        Some(blocks.join("\n\n") + "\n")
    }
}

fn signers_for_shape(name: &str, global: &mut Vec<Signer>) -> Vec<usize> {
    signers(name)
        .iter()
        .copied()
        .map(|s| {
            if let Some(i) = global.iter().position(|x| *x == s) {
                i
            } else {
                global.push(s);
                global.len() - 1
            }
        })
        .collect()
}

impl CreateModel {
    pub(super) fn preset_names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.preset
            .into_iter()
            .chain(self.extra_presets.iter().copied())
    }

    pub(super) fn layout(&self) -> Layout {
        Layout::new(self.preset_names())
    }

    pub(super) fn initial_preset_roles(&self) -> Vec<super::Role> {
        if self.extra_presets.is_empty() {
            self.preset
                .map_or_else(|| vec![super::Role::Creator], Self::preset_roles)
        } else {
            self.layout().roles()
        }
    }

    pub(super) fn named_shapes(&self) -> Option<(Layout, SlotTable)> {
        (!self.extra_presets.is_empty()).then(|| (self.layout(), self.slot))
    }

    /// Is this one of the additional presets on the first screen?
    pub fn includes_extra_preset(&self, name: &str) -> bool {
        self.extra_presets.contains(&name)
    }

    /// Add or remove a named shape, retaining seed assignments by signer identity.
    pub fn toggle_extra_preset(&mut self, name: &str) -> bool {
        let Some(p) = self.offered_presets().into_iter().find(|p| *p == name) else {
            return false;
        };
        if self.entry != Entry::Preset || self.preset.is_none() || self.preset == Some(p) {
            return false;
        }
        let old = self.layout();
        let untouched = self.rows_untouched();
        if self.includes_extra_preset(p) {
            self.extra_presets.retain(|x| *x != p);
        } else {
            self.extra_presets.push(p);
        }
        self.apply_selection_change(old, untouched);
        true
    }

    pub(super) fn apply_selection_change(&mut self, old: Layout, untouched: bool) {
        let new = self.layout();
        self.seats = new
            .signers
            .iter()
            .map(|s| {
                old.signers
                    .iter()
                    .position(|x| x == s)
                    .and_then(|i| self.seat_letter(i))
            })
            .collect();
        if untouched {
            self.prefill_rows();
        }
        let cleared = !self.clear_all_keys().is_empty();
        self.step1_changed();
        if cleared {
            self.cleared = Some(super::ClearedNotice::Step1);
        }
    }

    /// Spending authority for this card seat across all selected presets.
    pub fn preset_spends(&self, seat: usize, dating: Dating) -> Option<String> {
        if self.extra_presets.is_empty() {
            return seats::seat_spends(self.preset?, seat, dating);
        }
        let lines = self
            .layout()
            .shapes
            .iter()
            .filter_map(|(p, m)| {
                let local = m.iter().position(|s| *s == seat)?;
                Some(format!("{p}: {}", seats::seat_spends(p, local, dating)?))
            })
            .collect::<Vec<_>>();
        Some(lines.join("\n"))
    }

    pub(super) fn combined_lines(&self, dating: Dating) -> Vec<cards::CardLine> {
        self.preset_names()
            .filter_map(|p| cards::preset_card(p, dating))
            .flat_map(|c| {
                c.lines.into_iter().map(move |mut line| {
                    line.text = format!("{}: {}", c.title, line.text);
                    line
                })
            })
            .collect()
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
    /// Old drafts keep their manual seed and key assignments when editing their policy.
    pub fn is_manual_preset(&self) -> bool {
        self.entry == Entry::Preset && self.preset.is_some() && !self.sitting_preset
    }

    /// The named policy a shared setup started with, while it is still on the card.
    pub(super) fn shared_starting_policy(&self) -> Option<&'static str> {
        (self.entry == Entry::BuildMyOwn && self.sitting_preset)
            .then(|| self.plane.refuges.first()?.catalog)
            .flatten()
    }

    /// A new selection in the live wizard. Historical preset drafts keep their
    /// original, manual seat assignments when simply reopened.
    pub fn select_preset_for_sitting(&mut self, name: &str) -> bool {
        if name == menu::BMO_CARD {
            return self.choose_build_my_own();
        }
        if self.shared_starting_policy() == Some(name)
            || self.preset == Some(name) && self.entry == Entry::Preset
        {
            return true;
        }
        if self.choose_preset(name) {
            self.sitting_preset = true;
            self.current = 1;
            return true;
        }
        false
    }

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
        }
        self.plane.refuges.last_mut()?.catalog = Some(preset);
        self.plane.set_classic(r, self.slot == SlotTable::Classic);
        Some(r)
    }

    /// Keep the catalog's spending policy and its first-use seat numbering.
    /// People, key choices, export and verification then use the shared wizard.
    pub(super) fn materialize_preset(&mut self) -> Option<()> {
        self.preset?;
        let layout = self.layout();
        let mut people = menu::people::People::new();
        let mut plane = menu::plane::Plane::default();
        let mut creator = false;
        for (j, signer) in layout.signers.iter().enumerate() {
            let id = if j == 0 {
                *people.ids().first()?
            } else {
                people.add()
            };
            let role = match signer {
                Signer::Owner(_) | Signer::SoloOwner if !creator => {
                    creator = true;
                    Role::Creator
                }
                Signer::Owner(_) | Signer::SoloOwner => Role::Cosigner,
                Signer::DeadlineHeir | Signer::RelativeHeir => Role::Heir,
            };
            people.tick(id, role, true);
        }
        let ids = people.ids();
        for (name, mapping) in layout.shapes {
            let r = plane.add_named(menu::Band::Middle, name)?;
            for (kind, local, keys) in super::overview::preset_paths(name)? {
                let participants = local
                    .iter()
                    .map(|i| ids.get(*mapping.get(*i as usize)?).copied())
                    .collect::<Option<Vec<_>>>()?;
                let p = plane.add_path(r, kind, participants, None)?;
                plane.path_mut(p)?.set_catalog_terms(name, keys);
            }
            plane.refuges.last_mut()?.catalog = Some(name);
            plane.set_classic(r, self.slot == SlotTable::Classic);
        }
        let cleared = !self.clear_all_keys().is_empty();
        self.entry = Entry::BuildMyOwn;
        self.preset = None;
        self.extra_presets.clear();
        self.people = people;
        self.plane = plane;
        self.letters = Default::default();
        self.makes = Default::default();
        self.sitting = super::sitting::State {
            platform: self.sitting.platform,
            kept_card: std::mem::take(&mut self.sitting.kept_card),
            ..Default::default()
        };
        self.letter_moved = None;
        self.refusal_tip = None;
        self.named.fill(false);
        self.latest_names_consent = false;
        self.plane_notices.clear();
        self.brought_known.clear();
        self.first_words.clear();
        self.sibling = false;
        self.picker = None;
        self.editor = None;
        self.key_ids.clear();
        self.preset_kept = None;
        self.bmo_first_words = None;
        self.consents.fill(false);
        self.sync_seeds();
        for s in self.build_seeds() {
            self.makes.set(s, menu::seeds::Make::Grown);
        }
        self.changed(true);
        if cleared {
            self.cleared = Some(super::ClearedNotice::Step1);
        }
        Some(())
    }
}

#[cfg(test)]
mod shared_sitting_tests {
    use super::*;
    use crate::create::{Level, menu::seeds::Make};
    use refugium_node::node::Tip;
    use serde_json::Value;

    const TIP: Tip = Tip {
        blocks: 900_000,
        mediantime: 1_700_000_000,
    };

    #[test]
    fn preset_sitting_matches_codec_and_defaults_for_all_six_cards() {
        for (name, template, _) in mr_codec::app::create::TEMPLATE_PRESETS {
            let mut m = CreateModel::new();
            m.set_level(Level::Advanced);
            assert!(m.select_preset_for_sitting(name));
            assert!(m.open_step(2));
            let refuge = m.refuges()[0];
            assert_eq!(m.template_text(refuge, TIP), *template);
            assert_eq!(
                m.shapes_text(TIP),
                format!("preset {name}\nslots none\ndelta-blocks 52560\nname {name}\n")
            );
            assert_eq!(m.entry, Entry::BuildMyOwn);
            assert!(
                m.people_gate().enabled && m.refuges_gate().enabled,
                "{name}: {:?}",
                m.refuges_gate()
            );
            let seeds = m.build_seeds();
            assert_eq!(seeds.len(), signers(name).len());
            for (i, s) in seeds.iter().enumerate() {
                assert_eq!(m.seed_make(*s), Some(Make::Grown));
                assert_eq!(m.seed_letter(*s), Some(char::from(b'B' + i as u8)));
            }
            let heir = m.paths(refuge).last().copied().unwrap();
            assert_eq!(
                m.plane.path(heir).unwrap().after_value(TIP.blocks, 0),
                Some(1_260_000)
            );
            assert_eq!(
                m.plane.path(heir).unwrap().after_value(900_900, 0),
                Some(1_260_000)
            );
            if name.starts_with("3of5") {
                let first_heir = m.plane.path(m.paths(refuge)[1]).unwrap();
                assert_eq!(
                    first_heir.older_value(menu::path::Field::Wait, 0),
                    Some(65535)
                );
            }
            m.set_person_name(seeds[0].person, "Owner one");
            m.tick_role(seeds[1].person, Role::Helper, true);
            assert!(m.set_seed_make(seeds[1], Make::Draws));
            assert!(m.set_seed_letter(seeds[1], 'P'));
            let mut saved = CreateModel::new();
            assert!(saved.from_draft(&m.to_draft()));
            assert_eq!(saved.person_name(seeds[0].person), "Owner one");
            assert!(saved.person_roles(seeds[1].person).contains(&Role::Helper));
            assert_eq!(saved.seed_make(seeds[1]), Some(Make::Draws));
            assert_eq!(saved.seed_letter(seeds[1]), Some('P'));
            assert_eq!(saved.shapes_text(TIP), m.shapes_text(TIP));
            assert_eq!(saved.template_text(refuge, TIP), *template);
            assert!(saved.select_preset_for_sitting(name));
            assert_eq!(saved.seed_letter(seeds[1]), Some('P'));
            saved.remove_person(seeds[0].person);
            assert!(saved.people().contains(&seeds[0].person));
            let path = saved.paths(refuge)[0];
            saved.remove_path(path);
            assert_eq!(saved.paths(refuge)[0], path);
            assert!(saved.open_step(3));
        }
    }

    #[test]
    fn preset_sitting_combined_policy_preserves_signer_order_and_draft() {
        let mut m = CreateModel::new();
        m.set_level(Level::Advanced);
        assert!(m.select_preset_for_sitting("2of3-heir-tr"));
        for second in ["owner-heir", "3of5-2heirs", "2of3-heir"] {
            assert!(m.toggle_extra_preset(second));
        }
        let expected = m.layout().file(SlotTable::None).unwrap();
        let layout = m.layout();
        let mut reopened = CreateModel::new();
        assert!(reopened.from_draft(&m.to_draft()));
        assert!(!reopened.open_step(3));
        assert!(reopened.open_step(2));
        assert_eq!(reopened.shapes_text(TIP), expected);
        assert!(
            reopened.refuges_gate().enabled,
            "{:?}",
            reopened.refuges_gate()
        );
        let ids = reopened.people();
        for (r, (_, map)) in reopened.refuges().iter().zip(&layout.shapes) {
            let assigned: Vec<_> = reopened
                .paths(*r)
                .into_iter()
                .flat_map(|p| reopened.path_people(p))
                .collect();
            assert_eq!(assigned, map.iter().map(|i| ids[*i]).collect::<Vec<_>>());
        }
        let before = reopened.refuges()[0];
        let mut altered: Value = serde_json::from_slice(&reopened.to_draft()).unwrap();
        altered["plane"]["refuges"][0]["paths"][0]["keys"] = serde_json::json!(1);
        assert!(!reopened.from_draft(&serde_json::to_vec(&altered).unwrap()));
        assert_eq!(reopened.refuges()[0], before);
    }

    #[test]
    fn preset_sitting_preserves_legacy_manual_draft_on_reopen() {
        let mut legacy = CreateModel::new();
        assert!(legacy.choose_preset("owner-heir"));
        let original = legacy.to_draft();
        let mut m = CreateModel::new();
        assert!(m.from_draft(&original));
        assert!(m.open_step(2));
        assert_eq!(m.entry, Entry::Preset);
    }
}
