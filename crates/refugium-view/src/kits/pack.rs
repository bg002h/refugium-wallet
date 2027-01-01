//! Pack, give and the yearly look (spec 9). Each question is answered before the next shows;
//! nothing here writes: a finished packing or giving gives back the [`Move`] to save.

use std::collections::{BTreeMap, BTreeSet};

use mr_codec::paths::LockKind;
use refugium_node::node::Tip;
use refugium_words::kits as page_words;
use refugium_words::kits_care as words;

use super::KitsModel;
use super::moves::Move;
use super::paths::{self, Spend};
use super::people::{Person, Seed};
use super::record::{GivenWord, Pack, PersonState, Role, SeedEntry};
use super::states::State;
use crate::field_guard;
use crate::saveload::format::{KIND_KIT_NOTES, Record};

/// The bag number of a bag that has none.
const NO_NUMBER: &str = "none";
/// Spec 9.3: a look this many days old no longer counts.
const LOOK_DAYS: i64 = 365;

/// One thing missing before a kit is packed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unmet {
    /// A card with a code not ticked: its place in the kit, from 1.
    Card(usize),
    /// A seed of the kit without a checked second copy: its plate number.
    SeedPlate(String),
    /// The page is not made.
    Page,
    /// An heir's passphrase is not `arranged`.
    Arranged,
}

impl Unmet {
    /// KP-57's line, for the kit of `name`.
    pub fn text(&self, name: &str) -> String {
        match self {
            Unmet::Card(k) => words::KP_57_CARD.replace("<k>", &k.to_string()),
            Unmet::SeedPlate(n) => words::KP_57.replace("<k>", n),
            Unmet::Page => words::KP_57_PAGE.replace("<name>", name),
            Unmet::Arranged => words::KP_57_PASSPHRASE.replace("<name>", name),
        }
    }
}

/// Why no packing starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackRefusal {
    /// KP-57, one line for each, in place of [Pack it].
    Unmet(Vec<Unmet>),
    /// KP-74: a seed of the kit may be copied, and the coins have not moved.
    CoinsNotMoved,
    /// The kit is gone, old, packed or given, or there is no such person.
    NotNow,
    /// KP-62a names the owner and nobody has that part.
    NoOwnerName,
}

/// What the packing screen shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    /// KP-58: the title of the seed at `seat` is typed, or [I cannot find it].
    Title {
        /// The seed's first seat.
        seat: u8,
        /// The text.
        text: String,
    },
    /// KP-58a or KP-58c: yes, or no or not sure.
    Envelope(String),
    /// KP-60 or KP-60a: yes or no.
    SecondPlate(String),
    /// KP-61: the end; nothing is marked.
    PutBack(String),
    /// KP-58b: the end; nothing is marked.
    DoNotPack(String),
    /// [I cannot find it] (KP-70): the end; nothing is marked.
    CannotFind,
    /// How the kit is packed. [`Packing::finish`] ends it.
    Close {
        /// The texts, in order.
        texts: Vec<String>,
        /// A bag asks for its number; a pouch does not.
        how: Pack,
    },
}

/// The questions about one seed of the kit.
#[derive(Clone, Debug)]
struct Ask {
    seat: u8,
    letter: char,
    /// Whether the seed grows from a root plate.
    root: bool,
    title: String,
    /// KP-58a and KP-58c, as they apply, asked one after the other.
    envelope: Vec<String>,
    second: String,
}

/// One kit being packed. It holds no answer that outlives it.
#[derive(Clone, Debug)]
pub struct Packing {
    person: usize,
    name: String,
    /// The person's record at [Pack it].
    was: PersonState,
    /// The letters of all the person's seeds.
    letters: Vec<char>,
    /// The letters of the kit's seeds by first seat, to name those with no second plate.
    seats: BTreeMap<u8, char>,
    asks: Vec<Ask>,
    at: usize,
    /// The envelope question of that seed.
    envelope_at: usize,
    /// The seeds with no second plate in the box, by first seat.
    lacking: Vec<(char, u8)>,
    screen: Screen,
    close: (Vec<String>, Pack),
}

