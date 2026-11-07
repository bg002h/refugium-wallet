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
}

/// The kind of the seed `person` has on a path of `kind` (S5-3's table).
pub fn kind_on(people: &People, kind: PathKind, person: RowId) -> SeedKind {
    match kind {
        PathKind::Emergency => SeedKind::Emergency,
        _ if people.has(person, Role::Creator) => SeedKind::Creator,
        PathKind::PrimaryHeir | PathKind::SecondaryHeir => SeedKind::Heir,
        PathKind::Multisig | PathKind::Decaying => {
            if people.has(person, Role::Cosigner) {
                SeedKind::Cosigner
            } else {
                SeedKind::Heir
            }
        }
    }
}

/// Which seed of `new` the seed `o` of `old` is (S5-3's Identity): the seed of
/// the same person and kind, else, for a person who had one seed other than an
/// emergency key and has one still, that one (only its kind changed).
pub fn carry(old: &[SeedId], new: &[SeedId], o: SeedId) -> Option<SeedId> {
    if new.contains(&o) {
        return Some(o);
    }
    let main = |set: &[SeedId]| -> Vec<SeedId> {
        let mut v: Vec<SeedId> = Vec::new();
        for s in set {
            if s.person == o.person && !s.is_emergency() && !v.contains(s) {
                v.push(*s);
            }
        }
        v
    };
    match (o.is_emergency(), main(old).len(), main(new).as_slice()) {
        (false, 1, [n]) => Some(*n),
        _ => None,
    }
}

/// The letters A to P.
pub const LETTERS: [char; 16] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P',
];

/// The help under each seed block (S4-7 step 4 part 1).
pub const LETTER_HELP: &str = "Pick the letter of this seed phrase: the block of the word list its first word falls in, B for a seed whose first word is between avoid and cable. Refugium cannot see your seed, so it cannot check the letter. A wrong letter mints a card that names the wrong seed: the check each holder runs with their own seed before the first deposit refuses it, and the card must be minted again. Two seeds on one card cannot share a letter. If this seed's letter is already another seed's, one of the two, preferably one that serves no other card, needs a new seed whose first word falls in a free letter: make it, then pick that letter here.";

/// The seeds in order (S5-3): for each person in row order the Creator's or
/// Co-signer seed, then the Heir seed; then each emergency key, in row order.
pub fn seeds(people: &People, plane: &Plane) -> Vec<SeedId> {
    let mut main = Vec::new();
    let mut emergency = Vec::new();
    for person in people.ids() {
        let mut kinds: Vec<SeedKind> = Vec::new();
        for r in plane.ordered() {
            for p in &r.paths {
                if p.people().contains(&person) {
                    let k = kind_on(people, p.kind(), person);
                    if !kinds.contains(&k) {
                        kinds.push(k);
                    }
                }
            }
        }
        for k in [SeedKind::Creator, SeedKind::Cosigner, SeedKind::Heir] {
            if kinds.contains(&k) {
                main.push(SeedId { person, kind: k });
            }
        }
        if kinds.contains(&SeedKind::Emergency) {
            emergency.push(SeedId {
                person,
                kind: SeedKind::Emergency,
            });
        }
    }
    main.extend(emergency);
    main
}

/// "<row title>'s seed" or "<row title>'s emergency key"; a person with a
/// Co-signer seed and an Heir seed has "<row title>'s Co-signer seed" and
/// "<row title>'s Heir seed".
pub fn title(people: &People, plane: &Plane, s: SeedId) -> String {
    let t = people.title(s.person);
    let two = seeds(people, plane)
        .iter()
        .filter(|x| x.person == s.person && !x.is_emergency())
        .count()
        > 1;
    match s.kind {
        SeedKind::Emergency => format!("{t}'s emergency key"),
        SeedKind::Cosigner if two => format!("{t}'s Co-signer seed"),
        SeedKind::Heir if two => format!("{t}'s Heir seed"),
        _ => format!("{t}'s seed"),
    }
}

/// Titles joined as the tick label joins them.
pub fn join_titles(people: &People, plane: &Plane, ids: &[SeedId]) -> String {
    let names: Vec<String> = ids.iter().map(|s| title(people, plane, *s)).collect();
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
        let old: Vec<SeedId> = self.held.iter().map(|(s, _)| *s).collect();
        self.held = self
            .held
            .iter()
            .filter_map(|(s, l)| carry(&old, now, *s).map(|n| (n, *l)))
            .collect();
        for s in now {
            if self.held.iter().any(|(h, _)| h == s) {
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
        self.held.iter().find(|(h, _)| *h == s).map(|(_, l)| *l)
    }

    /// The seed that has `l`, other than `s`.
    pub fn other_with(&self, s: SeedId, l: char) -> Option<SeedId> {
        self.held
            .iter()
            .find(|(h, x)| *h != s && *x == l)
            .map(|(h, _)| *h)
    }

    /// Give `s` the letter `l`; whether it changed (a letter another seed
    /// has is refused).
    pub fn set(&mut self, s: SeedId, l: char) -> bool {
        if !LETTERS.contains(&l) || self.other_with(s, l).is_some() {
            return false;
        }
        match self.held.iter_mut().find(|(h, _)| *h == s) {
            Some((_, x)) if *x != l => {
                *x = l;
                true
            }
            _ => false,
        }
    }
}
