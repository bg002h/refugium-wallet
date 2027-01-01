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

/// One numbered seed of a person and role.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SeedId {
    /// The person.
    pub person: RowId,
    /// The seed's kind.
    pub kind: SeedKind,
    /// Ordinal within this person and kind, starting at one.
    pub n: u32,
}

impl SeedId {
    /// The first seed for this person and kind.
    pub fn first(person: RowId, kind: SeedKind) -> Self {
        Self { person, kind, n: 1 }
    }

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

/// Preserve the ordinal on a change between two unambiguous roles.
pub fn carry(old: &[SeedId], new: &[SeedId], o: SeedId) -> Option<SeedId> {
    if new.contains(&o) {
        return Some(o);
    }
    if o.is_emergency() {
        return None;
    }
    let only_kind = |set: &[SeedId]| {
        let mut kinds = set
            .iter()
            .filter(|s| s.person == o.person && !s.is_emergency())
            .map(|s| s.kind);
        let kind = kinds.next()?;
        kinds.all(|k| k == kind).then_some(kind)
    };
    only_kind(old)?;
    let next = SeedId {
        kind: only_kind(new)?,
        ..o
    };
    new.contains(&next).then_some(next)
}

/// The letters A to P.
pub const LETTERS: [char; 16] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P',
];

/// The help under each seed block's letter pills (S5-4).
pub const LETTER_HELP: &str = refugium_words::create::THE_FIRST_WORD_OF_A_SEED;

/// The seeds in order (S5-3): for each person in row order the Creator's or
/// Co-signer seed, then the Heir seed; then each emergency key, in row order.
pub fn seeds(people: &People, plane: &Plane) -> Vec<SeedId> {
    let mut main = Vec::new();
    let mut emergency = Vec::new();
    for person in people.ids() {
        for kind in [
            SeedKind::Creator,
            SeedKind::Cosigner,
            SeedKind::Heir,
            SeedKind::Emergency,
        ] {
            let count = plane
                .ordered()
                .into_iter()
                .flat_map(|r| &r.paths)
                .filter(|p| kind_on(people, p.kind(), person) == kind)
                .map(|p| p.keys_of(person))
                .max()
                .unwrap_or(0);
            if kind == SeedKind::Emergency {
                if count != 0 {
                    emergency.push(SeedId::first(person, kind));
                }
            } else {
                main.extend((1..=count).map(|n| SeedId { person, kind, n }));
            }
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
    let mine = seeds(people, plane)
        .into_iter()
        .filter(|x| x.person == s.person)
        .collect::<Vec<_>>();
    let two = both_roles(&mine);
    let numbered = mine.iter().filter(|x| x.kind == s.kind).count() > 1;
    match s.kind {
        SeedKind::Emergency => refugium_words::create::s_emergency_key(&t),
        SeedKind::Cosigner if two && numbered => {
            refugium_words::create::s_co_signer_seed_n(&t, s.n)
        }
        SeedKind::Heir if two && numbered => refugium_words::create::s_heir_seed_n(&t, s.n),
        _ if numbered => refugium_words::create::s_seed_n(&t, s.n),
        SeedKind::Cosigner if two => refugium_words::create::s_co_signer_seed(&t),
        SeedKind::Heir if two => refugium_words::create::s_heir_seed(&t),
        _ => refugium_words::create::s_seed(&t),
    }
}

pub(super) fn both_roles(mine: &[SeedId]) -> bool {
    mine.iter().any(|s| s.kind == SeedKind::Cosigner)
        && mine.iter().any(|s| s.kind == SeedKind::Heir)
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

/// How a seed is made (W2-2 item 2, SH-4): the three radio choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Make {
    /// Drawn in the sitting (`make draws`).
    Draws,
    /// Grown from root 1 (`make grown root 1`).
    Grown,
    /// Brought: its holder types an existing seed in the sitting (`make existing`).
    Existing,
}

impl Make {
    /// The radio choices in their fixed order (W2-S-01, -02, -03).
    pub const RADIOS: [Make; 3] = [Make::Draws, Make::Grown, Make::Existing];

    /// The radio's label (W2-S-01, -02, -03).
    pub fn label(self) -> &'static str {
        use crate::create::texts as t;
        match self {
            Make::Draws => t::W2_S_01,
            Make::Grown => t::W2_S_02,
            Make::Existing => t::W2_S_03,
        }
    }

    /// A new seed's choice (MOH D1). On a preset card a Creator seed and an Heir seed start grown
    /// from root 1 and a Cosigner seed and an Emergency seed start drawn in the sitting; Build my
    /// own (`preset` false) starts every seed drawn (SH-4, W2_S_01).
    pub fn default_for(kind: SeedKind, preset: bool) -> Make {
        match kind {
            SeedKind::Creator | SeedKind::Heir if preset => Make::Grown,
            _ => Make::Draws,
        }
    }
}

/// Each seed's choice, kept while the seed lasts (S5-3's Identity).
#[derive(Clone, Debug, Default)]
pub struct Makes {
    held: Vec<(SeedId, Make)>,
}

impl Makes {
    /// Drop the choices of seeds that went; give each new seed its default (`on_preset` says
    /// whether a seed belongs to a preset card's refuge).
    pub fn sync(&mut self, now: &[SeedId], on_preset: impl Fn(SeedId) -> bool) {
        let old: Vec<SeedId> = self.held.iter().map(|(s, _)| *s).collect();
        self.held = self
            .held
            .iter()
            .filter_map(|(s, m)| carry(&old, now, *s).map(|n| (n, *m)))
            .collect();
        for s in now {
            if !self.held.iter().any(|(h, _)| h == s) {
                self.held
                    .push((*s, Make::default_for(s.kind, on_preset(*s))));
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
