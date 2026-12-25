//! Every move of spec 5.6. No other move exists. [`apply`] gives the record a move would leave;
//! it counts only once its save answers Ok.

use refugium_words::kits as words;

use super::record::{
    Form, Given, GivenWord, Gone, GoneHow, Keep, KitsRecord, MAX_REQUESTS, Pack, Packed,
    PersonState, Request, Seal, SeedEntry, Used, Where,
};
use super::states::{KitShape, State, state};

/// A move. `person` is the person's place in the record's `people`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Move {
    /// The check file is read and its code agrees.
    CheckRead {
        /// The person.
        person: usize,
        /// The seed's entry, its day set.
        entry: SeedEntry,
    },
    /// An ending is found: the code at this place of the kit's list.
    Tick {
        /// The person.
        person: usize,
        /// The code's place.
        code: usize,
    },
    /// "Take the tick off" on the card at this place of the kit.
    Untick {
        /// The person.
        person: usize,
        /// The card's place.
        card: usize,
    },
    /// The form is changed.
    ChangeForm {
        /// The person.
        person: usize,
        /// The new form.
        form: Form,
    },
    /// The page is made.
    PageMade {
        /// The person.
        person: usize,
    },
    /// KP-10 answered [In my box].
    InBox {
        /// The person.
        person: usize,
        /// The seed's first seat.
        seat: u8,
    },
    /// KP-11 answered.
    OldBag {
        /// The person.
        person: usize,
        /// The answer.
        sealed: bool,
    },
    /// KP-95 or KP-12 confirmed.
    Brought {
        /// The person.
        person: usize,
        /// The seed's first seat.
        seat: u8,
    },
    /// KP-51 answered `arranged`.
    Arranged {
        /// The person.
        person: usize,
    },
    /// The yearly look: "It is closed".
    SealClosed {
        /// The person.
        person: usize,
    },
    /// The yearly look: "It is open or gone", then KP-76a No or not asked.
    SealOpen {
        /// The person.
        person: usize,
    },
    /// Packed.
    Packed {
        /// The person.
        person: usize,
        /// A bag or a pouch.
        how: Pack,
        /// The bag's number.
        bag: String,
    },
    /// Given.
    Given {
        /// The person.
        person: usize,
        /// The word.
        word: GivenWord,
    },
    /// KP-76a answered Yes.
    HandedBack {
        /// The person.
        person: usize,
    },
    /// KP-77 answered.
    SomebodyElse {
        /// The person.
        person: usize,
    },
    /// "Unpack".
    Unpack {
        /// The person.
        person: usize,
    },
    /// "This kit is gone".
    Gone {
        /// The person.
        person: usize,
        /// Lost or destroyed.
        how: GoneHow,
    },
    /// "Make a new kit".
    NewKit {
        /// The person.
        person: usize,
    },
    /// "The coins are in new wallets".
    Moved,
    /// KP-01 answered, or a [Start].
    Keep(Keep),
    /// The kit request is saved.
    RequestSaved {
        /// Its number.
        id: String,
        /// SHA-256 of its bytes.
        sha256: String,
    },
    /// KP-06 [Start a new list].
    NewList,
}

/// Why a move changes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The record is a newer program's (KP-07).
    ReadOnly,
    /// The file holds more than one Refugium (T46).
    SeveralRefugia,
    /// The record is an earlier card's (KP-06).
    NewListFirst,
    /// Spec 5.6 has no row for this move here.
    NoMove,
    /// KP-73.
    EverySeedBrought,
    /// KP-74 (spec 10.4).
    CoinsNotMoved,
}

/// The kit of the person a move names, `None` for a move on the whole record.
fn person_of(m: &Move) -> Option<usize> {
    match m {
        Move::CheckRead { person, .. }
        | Move::Tick { person, .. }
        | Move::Untick { person, .. }
        | Move::ChangeForm { person, .. }
        | Move::PageMade { person }
        | Move::InBox { person, .. }
        | Move::OldBag { person, .. }
        | Move::Brought { person, .. }
        | Move::Arranged { person }
        | Move::SealClosed { person }
        | Move::SealOpen { person }
        | Move::Packed { person, .. }
        | Move::Given { person, .. }
        | Move::HandedBack { person }
        | Move::SomebodyElse { person }
        | Move::Unpack { person }
        | Move::Gone { person, .. }
        | Move::NewKit { person } => Some(*person),
        Move::Moved | Move::Keep(_) | Move::RequestSaved { .. } | Move::NewList => None,
    }
}