/// Whether `typed` is the title of a plate of seed `letter`, in any case.
fn is_title(typed: &str, letter: char) -> bool {
    let typed = typed.trim();
    let short = format!("SEED {letter}");
    // not words: matched with the plate title the holder types.
    typed.eq_ignore_ascii_case(&short) || typed.eq_ignore_ascii_case(&format!("{short}: DEVICE"))
}

/// A bag number as it is compared: no case, spaces or hyphens.
fn number_form(number: &str) -> String {
    number
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .flat_map(char::to_lowercase)
        .collect()
}

/// The field guard of spec 11; `Err` is its text.
fn guard(typed: &str) -> Result<(), String> {
    field_guard::check(typed).map_err(|r| r.text().to_owned())
}

/// The plate number of the person's seed at `seat`: 1, 1b, 1c by first seat.
fn plate_number(person: &Person, seat: u8) -> String {
    super::cover::plate_number(person.seeds.iter().filter(|s| s.seat() < seat).count())
}

impl Packing {
    /// Whether the person's record is no longer the one this started from.
    pub fn stale(&self, now: &KitsModel) -> bool {
        now.person_state(self.person) != Some(&self.was)
    }

    /// What shows now.
    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    /// The title typed at KP-58. `Err` is KP-59, or the field guard's text.
    pub fn type_title(&mut self, typed: &str) -> Result<(), String> {
        if !matches!(self.screen, Screen::Title { .. }) {
            return Ok(());
        }
        guard(typed)?;
        let Some(ask) = self.asks.get(self.at) else {
            return Ok(());
        };
        if !is_title(typed, ask.letter) {
            // An equal letter has the same title and never comes here.
            let other = self.letters.iter().find(|l| is_title(typed, **l));
            let text = match other {
                Some(l) => {
                    // Two seeds of one letter: "that plate" would name neither.
                    let two = self
                        .letters
                        .iter()
                        .enumerate()
                        .any(|(i, a)| self.letters[..i].contains(a));
                    let text = if two {
                        words::KP_59_OTHER_LETTERS
                    } else {
                        words::KP_59_OTHER
                    };
                    text.replace("<L2>", &l.to_string())
                }
                None => words::KP_59.to_owned(),
            };
            return Err(text
                .replace("<name>", &self.name)
                .replace("<L>", &ask.letter.to_string()));
        }
        self.envelope_at = 0;
        self.screen = match ask.envelope.first() {
            Some(text) => Screen::Envelope(text.clone()),
            None => Screen::SecondPlate(ask.second.clone()),
        };
        Ok(())
    }

    /// Yes or no at KP-58a, KP-58c, KP-60 or KP-60a.
    pub fn answer(&mut self, yes: bool) {
        let Some(ask) = self.asks.get(self.at) else {
            return;
        };
        match self.screen {
            Screen::Envelope(_) if yes => {
                self.envelope_at += 1;
                self.screen = match ask.envelope.get(self.envelope_at) {
                    Some(text) => Screen::Envelope(text.clone()),
                    None => Screen::SecondPlate(ask.second.clone()),
                };
            }
            Screen::Envelope(_) => {
                self.screen = Screen::DoNotPack(words::KP_58B.replace("<name>", &self.name));
            }
            Screen::SecondPlate(_) => {
                if !yes {
                    self.lacking.push((ask.letter, ask.seat));
                }
                self.at += 1;
                self.screen = self.next();
            }
            _ => {}
        }
    }

    /// KP-58 of the next seed, else KP-61 or the closing texts.
    fn next(&self) -> Screen {
        match self.asks.get(self.at) {
            Some(a) => Screen::Title {
                seat: a.seat,
                text: a.title.clone(),
            },
            None if !self.lacking.is_empty() => Screen::PutBack(self.put_back()),
            None => Screen::Close {
                texts: self.close.0.clone(),
                how: self.close.1,
            },
        }
    }

