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

/// The help under each seed block's letter pills (S5-4).
pub const LETTER_HELP: &str = "This seed's letter. Make the seed so that its first word falls in this letter's block (below). Refugium Wallet cannot see your seed, so it cannot check the letter: a seed whose first word falls in another block names the wrong seed in the Refugium, and the check each holder runs with their own seed before the first deposit refuses it. Each seed in this Refugium has its own letter. Use a letter that no other seed of this person's, on any other Refugium, already has.";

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
/// the first letter, from B, that no other seed has (S4-7 "Letter defaults" read
/// with E-W2-7: A is a root's letter).
#[derive(Clone, Debug, Default)]
pub struct Letters {
    pub(in crate::create) held: Vec<(SeedId, char)>,
    /// Seeds that lost their letter to a brought seed's (§W2-7): none until their holder picks one.
    pub(in crate::create) lost: Vec<SeedId>,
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
            if self.held.iter().any(|(h, _)| h == s) || self.lost.contains(s) {
                continue;
            }
            // W2-2 item 4 (E-W2-7): the first free letter from B; A is a root's,
            // so it comes last, when B to P are all taken (a 16th seed).
            if let Some(l) = LETTERS
                .into_iter()
                .skip(1)
                .chain(std::iter::once('A'))
                .find(|l| !self.held.iter().any(|(_, x)| x == l))
            {
                self.held.push((*s, l));
            }
        }
    }

    /// Give `s` the letter `l`, whoever had it (a brought seed's read letter, §W2-7).
    pub(in crate::create) fn force(&mut self, s: SeedId, l: char) {
        self.lost.retain(|x| *x != s);
        self.held.retain(|(h, _)| *h != s);
        self.held.push((s, l));
    }

    /// `s` loses its letter and takes none until its holder picks one (§W2-7).
    pub(in crate::create) fn lose(&mut self, s: SeedId) {
        self.held.retain(|(h, _)| *h != s);
        if !self.lost.contains(&s) {
            self.lost.push(s);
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
        if self.lost.contains(&s) {
            self.lost.retain(|x| *x != s);
            self.held.push((s, l));
            return true;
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

/// How a seed is made (W2-2 item 2): the four radio choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Make {
    /// Drawn in the sitting (`make draws`).
    Draws,
    /// Grown from root 1 (`make grown root 1`).
    Grown,
    /// Brought: its holder types an existing seed in the sitting (`make existing`).
    Existing,
    /// Made elsewhere: its holder brings its key record (a record seed).
    Record,
}

impl Make {
    /// The radio choices in their fixed order (W2-S-01, -02, -03, -00).
    pub const RADIOS: [Make; 4] = [Make::Draws, Make::Grown, Make::Existing, Make::Record];

    /// The radio's label (W2-S-01, -02, -03, -00).
    pub fn label(self) -> &'static str {
        use crate::create::texts as t;
        match self {
            Make::Draws => t::W2_S_01,
            Make::Grown => t::W2_S_02,
            Make::Existing => t::W2_S_03,
            Make::Record => t::W2_S_00,
        }
    }

    /// Whether a seed made this way is a sitting seed (every choice but the record route).
    pub fn is_sitting(self) -> bool {
        self != Make::Record
    }

    /// A new seed's choice (W2-2 item 2, STOP-3): the Creator's seed, the emergency
    /// key and an Heir seed start grown; a Co-signer seed starts drawn.
    pub fn default_for(kind: SeedKind) -> Make {
        match kind {
            SeedKind::Cosigner => Make::Draws,
            SeedKind::Creator | SeedKind::Emergency | SeedKind::Heir => Make::Grown,
        }
    }
}

/// Each seed's choice, kept while the seed lasts (S5-3's Identity).
#[derive(Clone, Debug, Default)]
pub struct Makes {
    held: Vec<(SeedId, Make)>,
}

impl Makes {
    /// Drop the choices of seeds that went; give each new seed its default.
    pub fn sync(&mut self, now: &[SeedId]) {
        let old: Vec<SeedId> = self.held.iter().map(|(s, _)| *s).collect();
        self.held = self
            .held
            .iter()
            .filter_map(|(s, m)| carry(&old, now, *s).map(|n| (n, *m)))
            .collect();
        for s in now {
            if !self.held.iter().any(|(h, _)| h == s) {
                self.held.push((*s, Make::default_for(s.kind)));
            }
        }
    }

    /// A seed's choice.
    pub fn get(&self, s: SeedId) -> Option<Make> {
        self.held.iter().find(|(h, _)| *h == s).map(|(_, m)| *m)
    }

    /// Set `s`'s choice; whether it changed.
    pub fn set(&mut self, s: SeedId, m: Make) -> bool {
        match self.held.iter_mut().find(|(h, _)| *h == s) {
            Some((_, x)) if *x != m => {
                *x = m;
                true
            }
            _ => false,
        }
    }
}