/// The seats a person's seeds are known by, and the kit without the brought ones.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonKit {
    /// Every seed of the person, by first seat.
    pub seeds: Vec<u8>,
    /// Each card's number of codes, in kit order.
    pub cards: Vec<usize>,
}

impl PersonKit {
    /// The kit's shape under the record's KP-10 answers.
    pub fn shape(&self, p: &PersonState) -> KitShape {
        KitShape {
            seeds: self
                .seeds
                .iter()
                .filter(|s| p.wheres.get(s) != Some(&Where::Person))
                .copied()
                .collect(),
            cards: self.cards.clone(),
        }
    }
}

/// The record after `m` on `day`. `kits` stands beside `record.people`, place by place.
pub fn apply(
    record: &KitsRecord,
    kits: &[PersonKit],
    m: &Move,
    day: &str,
) -> Result<KitsRecord, Refusal> {
    let mut out = record.clone();
    let day = day.to_owned();
    match m {
        Move::Moved => out.moved = Some(day),
        Move::Keep(k) => out.keep = Some(*k),
        Move::RequestSaved { id, sha256 } => {
            out.requests.push(Request {
                id: id.clone(),
                sha256: sha256.clone(),
                saved: day,
                used: Vec::new(),
            });
            let over = out.requests.len().saturating_sub(MAX_REQUESTS);
            out.requests.drain(..over);
        }
        Move::NewList => return Err(Refusal::NoMove),
        _ => {
            let i = person_of(m).ok_or(Refusal::NoMove)?;
            let kit = kits.get(i).ok_or(Refusal::NoMove)?;
            let moved = record.moved.is_some();
            let p = out.people.get_mut(i).ok_or(Refusal::NoMove)?;
            let now = state(p, &kit.shape(p), moved);
            apply_person(p, &mut out.requests, kit, moved, now, m, day)?;
        }
    }
    Ok(out)
}

fn need(ok: bool) -> Result<(), Refusal> {
    if ok { Ok(()) } else { Err(Refusal::NoMove) }
}