    /// KP-61.
    fn put_back(&self) -> String {
        let mut unsure = Vec::new();
        let text = if self.asks.len() > 1 {
            // A letter that two seeds of the kit have is named with its seat, but only where the
            // answers say which seed lacks: a plate shows its title and words, no seat.
            let mut names = Vec::new();
            for &(letter, seat) in &self.lacking {
                let root = self.asks.iter().any(|a| a.seat == seat && a.root);
                // The seeds whose plates one question could not tell from this one's.
                let alike: Vec<u8> = self
                    .asks
                    .iter()
                    .filter(|a| a.letter == letter && a.root == root)
                    .map(|a| a.seat)
                    .collect();
                let short = alike
                    .iter()
                    .filter(|&&s| self.lacking.contains(&(letter, s)))
                    .count();
                let same = self.seats.values().filter(|x| **x == letter).count();
                if short == alike.len() {
                    names.push(super::seed_label(letter, seat, same));
                } else if !unsure.contains(&(letter, root)) {
                    unsure.push((letter, root));
                    let of = if alike.len() == same {
                        words::KP_61_OF
                    } else if root {
                        words::KP_61_OF_ROOTED
                    } else {
                        words::KP_61_OF_OWN
                    };
                    names.push(
                        of.replace("<k>", &super::cover::count_word(short))
                            .replace("<L>", &letter.to_string()),
                    );
                }
            }
            words::KP_61_SEVERAL.replace("<seeds>", &super::join_and(&names))
        } else {
            words::KP_61.to_owned()
        };
        let mut text = text.replace("<name>", &self.name);
        if !unsure.is_empty() {
            text.push_str(words::KP_61_COMPARE);
        }
        text
    }

    /// [I cannot find it].
    pub fn cannot_find(&mut self) {
        if matches!(self.screen, Screen::Title { .. }) {
            self.screen = Screen::CannotFind;
        }
    }

    /// The kit is closed: the move to save. `bag` is the number printed on the bag, or `none`;
    /// a pouch reads nothing. `Err(None)`: not at the end, or no number typed. `now` is the page
    /// as it is: a record that changed since [Pack it] makes no move.
    pub fn finish(&self, now: &KitsModel, bag: &str) -> Result<Move, Option<String>> {
        let Screen::Close { how, .. } = self.screen else {
            return Err(None);
        };
        let bag = match how {
            Pack::Pouch => String::new(),
            Pack::Bag => {
                guard(bag)?;
                let bag = bag.trim();
                if number_form(bag).is_empty() {
                    return Err(None);
                }
                if bag.eq_ignore_ascii_case(NO_NUMBER) {
                    NO_NUMBER.to_owned()
                } else {
                    bag.to_owned()
                }
            }
        };
        if self.stale(now) {
            return Err(Some(words::KIT_CHANGED.to_owned()));
        }
        Ok(Move::Packed {
            person: self.person,
            how,
            bag,
        })
    }
}

/// What a typed word leads to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answered {
    /// One more question: show its text and answer it. Nothing is to be saved yet.
    Question(Giving),
    /// The kit is given: the move to save.
    Give(Move),
}

/// One packed kit being given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Giving {
    person: usize,
    /// The person's record at [Give it], boxed to keep [`Answered`] small.
    was: Box<PersonState>,
    name: String,
    text: String,
    expected: Expected,
}

/// What the holder types when a kit is given.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Expected {
    /// The title of the lowest plate in a pouch; `other` has a plate with the same title.
    Title { letter: char, other: Option<String> },
    /// Whose kit the page names (KP-64a), after a title that two people's plates share.
    Whose(String),
    /// The bag's number.
    Number(String),
    /// The name on a bag without a number.
    Name(String),
}

impl Giving {
    /// Whether the person's record is no longer the one this started from.
    pub fn stale(&self, now: &KitsModel) -> bool {
        now.person_state(self.person) != Some(&*self.was)
    }

