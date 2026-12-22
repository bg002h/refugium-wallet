//! Build my own's people (S4-3): rows with ticked roles, titles, the gate.

use super::{GATE_CREATOR_ONLY, GATE_DUPLICATE_CASE, GATE_DUPLICATE_EQUAL, HeirPill};
use crate::create::texts::{
    ADD_PARTICIPANT_FIRST, MAKE_CREATOR, NEW_PARTICIPANT, ONLY_ONE_CREATOR, PICK_ROLE,
};
use crate::create::{Gate, HeirCard, Role, RowId};
use crate::wizard::texts::fill;

/// One person's row.
#[derive(Clone, Debug)]
pub struct Person {
    pub(in crate::create) id: RowId,
    pub(in crate::create) name: String,
    /// Ticked, indexed as [`Role::ALL`].
    pub(in crate::create) ticks: [bool; 4],
    /// The number each ticked role took (0 while unticked; unused for the
    /// Creator).
    pub(in crate::create) numbers: [u32; 4],
    pub(in crate::create) heir_card: HeirCard,
}

fn index(role: Role) -> usize {
    Role::ALL.iter().position(|r| *r == role).unwrap_or(0)
}

/// The people of the Build my own entry.
#[derive(Clone, Debug)]
pub struct People {
    pub(in crate::create) rows: Vec<Person>,
    pub(in crate::create) next_id: u32,
}

impl Default for People {
    fn default() -> Self {
        Self::new()
    }
}

impl People {
    /// A new Create: one Creator row.
    pub fn new() -> Self {
        let mut p = People {
            rows: Vec::new(),
            next_id: 0,
        };
        let id = p.add();
        p.tick(id, Role::Creator, true);
        p
    }

    fn row(&self, id: RowId) -> Option<&Person> {
        self.rows.iter().find(|r| r.id == id)
    }

    /// The ids in row order.
    pub fn ids(&self) -> Vec<RowId> {
        self.rows.iter().map(|r| r.id).collect()
    }

    /// Add a row with no role.
    pub fn add(&mut self) -> RowId {
        let id = RowId(self.next_id);
        self.next_id += 1;
        self.rows.push(Person {
            id,
            name: String::new(),
            ticks: [false; 4],
            numbers: [0; 4],
            heir_card: HeirCard::Sealed,
        });
        id
    }

    /// Remove a row; whether it existed.
    pub fn remove(&mut self, id: RowId) -> bool {
        let n = self.rows.len();
        self.rows.retain(|r| r.id != id);
        self.rows.len() != n
    }

