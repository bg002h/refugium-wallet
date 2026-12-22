//! A person's state, worked out from the record each time (spec 5.5). Never stored.

use refugium_words::kits as words;

use super::record::{PersonState, Role};

// The one-word row words of 5.5. They stand here: the words invariant of `refugium-words`
// (`scripts/p0-invariants.sh words`) refuses a one-word lower-case literal there.
const GONE: &str = "gone";
const GIVEN: &str = "given";
const PACKED: &str = "packed";

/// What the state needs to know of the person's kit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitShape {
    /// The seeds of the kit (not brought), by first seat.
    pub seeds: Vec<u8>,
    /// Each card's number of codes, in kit order.
    pub cards: Vec<usize>,
}

/// S1 to S8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// S1.
    Gone,
    /// S2.
    OldKit,
    /// S3.
    Given,
    /// S4.
    Packed,
    /// S5.
    ReadyToPack,
    /// S6.
    WaitingForSeedPlate,
    /// S7.
    Checking {
        /// Cards with every code ticked.
        cards: usize,
        /// Cards of the kit.
        of: usize,
        /// Every seed of the kit is checked.
        seed_checked: bool,
    },
    /// S8.
    NotStarted,
}

impl State {
    /// S1 to S4: the page's work on the kit is over.
    pub fn closed(&self) -> bool {
        matches!(
            self,
            State::Gone | State::OldKit | State::Given | State::Packed
        )
    }

    /// The word on the row.
    pub fn word(&self, role: Role) -> String {
        match *self {
            State::Gone => GONE.to_owned(),
            State::OldKit => words::STATE_OLD_KIT.to_owned(),
            State::Given => GIVEN.to_owned(),
            State::Packed if role == Role::Owner => PACKED.to_owned(),
            State::Packed => words::STATE_PACKED_NOT_GIVEN.to_owned(),
            State::ReadyToPack => words::STATE_READY.to_owned(),
            State::WaitingForSeedPlate => words::STATE_WAITING.to_owned(),
            State::Checking {
                cards,
                of,
                seed_checked,
            } => {
                let mut s = words::STATE_CARDS
                    .replace("<n>", &cards.to_string())
                    .replace("<N>", &of.to_string());
                if seed_checked {
                    s.push_str(words::STATE_SEED_CHECKED);
                }
                s
            }
            State::NotStarted => words::STATE_NOT_STARTED.to_owned(),
        }
    }

    /// The row's button; none for an old kit (KP-83 stands there) and for the owner's own
    /// packed set. `moved`: the record's `moved` is set; no kit is made anew then (KP-98).
    pub fn button(&self, role: Role, moved: bool) -> Option<&'static str> {
        match self {
            State::Gone => (!moved).then_some(words::BUTTON_NEW_KIT),
            State::OldKit => None,
            State::Given => Some(words::BUTTON_LOOK),
            State::Packed => (role != Role::Owner).then_some(words::BUTTON_GIVE),
            State::ReadyToPack => Some(words::BUTTON_PACK),
            State::WaitingForSeedPlate | State::Checking { .. } => Some(words::BUTTON_CONTINUE),
            State::NotStarted => Some(words::BUTTON_START),
        }
    }
}

/// The first line of 5.5 that is true. `moved`: the record's `moved` is set.
pub fn state(p: &PersonState, kit: &KitShape, moved: bool) -> State {
    if p.gone.is_some() {
        return State::Gone;
    }
    if moved && (p.given.is_some() || p.packed.is_some()) {
        return State::OldKit;
    }
    if p.given.is_some() {
        return State::Given;
    }
    if p.packed.is_some() {
        return State::Packed;
    }
    let entry = |seat: &u8| p.seeds.iter().find(|s| s.seat == *seat);
    let every_seed = kit.seeds.iter().all(|s| entry(s).is_some());
    let every_tick = !p.ticks.is_empty() && p.ticks.iter().all(|t| *t);
    let passphrase = kit
        .seeds
        .iter()
        .any(|s| entry(s).is_some_and(|e| e.passphrase));
    let arranged_needed = passphrase && p.role == Role::Heir;
    if every_seed
        && (every_tick || p.oldbag == Some(true))
        && p.page.is_some()
        && (!arranged_needed || p.arranged.is_some())
    {
        return State::ReadyToPack;
    }
    if every_tick && !every_seed {
        return State::WaitingForSeedPlate;
    }
    let seed_checked = kit.seeds.iter().any(|s| entry(s).is_some());
    if p.ticks.iter().any(|t| *t) || seed_checked || p.page.is_some() {
        let mut at = 0;
        let cards = kit
            .cards
            .iter()
            .filter(|n| {
                let all = p
                    .ticks
                    .get(at..at + **n)
                    .is_some_and(|t| t.iter().all(|t| *t));
                at += **n;
                all
            })
            .count();
        return State::Checking {
            cards,
            of: kit.cards.len(),
            seed_checked: seed_checked && every_seed,
        };
    }
    State::NotStarted
}