    /// KP-64, KP-64a, KP-65 or KP-65a.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The word typed: the next question, or the move to save. `now` is the page as it is.
    /// `Err` is KP-68, the field guard's text, or that the kit changed since [Give it].
    pub fn answer(&self, now: &KitsModel, typed: &str) -> Result<Answered, String> {
        guard(typed)?;
        if self.stale(now) {
            return Err(words::KIT_CHANGED.to_owned());
        }
        let same = |n: &str| super::people::same_form(typed) == super::people::same_form(n);
        let (right, word) = match &self.expected {
            Expected::Title { letter, .. } => (is_title(typed, *letter), GivenWord::Title),
            Expected::Whose(n) => (same(n), GivenWord::Title),
            Expected::Number(n) => (number_form(typed) == number_form(n), GivenWord::Seal),
            Expected::Name(n) => (same(n), GivenWord::Seal),
        };
        if !right {
            return Err(words::KP_68.to_owned());
        }
        if let Expected::Title {
            other: Some(other), ..
        } = &self.expected
        {
            return Ok(Answered::Question(self.whose(other)));
        }
        Ok(Answered::Give(Move::Given {
            person: self.person,
            word,
        }))
    }

    /// KP-64a. `name` is the person being given the kit.
    fn whose(&self, other: &str) -> Giving {
        Giving {
            person: self.person,
            was: self.was.clone(),
            name: self.name.clone(),
            text: words::KP_64A
                .replace("<other>", other)
                .replace("<name>", &self.name),
            expected: Expected::Whose(self.name.clone()),
        }
    }
}

impl KitsModel {
    fn at(&self, i: usize) -> Option<(&Person, &PersonState, State)> {
        Some((
            self.people.get(i)?,
            self.record.people.get(i)?,
            self.state(i)?,
        ))
    }

    fn entry(&self, i: usize, seat: u8) -> Option<&SeedEntry> {
        self.record
            .people
            .get(i)?
            .seeds
            .iter()
            .find(|s| s.seat == seat)
    }

    /// What S5 still lacks, in KP-57's order.
    fn unmet(&self, i: usize) -> Vec<Unmet> {
        let Some((person, state, _)) = self.at(i) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        if state.oldbag != Some(true) {
            let mut code = 0;
            for (k, card) in self.cards(i).iter().enumerate() {
                let ticks = state.ticks.get(code..code + card.strings.len());
                if !ticks.is_some_and(|t| t.iter().all(|t| *t)) {
                    out.push(Unmet::Card(k + 1));
                }
                code += card.strings.len();
            }
        }
        let seeds = self.kit_seeds(i);
        out.extend(
            seeds
                .iter()
                .filter(|s| self.entry(i, s.seat()).is_none())
                .map(|s| Unmet::SeedPlate(plate_number(person, s.seat()))),
        );
        if state.page.is_none() {
            out.push(Unmet::Page);
        }
        let passphrase = seeds
            .iter()
            .any(|s| self.entry(i, s.seat()).is_some_and(|e| e.passphrase));
        if passphrase && person.role == Role::Heir && state.arranged.is_none() {
            out.push(Unmet::Arranged);
        }
        out
    }

    /// [Pack it].
    pub fn start_pack(&self, i: usize) -> Result<Packing, PackRefusal> {
        let (person, state, now) = self.at(i).ok_or(PackRefusal::NotNow)?;
        if !now.closed() && state.opened() && self.record.moved.is_none() {
            return Err(PackRefusal::CoinsNotMoved);
        }
        match now {
            State::ReadyToPack => {}
            State::WaitingForSeedPlate | State::Checking { .. } | State::NotStarted => {
                return Err(PackRefusal::Unmet(self.unmet(i)));
            }
            _ => return Err(PackRefusal::NotNow),
        }
        let seeds = self.kit_seeds(i);
        let asks: Vec<Ask> = seeds
            .iter()
            .enumerate()
            .map(|(k, s)| {
                let twin = seeds.iter().take(k).any(|e| e.letter == s.letter);
                self.ask(i, person, s, twin)
            })
            .collect();
        let close = self.close_texts(i, person, state, &seeds)?;
        let mut packing = Packing {
            person: i,
            name: person.name.clone(),
            was: state.clone(),
            letters: person.seeds.iter().map(|s| s.letter).collect(),
            seats: seeds.iter().map(|s| (s.seat(), s.letter)).collect(),
            asks,
            at: 0,
            envelope_at: 0,
            lacking: Vec::new(),
            screen: Screen::CannotFind,
            close,
        };
        packing.screen = packing.next();
        Ok(packing)
    }