fn apply_person(
    p: &mut PersonState,
    requests: &mut [Request],
    kit: &PersonKit,
    moved: bool,
    now: State,
    m: &Move,
    day: String,
) -> Result<(), Refusal> {
    let open = !now.closed();
    let out = matches!(now, State::Given | State::Packed);
    // A new list can bring an opened seal to a person without its kit (KP-06). Their seeds may
    // be copied, so no kit of them is checked or packed before the coins have moved (KP-74).
    if open
        && !moved
        && p.opened()
        && matches!(
            m,
            Move::CheckRead { .. } | Move::Tick { .. } | Move::Packed { .. }
        )
    {
        return Err(Refusal::CoinsNotMoved);
    }
    match m {
        Move::CheckRead { entry, .. } => {
            need(open && kit.seeds.contains(&entry.seat))?;
            if let Some(r) = requests.iter_mut().find(|r| r.id == entry.request) {
                r.used.push(Used {
                    seat: entry.seat,
                    day,
                });
            }
            // The page names a passphrase (CV-10): one made before this answer is out of date.
            let had = p.seeds.iter().any(|s| s.seat == entry.seat && s.passphrase);
            if had != entry.passphrase {
                p.page = None;
            }
            match p.seeds.iter_mut().find(|s| s.seat == entry.seat) {
                Some(s) => *s = entry.clone(),
                None => p.seeds.push(entry.clone()),
            }
        }
        Move::Tick { code, .. } => {
            need(open)?;
            let t = p.ticks.get_mut(*code).ok_or(Refusal::NoMove)?;
            need(!*t)?;
            *t = true;
        }
        Move::Untick { card, .. } => {
            need(open)?;
            let at: usize = kit.cards.iter().take(*card).sum();
            let n = *kit.cards.get(*card).ok_or(Refusal::NoMove)?;
            let ticks = p.ticks.get_mut(at..at + n).ok_or(Refusal::NoMove)?;
            need(ticks.iter().any(|t| *t))?;
            ticks.fill(false);
        }
        Move::ChangeForm { form, .. } => {
            need(open && p.form != *form)?;
            p.form = *form;
            p.ticks.fill(false);
        }
        Move::PageMade { .. } => {
            need(!matches!(now, State::Gone | State::OldKit | State::Packed))?;
            p.page = Some(day);
        }
        Move::InBox { seat, .. } => {
            need(open && kit.seeds.contains(seat))?;
            if p.wheres.insert(*seat, Where::InBox) == Some(Where::Person) {
                p.page = None;
            }
        }
        Move::OldBag { sealed, .. } => {
            need(open)?;
            if p.oldbag.is_some_and(|old| old != *sealed) {
                p.page = None;
            }
            p.oldbag = Some(*sealed);
        }
        Move::Brought { seat, .. } => {
            need(open && kit.seeds.contains(seat))?;
            let all = kit
                .seeds
                .iter()
                .all(|s| s == seat || p.wheres.get(s) == Some(&Where::Person));
            if p.wheres.insert(*seat, Where::Person) == Some(Where::InBox) {
                p.page = None;
            }
            if all {
                p.given = Some(Given {
                    day,
                    word: GivenWord::Holder,
                });
            }
        }
        Move::Arranged { .. } => {
            need(open)?;
            if p.arranged.is_none() && p.seeds.iter().any(|s| s.passphrase) {
                p.page = None;
            }
            p.arranged = Some(day);
        }
        Move::SealClosed { .. } => {
            need(out)?;
            p.seals.push(Seal { day, ok: true });
        }
        Move::SealOpen { .. } | Move::SomebodyElse { .. } => {
            need(out)?;
            p.seals.push(Seal { day, ok: false });
        }
        Move::Packed { how, bag, .. } => {
            need(now == State::ReadyToPack)?;
            p.packed = Some(Packed {
                day,
                how: *how,
                bag: bag.clone(),
            });
        }
        Move::Given { word, .. } => {
            need(now == State::Packed)?;
            p.given = Some(Given { day, word: *word });
        }
        Move::HandedBack { .. } => {
            need(out && p.seals.iter().all(|s| s.ok))?;
            p.packed = None;
            p.given = None;
            p.seals.clear();
            p.ticks.fill(false);
            p.oldbag = Some(false);
            let before = p.wheres.len();
            p.wheres.retain(|_, w| *w != Where::Person);
            if p.wheres.len() != before {
                p.page = None;
            }
        }
        Move::Unpack { .. } => {
            need(now == State::Packed)?;
            // KP-66 breaks the seal of an old bag: nobody checked the cards that come out
            // of it, so no tick counts for them, and the page goes as when KP-11 changes.
            let bag = p.packed.as_ref().is_some_and(|k| k.how == Pack::Bag);
            if bag && p.oldbag == Some(true) {
                p.oldbag = Some(false);
                p.ticks.fill(false);
                p.page = None;
            }
            p.packed = None;
        }
        Move::Gone { how, .. } => {
            // S3 to S8.
            need(!matches!(now, State::Gone | State::OldKit))?;
            p.gone = Some(Gone { day, how: *how });
        }
        Move::NewKit { .. } => {
            // KP-98 stands there once `moved` is set.
            need(now == State::Gone && !moved)?;
            let how = p.gone.as_ref().map(|g| g.how);
            let brought = kit
                .seeds
                .iter()
                .all(|s| p.wheres.get(s) == Some(&Where::Person));
            if how == Some(GoneHow::Destroyed) && brought {
                return Err(Refusal::EverySeedBrought);
            }
            if p.lost() || p.opened() {
                return Err(Refusal::CoinsNotMoved);
            }
            p.seeds.clear();
            p.ticks.fill(false);
            p.page = None;
            p.arranged = None;
            p.packed = None;
            p.given = None;
            p.gone = None;
            p.seals.clear();
            p.oldbag = Some(false);
            for r in requests {
                r.used.extend(kit.seeds.iter().map(|&seat| Used {
                    seat,
                    day: day.clone(),
                }));
            }
        }
        Move::Moved | Move::Keep(_) | Move::RequestSaved { .. } | Move::NewList => {
            return Err(Refusal::NoMove);
        }
    }
    Ok(())
}

impl Refusal {
    /// The refusal's text, where the spec gives the page one.
    pub fn text(&self) -> Option<&'static str> {
        match self {
            Refusal::ReadOnly => Some(words::KP_07),
            Refusal::NewListFirst => Some(words::KP_06),
            Refusal::SeveralRefugia
            | Refusal::NoMove
            | Refusal::EverySeedBrought
            | Refusal::CoinsNotMoved => None,
        }
    }
}