    /// The ticked roles, in the fixed order.
    pub fn roles(&self, id: RowId) -> Vec<Role> {
        self.row(id)
            .map(|r| {
                Role::ALL
                    .into_iter()
                    .filter(|x| r.ticks[index(*x)])
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Whether `id` ticks `role`.
    pub fn has(&self, id: RowId, role: Role) -> bool {
        self.row(id).is_some_and(|r| r.ticks[index(role)])
    }

    /// Tick or untick; whether anything changed. Ticking takes the role's
    /// lowest number from 1 no other row holds for it; unticking frees it.
    pub fn tick(&mut self, id: RowId, role: Role, on: bool) -> bool {
        let i = index(role);
        if self.row(id).is_none_or(|r| r.ticks[i] == on) {
            return false;
        }
        let number = if on && role != Role::Creator {
            let taken: Vec<u32> = self
                .rows
                .iter()
                .filter(|r| r.id != id && r.ticks[i])
                .map(|r| r.numbers[i])
                .collect();
            (1u32..).find(|n| !taken.contains(n)).unwrap_or(1)
        } else {
            0
        };
        if let Some(r) = self.rows.iter_mut().find(|r| r.id == id) {
            r.ticks[i] = on;
            r.numbers[i] = number;
        }
        true
    }

    /// Set the name as typed; whether it changed.
    pub fn set_name(&mut self, id: RowId, name: &str) -> bool {
        match self.rows.iter_mut().find(|r| r.id == id) {
            Some(r) if r.name != name => {
                r.name = name.to_owned();
                true
            }
            _ => false,
        }
    }

    /// The name as typed.
    pub fn name(&self, id: RowId) -> String {
        self.row(id).map_or_else(String::new, |r| r.name.clone())
    }

    /// The row title: the name trimmed of outer spaces, else the first role's
    /// label (with its number, but for the Creator), else "New participant".
    pub fn title(&self, id: RowId) -> String {
        let Some(r) = self.row(id) else {
            return String::new();
        };
        let name = r.name.trim();
        if !name.is_empty() {
            return name.to_owned();
        }
        match Role::ALL.into_iter().find(|x| r.ticks[index(*x)]) {
            None => NEW_PARTICIPANT.to_owned(),
            Some(Role::Creator) => Role::Creator.label().to_owned(),
            Some(x) => format!("{} {}", x.label(), r.numbers[index(x)]),
        }
    }

    /// The number a row took with `role` (0 if unticked).
    pub fn number(&self, id: RowId, role: Role) -> u32 {
        self.row(id).map_or(0, |r| r.numbers[index(role)])
    }

    /// The heir card mode of a row.
    pub fn heir_card(&self, id: RowId) -> HeirCard {
        self.row(id).map_or(HeirCard::Sealed, |r| r.heir_card)
    }

    /// Set the heir card mode; whether it changed.
    pub fn set_heir_card(&mut self, id: RowId, mode: HeirCard) -> bool {
        match self.rows.iter_mut().find(|r| r.id == id) {
            Some(r) if r.heir_card != mode => {
                r.heir_card = mode;
                true
            }
            _ => false,
        }
    }

    /// The pills of an Heir row: Sealed, Open, then one Executor pill for each
    /// other row that ticks Executor (never the row itself).
    pub fn heir_pills(&self, id: RowId) -> Vec<HeirPill> {
        if !self.has(id, Role::Heir) {
            return Vec::new();
        }
        let mut v = vec![
            HeirPill {
                card: HeirCard::Sealed,
                label: refugium_words::create::SEALED_2.to_owned(),
            },
            HeirPill {
                card: HeirCard::Open,
                label: refugium_words::create::OPEN_2.to_owned(),
            },
        ];
        for r in &self.rows {
            if r.id != id && r.ticks[index(Role::Helper)] {
                v.push(HeirPill {
                    card: HeirCard::Executor(Some(r.id)),
                    label: refugium_words::create::executor_2(self.title(r.id)),
                });
            }
        }
        v
    }

    fn creators(&self) -> Vec<RowId> {
        self.rows
            .iter()
            .filter(|r| r.ticks[index(Role::Creator)])
            .map(|r| r.id)
            .collect()
    }

    /// The pair is found by its later row: the first row, in row order, whose
    /// title equals an earlier row's ignoring letter case; the earlier row is
    /// the lowest such row. Returned as (earlier, later).
    fn duplicate(&self) -> Option<(RowId, RowId)> {
        for (i, b) in self.rows.iter().enumerate() {
            let tb = self.title(b.id).to_lowercase();
            if let Some(a) = self.rows[..i]
                .iter()
                .find(|a| self.title(a.id).to_lowercase() == tb)
            {
                return Some((a.id, b.id));
            }
        }
        None
    }

    fn duplicate_text(&self, a: RowId, b: RowId) -> String {
        let (ta, tb) = (self.title(a), self.title(b));
        if ta == tb {
            fill(GATE_DUPLICATE_EQUAL, &[("<row title>", &ta)])
        } else {
            fill(
                GATE_DUPLICATE_CASE,
                &[("<earlier row title>", &ta), ("<later row title>", &tb)],
            )
        }
    }

    fn creator_with_others(&self) -> Option<RowId> {
        self.rows
            .iter()
            .find(|r| r.ticks[index(Role::Creator)] && r.ticks.iter().filter(|t| **t).count() > 1)
            .map(|r| r.id)
    }

    /// Step 2's gate: the first of items 1 to 6.
    pub fn gate(&self) -> Gate {
        if self.rows.is_empty() {
            return Gate::off(ADD_PARTICIPANT_FIRST);
        }
        if let Some(r) = self.rows.iter().find(|r| !r.ticks.iter().any(|t| *t)) {
            return Gate::off(fill(PICK_ROLE, &[("<row title>", &self.title(r.id))]));
        }
        let creators = self.creators();
        if creators.is_empty() {
            return Gate::off(MAKE_CREATOR);
        }
        if let Some(id) = creators.get(1) {
            return Gate::off(fill(ONLY_ONE_CREATOR, &[("<row title>", &self.title(*id))]));
        }
        if let Some(id) = self.creator_with_others() {
            return Gate::off(fill(GATE_CREATOR_ONLY, &[("<row title>", &self.title(id))]));
        }
        if let Some((a, b)) = self.duplicate() {
            return Gate::off(self.duplicate_text(a, b));
        }
        Gate::on()
    }

    /// The notices under row `id`: items 2, 4, 5 and 6 (6 under the later row).
    pub fn notices(&self, id: RowId) -> Vec<String> {
        let Some(r) = self.row(id) else {
            return Vec::new();
        };
        let title = self.title(id);
        let mut v = Vec::new();
        if !r.ticks.iter().any(|t| *t) {
            v.push(fill(PICK_ROLE, &[("<row title>", &title)]));
        }
        if self.creators().iter().skip(1).any(|c| *c == id) {
            v.push(fill(ONLY_ONE_CREATOR, &[("<row title>", &title)]));
        }
        if self.creator_with_others() == Some(id) {
            v.push(fill(GATE_CREATOR_ONLY, &[("<row title>", &title)]));
        }
        if let Some((a, b)) = self.duplicate()
            && b == id
        {
            v.push(self.duplicate_text(a, b));
        }
        v
    }
}