    /// Who holds the first other seed of the Refugium with this letter, seats rising,
    /// leaving out the seeds of the person `but`.
    fn same_letter(&self, seed: &Seed, but: Option<usize>) -> Option<&Person> {
        self.people
            .iter()
            .enumerate()
            .filter(|(i, _)| Some(*i) != but)
            .flat_map(|(_, p)| p.seeds.iter().map(move |s| (s, p)))
            .filter(|(s, _)| s.seat() != seed.seat() && s.letter == seed.letter)
            .min_by_key(|(s, _)| s.seat())
            .map(|(_, p)| p)
    }

    /// `twin`: an earlier seed of this kit has the same letter.
    fn ask(&self, i: usize, person: &Person, seed: &Seed, twin: bool) -> Ask {
        let entry = self.entry(i, seed.seat());
        let title = if entry.is_some_and(|e| e.copy == "paper") {
            words::KP_58_PAPER
        } else {
            words::KP_58
        };
        // The kit's seeds with this title, and those of them that grow from a root plate. The
        // question of a root-grown seed is about the root, so it rules out none of the plates.
        let same: Vec<u8> = self
            .kit_seeds(i)
            .iter()
            .filter(|s| s.letter == seed.letter)
            .map(Seed::seat)
            .collect();
        let rooted = same
            .iter()
            .filter(|&&s| self.entry(i, s).is_some_and(|e| e.from == "root"))
            .count();
        let root = entry.is_some_and(|e| e.from == "root");
        let second = if root && rooted > 1 {
            words::KP_60F
        } else if root {
            words::KP_60A
        } else if rooted > 0 && same.len() - rooted > 1 {
            words::KP_60E
        } else if rooted > 0 {
            words::KP_60D
        } else if twin {
            words::KP_60C
        } else if self.same_letter(seed, None).is_some() {
            // The title is on another seed's plate too: only the words tell them apart.
            words::KP_60B
        } else {
            words::KP_60
        };
        // Another person's plate with this title (KP-58a), then the person's own (KP-58c).
        let mut envelope: Vec<String> = self
            .same_letter(seed, Some(i))
            .map(|o| {
                words::KP_58A
                    .replace("<other>", &o.name)
                    .replace("<NAME>", &person.name.to_uppercase())
            })
            .into_iter()
            .collect();
        if twin {
            envelope.push(
                words::KP_58C
                    .replace("<name>", &person.name)
                    .replace("<L>", &seed.letter.to_string()),
            );
        }
        // A seat is on no plate: it names a seed only where the question's other words (the one
        // that grows from a root, or the one that does not) fit that seed alone.
        let seat = super::seed_label(seed.letter, seed.seat(), same.len());
        let grown = if second == words::KP_60A {
            seat.clone()
        } else {
            format!("SEED {}", seed.letter)
        };
        Ask {
            seat: seed.seat(),
            letter: seed.letter,
            root,
            title: title.replace("<name>", &person.name),
            envelope,
            second: second
                .replace("SEED <L>", &grown)
                .replace("<seed>", &seat)
                .replace("<name>", &person.name),
        }
    }

