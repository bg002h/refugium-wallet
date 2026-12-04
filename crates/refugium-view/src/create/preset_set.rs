//! Named presets in one card. Share corresponding quorum keys and heirs with
//! the same lock. Allocate card seats in first-use order, as the codec requires.
use super::{CreateModel, Entry, SlotTable, cards, preset_entry, seats};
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
                let mut parts = template.split('@');
                let mut out = parts.next().unwrap_or_default().to_owned();
                for part in parts {
                    let end = part
                        .find(|c: char| !c.is_ascii_digit())
                        .unwrap_or(part.len());
                    let local = part[..end].parse::<usize>().ok()?;
                    out.push_str(&format!("@{}{}", mapping.get(local)?, &part[end..]));
                }
                format!("template {out}")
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
