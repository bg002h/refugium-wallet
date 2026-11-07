//! Build my own's seeds (S4-7 "The derived seeds"): which seeds a card needs,
//! their titles and letters.

use super::path::{PathKind, join_names};
use super::people::People;
use super::plane::Plane;
use crate::create::{Role, RowId};

/// A seed's kind (S5-3): the Creator's seed, a Co-signer seed, an Heir seed or
/// an emergency key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SeedKind {
    /// The Creator's seed.
    Creator,
    /// A Co-signer seed.
    Cosigner,
    /// An Heir seed.
    Heir,
    /// An emergency key.
    Emergency,
}

/// One seed: a person's seed of a kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SeedId {
    /// The person.
    pub person: RowId,
    /// The seed's kind.
    pub kind: SeedKind,
}

impl SeedId {
    /// Whether this is an emergency key.
    pub fn is_emergency(self) -> bool {
        self.kind == SeedKind::Emergency
    }

    /// The seed's identity for letters and key fields: the person and whether
    /// an emergency key (the kind of a main seed does not enter it yet).
    pub fn key(self) -> (RowId, bool) {
        (self.person, self.is_emergency())
    }
}

/// The kind of a person's main (non-emergency) seed: Creator for the Creator,
/// else the kind of the person's first path in step 3's order.
pub fn main_kind(people: &People, plane: &Plane, person: RowId) -> SeedKind {
    if people.has(person, Role::Creator) {
        return SeedKind::Creator;
    }
    for r in plane.ordered() {
        for p in &r.paths {
            if p.people().contains(&person) {
                match p.kind() {
                    PathKind::Multisig | PathKind::Decaying => return SeedKind::Cosigner,
                    PathKind::PrimaryHeir | PathKind::SecondaryHeir => return SeedKind::Heir,
                    _ => {}
                }
            }
        }
    }
    SeedKind::Heir
}

/// The letters A to P.
pub const LETTERS: [char; 16] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P',
];

/// The help under each seed block (S4-7 step 4 part 1).
pub const LETTER_HELP: &str = "Pick the letter of this seed phrase: the block of the word list its first word falls in, B for a seed whose first word is between avoid and cable. Refugium cannot see your seed, so it cannot check the letter. A wrong letter mints a card that names the wrong seed: the check each holder runs with their own seed before the first deposit refuses it, and the card must be minted again. Two seeds on one card cannot share a letter. If this seed's letter is already another seed's, one of the two, preferably one that serves no other card, needs a new seed whose first word falls in a free letter: make it, then pick that letter here.";

/// The seeds in order: each person's main seed (on a path other than an
/// Emergency key path), in row order, then each emergency seed, in row order.
pub fn seeds(people: &People, plane: &Plane) -> Vec<SeedId> {
    let mut main = Vec::new();
    let mut emergency = Vec::new();
    for person in people.ids() {
        let mut on_main = false;
        let mut on_emergency = false;
        for r in plane.ordered() {
            for p in &r.paths {
                if p.people().contains(&person) {
                    if p.kind() == PathKind::Emergency {
                        on_emergency = true;
                    } else {
                        on_main = true;
                    }
                }
            }
        }
        if on_main {
            main.push(SeedId {
                person,
                kind: main_kind(people, plane, person),
            });
        }
        if on_emergency {
            emergency.push(SeedId {
                person,
                kind: SeedKind::Emergency,
            });
        }
    }
    main.extend(emergency);
    main
}

/// "<row title>'s seed" or "<row title>'s emergency key".
pub fn title(people: &People, s: SeedId) -> String {
    let t = people.title(s.person);
    if s.is_emergency() {
        format!("{t}'s emergency key")
    } else {
        format!("{t}'s seed")
    }
}

/// Titles joined as the tick label joins them.
pub fn join_titles(people: &People, ids: &[SeedId]) -> String {
    let names: Vec<String> = ids.iter().map(|s| title(people, *s)).collect();
    join_names(&names)
}

/// The letters of the seeds: kept while a seed lasts; a seed with none takes
/// the first letter, from A, that no other seed has (S4-7 "Letter defaults").
#[derive(Clone, Debug, Default)]
pub struct Letters {
    held: Vec<(SeedId, char)>,
}

impl Letters {
    /// Drop the letters of seeds that went; give each new seed its default.
    pub fn sync(&mut self, now: &[SeedId]) {
        self.held
            .retain(|(s, _)| now.iter().any(|n| n.key() == s.key()));
        for s in now {
            if self.held.iter().any(|(h, _)| h.key() == s.key()) {
                continue;
            }
            if let Some(l) = LETTERS
                .into_iter()
                .find(|l| !self.held.iter().any(|(_, x)| x == l))
            {
                self.held.push((*s, l));
            }
        }
    }

    /// A seed's letter.
    pub fn get(&self, s: SeedId) -> Option<char> {
        self.held
            .iter()
            .find(|(h, _)| h.key() == s.key())
            .map(|(_, l)| *l)
    }

    /// The seed that has `l`, other than `s`.
    pub fn other_with(&self, s: SeedId, l: char) -> Option<SeedId> {
        self.held
            .iter()
            .find(|(h, x)| h.key() != s.key() && *x == l)
            .map(|(h, _)| *h)
    }

    /// Give `s` the letter `l`; whether it changed (a letter another seed
    /// has is refused).
    pub fn set(&mut self, s: SeedId, l: char) -> bool {
        if !LETTERS.contains(&l) || self.other_with(s, l).is_some() {
            return false;
        }
        match self.held.iter_mut().find(|(h, _)| h.key() == s.key()) {
            Some((_, x)) if *x != l => {
                *x = l;
                true
            }
            _ => false,
        }
    }
}