    /// KP-62, KP-62a to KP-62c and KP-63.
    fn close_texts(
        &self,
        i: usize,
        person: &Person,
        state: &PersonState,
        seeds: &[Seed],
    ) -> Result<(Vec<String>, Pack), PackRefusal> {
        let upper = person.name.to_uppercase();
        let (mut texts, how) = match person.role {
            Role::Owner => (
                vec![
                    words::KP_62.replace("<NAME>", &upper),
                    words::KP_62_OWN.to_owned(),
                ],
                Pack::Pouch,
            ),
            Role::CoSigner => {
                let locked = self.kinds(i).iter().flatten().any(|(_, kind)| {
                    matches!(
                        kind.base(),
                        super::paths::Kind::Date | super::paths::Kind::Rest
                    )
                });
                let pouch = if locked {
                    words::KP_62_STICK
                } else {
                    words::KP_62
                };
                let mut texts = vec![pouch.replace("<NAME>", &upper)];
                if seeds
                    .iter()
                    .any(|s| self.entry(i, s.seat()).is_some_and(|e| e.passphrase))
                {
                    texts.push(words::KP_62B.to_owned());
                }
                (texts, Pack::Pouch)
            }
            Role::Heir if state.oldbag == Some(true) => {
                (vec![words::KP_62C.replace("<NAME>", &upper)], Pack::Bag)
            }
            Role::Heir => {
                let owner = self
                    .people
                    .iter()
                    .find(|p| p.role == Role::Owner)
                    .ok_or(PackRefusal::NoOwnerName)?;
                let text = words::KP_62A
                    .replace("<day>", &self.today())
                    .replace("<owner>", &owner.name)
                    .replace("<NAME>", &upper);
                (vec![text], Pack::Bag)
            }
        };
        // The owner would tell herself.
        let told = seeds.iter().filter(|_| person.role != Role::Owner);
        texts.extend(told.map(|s| {
            words::KP_63
                .replace("<L>", &s.letter.to_string())
                .replace("<name>", &person.name)
        }));
        Ok((texts, how))
    }

    /// [Give it]: a packed kit that is not the holder's own set.
    pub fn giving(&self, i: usize) -> Option<Giving> {
        let (person, state, now) = self.at(i)?;
        if now != State::Packed || person.role == Role::Owner {
            return None;
        }
        let packed = state.packed.as_ref()?;
        let (template, expected) = match packed.how {
            Pack::Pouch => {
                let seed = self.kit_seeds(i).into_iter().min_by_key(Seed::seat)?;
                (
                    words::KP_64.replace("<n>", &plate_number(person, seed.seat())),
                    Expected::Title {
                        letter: seed.letter,
                        other: self.same_letter(&seed, Some(i)).map(|p| p.name.clone()),
                    },
                )
            }
            Pack::Bag if packed.bag == NO_NUMBER => (
                words::KP_65A.to_owned(),
                Expected::Name(person.name.clone()),
            ),
            Pack::Bag => (
                words::KP_65.to_owned(),
                Expected::Number(packed.bag.clone()),
            ),
        };
        Some(Giving {
            person: i,
            was: Box::new(state.clone()),
            name: person.name.clone(),
            text: template.replace("<name>", &person.name),
            expected,
        })
    }

    /// KP-67, on a given kit.
    pub fn held_since(&self, i: usize) -> Option<String> {
        let (person, state, now) = self.at(i)?;
        if now != State::Given {
            return None;
        }
        let day = &state.given.as_ref()?.day;
        Some(
            words::KP_67
                .replace("<name>", &person.name)
                .replace("<day>", day),
        )
    }

