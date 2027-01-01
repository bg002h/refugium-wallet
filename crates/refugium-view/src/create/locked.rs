//! Warning G. The acknowledgment belongs to the warning shown on this card,
//! independently of Warning F, the saved draft and the bytes approved by mr.
use super::{
    CreateModel,
    menu::{
        RefugeId,
        checks::{Item, nobody_can_move},
        path::{Field, NbMode, Path, PathKind, join_names},
        plane::Refuge,
    },
};
use refugium_words::create as words;

/// Each clock is a separate axis. In particular, a preset height is not
/// comparable to a number of blocks counted from Mint.
fn terms(p: &Path, now: u64) -> [u64; 5] {
    let mut t = [0; 5];
    if let Some(value) = p.after_value(0, now) {
        let i = if p.catalog_deadline {
            1
        } else if p.nb_mode == NbMode::Date {
            2
        } else {
            0
        };
        t[i] = value;
    }
    t[3 + usize::from(p.wait_unit_is_days())] =
        u64::from(p.wait_raw(Field::Wait, now).unwrap_or(0));
    t
}

pub(super) fn locked(r: &Refuge, now: u64) -> bool {
    !r.paths.is_empty() && r.paths.iter().all(|p| terms(p, now) != [0; 5])
}

impl CreateModel {
    fn locked_basis(&self, r: &Refuge) -> Option<String> {
        if !locked(r, self.now) {
            return None;
        }
        let all: Vec<_> = r.paths.iter().map(|p| terms(p, self.now)).collect();
        let mut first = Vec::new();
        for (p, t) in r.paths.iter().zip(&all) {
            if all
                .iter()
                .any(|s| s != t && s.iter().zip(t).all(|(a, b)| a <= b))
            {
                continue;
            }
            let title = |id| self.people.title(id);
            let line = if p.kind() == PathKind::Decaying {
                let names = p.people().iter().map(|&id| title(id)).collect::<Vec<_>>();
                format!(
                    "{} of {}, {}",
                    p.keys(),
                    join_names(&names),
                    p.first_when(self.now)
                )
            } else {
                let summary = p.summary(&title, self.now);
                summary
                    .split_once(": ")
                    .map_or(summary.clone(), |(_, s)| s.to_owned())
            };
            first.push(line);
        }
        let mut names = first.join("; or ");
        if first.len() > 1 {
            names.push_str(", whichever comes first");
        }
        let mut text = words::LW_20.to_owned();
        if r.catalog.is_some()
            && let Some(i) = r
                .paths
                .iter()
                .position(|p| !matches!(p.kind(), PathKind::PrimaryHeir | PathKind::SecondaryHeir))
        {
            text.truncate(text.rfind("To be able")?);
            text += &words::LW_26.replace("{n}", &(i + 1).to_string());
        }
        Some(text.replace("{firsts}", &names))
    }
    /// Last amber warning on the card, with its long-date reminder if applicable.
    pub fn locked_warning(&self, id: RefugeId) -> Option<String> {
        let r = self.plane.get(id)?;
        let mut text = self.locked_basis(r)?;
        if nobody_can_move(r, self.now).is_some() {
            text += words::LOCKED_FAR;
        }
        Some(text)
    }
    /// Whether this exact warning was acknowledged in this session.
    pub fn locked_ticked(&self, id: RefugeId) -> bool {
        self.locked_ticks.iter().any(|(r, b)| {
            *r == id
                && self
                    .plane
                    .get(id)
                    .and_then(|x| self.locked_basis(x))
                    .as_ref()
                    == Some(b)
        })
    }
    /// Changing the mark does not change the approved plan or regenerate keys.
    pub fn set_locked_tick(&mut self, id: RefugeId, on: bool) {
        self.locked_ticks.retain(|(r, _)| *r != id);
        if on && let Some(b) = self.plane.get(id).and_then(|r| self.locked_basis(r)) {
            self.locked_ticks.push((id, b));
        }
    }
    pub(super) fn drop_old_locked_ticks(&mut self) {
        self.locked_ticks = std::mem::take(&mut self.locked_ticks)
            .into_iter()
            .filter(|(id, b)| {
                self.plane
                    .get(*id)
                    .and_then(|r| self.locked_basis(r))
                    .as_ref()
                    == Some(b)
            })
            .collect();
    }
    pub(crate) fn tick_every_lock(&mut self) {
        for id in self.plane.ids() {
            self.set_locked_tick(id, true);
        }
    }
    pub(super) fn locked_items(&self) -> Vec<Item> {
        if self.minted.is_some() || self.retained_offline_approval().is_some() {
            return Vec::new();
        }
        self.plane
            .ordered()
            .into_iter()
            .filter(|r| locked(r, self.now) && !self.locked_ticked(r.id))
            .map(|r| Item {
                n: 17,
                text: words::LW_22.replace("{refuge}", &r.name),
                refuge: Some(r.id),
                path: None,
            })
            .collect()
    }
}