    /// KP-66, before a packed bag is unpacked; a pouch asks nothing.
    pub fn unpack_question(&self, i: usize) -> Option<&'static str> {
        let (_, state, now) = self.at(i)?;
        (now == State::Packed && state.packed.as_ref()?.how == Pack::Bag).then_some(words::KP_66)
    }

    /// KP-14, for a bag sealed under the old rule.
    pub fn old_bag_text(&self, i: usize) -> Option<String> {
        let (person, state, _) = self.at(i)?;
        if person.role != Role::Heir || state.oldbag != Some(true) {
            return None;
        }
        let letters: Vec<char> = self.kit_seeds(i).iter().map(|s| s.letter).collect();
        let text = match letters.as_slice() {
            [] => return None,
            [l] => page_words::KP_14.replace("<L>", &l.to_string()),
            _ => page_words::KP_14_TWO.replace("SEED F and SEED G", &super::seed_names(&letters)),
        };
        Some(
            text.replace("<NAME>", &person.name.to_uppercase())
                .replace("<name>", &person.name),
        )
    }

    /// The row of an old bag's cards.
    pub fn old_bag_cards_row(&self, i: usize) -> Option<&'static str> {
        let (person, state, _) = self.at(i)?;
        (person.role == Role::Heir && state.oldbag == Some(true) && !self.kit_seeds(i).is_empty())
            .then_some(words::OLD_BAG_CARDS)
    }

    /// Whether the last 365 days hold a look at the seal, or the day the kit was given.
    fn looked(&self, state: &PersonState) -> bool {
        let day = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok();
        let Some(today) = day(&self.today()) else {
            return false;
        };
        state
            .seals
            .iter()
            .map(|s| &s.day)
            .chain(state.given.as_ref().map(|g| &g.day))
            .filter_map(|s| day(s))
            .any(|d| (0..LOOK_DAYS).contains(&(today - d).num_days()))
    }

    /// KP-69 for an heir's given kit that no look of the last 365 days covers; KP-69a when the
    /// kit only counts as given (KP-12) and so has no seal. `records` are the item's, for the
    /// wallets' names.
    pub fn yearly_look(&self, records: &[Record], i: usize) -> Option<String> {
        let (person, state, now) = self.at(i)?;
        if now != State::Given || person.role != Role::Heir || self.looked(state) {
            return None;
        }
        // mr's calls need its stack.
        let seen = std::thread::scope(|scope| {
            std::thread::Builder::new()
                .stack_size(mr_codec::par::STACK_BYTES)
                .spawn_scoped(scope, || self.rests(records, &person.seats()))
                .ok()
                .and_then(|h| h.join().ok())
                .flatten()
        })?;
        let holder = state
            .given
            .as_ref()
            .is_some_and(|g| g.word == GivenWord::Holder);
        let ask = if holder { words::KP_69A } else { words::KP_69 };
        let mut out = vec![ask.replace("<name>", &person.name)];
        for ((wallet, wait), policy) in seen.iter().zip(&self.read.wallets) {
            let Some((kind, value)) = *wait else {
                continue;
            };
            // Whole days; blocks by the lower estimate, 9 minutes a block.
            let (template, mark, days) = if kind == LockKind::Blocks {
                (words::KP_69_REST, "<d1>", value * 540 / 86_400)
            } else {
                (words::KP_69_REST_DAYS, "<D>", value * 512 / 86_400)
            };
            let text = if days == 0 {
                words::KP_69_REST_SHORT.to_owned()
            } else {
                template.replace(mark, &days.to_string())
            };
            let text = if !policy.taproot && policy.paths.iter().all(|p| !p.locks.is_empty()) {
                text.split_once(" If you do not want")
                    .map_or(text.as_str(), |p| p.0)
            } else {
                text.as_str()
            };
            out.push(text.replace("<name>", &person.name).replace("<w>", wallet));
        }
        for (wallet, (name, _)) in self.read.wallets.iter().zip(&seen) {
            if let Some(text) = self.signers_needed(&wallet.paths) {
                out.push(text.replace("<w>", name));
            }
        }
        Some(out.join(" "))
    }

    /// KP-69's sentence asking the people in the wallet's paths with no lock, the owner left
    /// out, when there is such a path and no one person signs one alone. `<w>` is left to fill.
    fn signers_needed(&self, paths: &[Spend]) -> Option<String> {
        let open: Vec<&Spend> = paths.iter().filter(|p| p.locks.is_empty()).collect();
        let one = open
            .iter()
            .any(|p| self.people.iter().any(|x| p.alone(&x.seats())));
        if open.is_empty() || one {
            return None;
        }
        let names: Vec<&str> = self
            .people
            .iter()
            .filter(|x| x.role != Role::Owner)
            .filter(|x| {
                let own = x.seats();
                open.iter().any(|p| !p.seats.is_disjoint(&own))
            })
            .map(|x| x.name.as_str())
            .collect();
        Some(match names.split_last()? {
            (last, []) => words::KP_69_MORE_ONE.replace("<name>", last),
            (last, rest) => words::KP_69_MORE.replace(
                "<names of the people in such a path>",
                &format!("{} and {last}", rest.join(", ")),
            ),
        })
    }

    /// Each wallet's name, and the shortest waiting time after which `own` spends from it
    /// alone, over every epoch that counts (spec 8.2); a block or date it also needs has come,
    /// as a synced node says.
    #[allow(clippy::type_complexity)]
    fn rests(
        &self,
        records: &[Record],
        own: &BTreeSet<u8>,
    ) -> Option<Vec<(String, Option<(LockKind, i64)>)>> {
        let decoded = mr_codec::app::common::read_card(&self.read.card, self.read.network).ok()?;
        let notes: String = super::text_of(records, KIND_KIT_NOTES)
            .collect::<Vec<_>>()
            .join("\n");
        let mut shape_words = Vec::new();
        for k in 0..decoded.shape_count() {
            let shape = decoded.shape(k).ok()?;
            shape_words.push(crate::balance::title::shape_words(shape.evaluator(), false));
        }
        let titles = crate::balance::title::refuge_titles(
            &crate::balance::title::kit_note_names(&notes, decoded.shape_count()),
            &shape_words,
        );
        let node = &self.seams.node;
        let mut out = Vec::new();
        for (k, wallet) in self.read.wallets.iter().enumerate() {
            let shape = decoded.shape(k).ok()?;
            let seats = shape.seats();
            let in_use = *wallet.epoch.as_ref().unwrap_or(&0);
            let mut epochs: BTreeSet<u64> = match (&node.tip, &node.coins) {
                (None, _) => BTreeSet::from([0]),
                (Some(_), Some(coins)) => coins.get(k).cloned().unwrap_or_default(),
                (Some(_), None) => (0..=in_use).collect(),
            };
            if node.tip.is_some() {
                epochs.insert(in_use);
            }
            // By length in seconds, one entry each.
            let mut waits: BTreeMap<i64, (LockKind, i64)> = BTreeMap::new();
            // A wallet `own` opens alone today has no lock to speak of.
            if !wallet
                .paths
                .iter()
                .any(|p| p.locks.is_empty() && p.alone(own))
            {
                for &e in &epochs {
                    for (p, q) in shape.evaluator().member_key_sets(e, 0).ok()?.iter() {
                        let mut spend = Spend::new(p, q, &seats);
                        spend.ask(shape.evaluator(), p, &seats, &paths::asked(&self.people));
                        if !spend.alone(own) || !come(&spend, node.tip) {
                            continue;
                        }
                        // Of two waiting times of one path the longer one.
                        let wait = spend
                            .locks
                            .iter()
                            .filter_map(|&(kind, v)| match kind {
                                LockKind::Blocks => Some((v * 600, (kind, v))),
                                LockKind::Seconds => Some((v * 512, (kind, v))),
                                LockKind::Height | LockKind::Time => None,
                            })
                            .max_by_key(|w| w.0);
                        if let Some((secs, lock)) = wait {
                            waits.insert(secs, lock);
                        }
                    }
                }
            }
            out.push((
                titles.get(k).cloned().unwrap_or_default(),
                waits.into_values().next(),
            ));
        }
        Some(out)
    }
}

/// Whether every block and date of the path has come; with no synced node none is known to
/// have come.
fn come(spend: &Spend, tip: Option<Tip>) -> bool {
    spend.locks.iter().all(|&(kind, value)| {
        let value = u64::try_from(value).unwrap_or(0);
        match kind {
            LockKind::Height => tip.is_some_and(|t| t.blocks >= value),
            LockKind::Time => tip.is_some_and(|t| t.mediantime > value),
            LockKind::Blocks | LockKind::Seconds => true,
        }
    })
}
