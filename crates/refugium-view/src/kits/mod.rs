//! The Kits page's model (kits spec slice 1): who is on it, what each kit holds, what a person
//! can do, the record and its moves, and the files. A move counts only once its save answers Ok:
//! [`KitsModel::propose`], the save, then [`KitsModel::commit`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use miniscript::bitcoin::bip32::{DerivationPath, Fingerprint, Xpub};
use mr_codec::plates::Slot;
use mr_codec::render::{SeatKey, seat_check_over, seat_key};
use mr_codec::seatcheck;
use mr_codec::sitting::kit_files::{self, CopyKind, From, KitKey, KitRequest, KitSeed, SeedHammer};
use refugium_node::node::Tip;
use refugium_words::kits as words;

use crate::balance::receive::RealAddressApi;
use crate::saveload::file::{Clock, Random};
use crate::saveload::format::{KIND_KIT_NOTES, KIND_KITS, Record};

pub mod check;
pub mod cover;
pub mod endings;
pub mod files;
pub mod gone;
pub mod moves;
pub mod pack;
pub mod page;
pub mod paths;
pub mod people;
pub mod record;
pub mod request;
pub mod states;

use check::{CheckFound, CheckRefusal};
use endings::Ending;
use files::PlanFile;
use moves::{Move, PersonKit, Refusal};
use paths::{Kind, Spend};
use people::{KitCard, Names, NamesNeed, Person, Seed};
use record::{Form, KitsRecord, PersonState, Role, SeedEntry, Where};
use request::WriteError;
use states::State;

/// The Kits page and its buttons are shown.
pub const KITS_PAGE: bool = true;
/// The address a heir downloads this program from. It is printed on paper that must hold for
/// decades: the repository is never renamed, moved or made private.
pub const DOWNLOAD_ADDRESS: Option<&str> = Some("https://github.com/bg002h/refugium-wallet");
/// The key that signs every release (`packaging/refugium-release.pub`, second line). It is printed
/// beside [`DOWNLOAD_ADDRESS`] and changes only when the key is lost or stolen: every page is then
/// printed again.
pub const RELEASE_KEY: &str = "@RELEASE_KEY@";
/// The command of KP-20.
pub const KIT_SEED_COMMAND: &str = "mr-sitting kit-seed --request refugium-kit-request-<set8>.txt --check refugium-kit-check-<L><seat>-<req4>.txt";
/// The command of KP-22.
pub const KIT_WRITE_COMMAND: &str = "mr-sitting kit-write --kit <file>";

/// What the page knows of the node.
#[derive(Clone, Debug, Default)]
pub struct NodeView {
    /// The node's state, as its line shows it.
    pub state: String,
    /// The tip of a synced node.
    pub tip: Option<Tip>,
    /// Each wallet's epochs that hold a coin; `None`: the setup is not watched on this node.
    pub coins: Option<Vec<BTreeSet<u64>>>,
}

/// What the page takes from outside (spec 14).
#[derive(Clone)]
pub struct Seams {
    /// The online computer's clock.
    pub clock: Arc<dyn Clock>,
    /// The random source.
    pub random: Arc<dyn Random>,
    /// The node.
    pub node: NodeView,
    /// [`DOWNLOAD_ADDRESS`].
    pub address: Option<&'static str>,
    /// Whether this is a release build.
    pub release: bool,
}

/// A seat without its public key or its check number (KP-03).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missing {
    /// The seat.
    pub seat: u8,
    /// Its seed's letter.
    pub letter: char,
    /// The person the kit notes give the seed to.
    pub name: Option<String>,
    /// Another seat of the card has the same letter.
    pub shared: bool,
    /// No public key.
    pub key: bool,
    /// No check number.
    pub check: bool,
}

/// KP-03 with its list: one entry per seat, seats rising.
pub fn missing_text(missing: &[Missing]) -> String {
    let entries: Vec<String> = missing
        .iter()
        .map(|m| {
            let mut s = format!("SEED {}", m.letter);
            if m.shared {
                s.push_str(&words::seat_at(m.seat));
            }
            if let Some(name) = &m.name {
                s.push_str(&format!(" ({name})"));
            }
            s.push_str(match (m.key, m.check) {
                (true, true) => words::KEY_CHECK_NUMBER,
                (true, false) => words::KEY_ONLY,
                _ => words::CHECK_NUMBER,
            });
            s
        })
        .collect();
    words::KP_03.replace(
        "<list, as SEED F (bob): key, check number>",
        &entries.join("; "),
    )
}

/// Why the page does not open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenKits {
    /// The item holds no card this program reads.
    NoCard,
    /// KP-03.
    Missing(Vec<Missing>),
    /// KP-04, KP-05 or KP-94: the names are asked. `seeds` are the card's, `unlocked` the
    /// seats with an unlocked path.
    Names {
        /// What is still needed.
        need: NamesNeed,
        /// The card's seeds.
        seeds: Vec<Seed>,
    },
}

/// The key of one seat, public only.
#[derive(Clone, Debug)]
struct Key {
    strings: Vec<String>,
    /// The plate's own, else the one the card gives the seat.
    fingerprint: Option<Fingerprint>,
    path: DerivationPath,
    xpub: Xpub,
    /// The wallets that the plate names, as it was read.
    names: Vec<[u8; 4]>,
}

/// One wallet of the card.
#[derive(Clone, Debug)]
pub struct Wallet {
    /// Its paths at the epoch in use.
    pub paths: Vec<Spend>,
    /// The epoch in use, or `first_epoch`'s refusal (KP-50a).
    pub epoch: Result<u64, String>,
    /// Its descriptors begin `tr(`.
    pub taproot: bool,
}

/// What the card and the records hold.
struct Read {
    set: String,
    digest: String,
    network: mr_codec::api::Network,
    letters: Vec<char>,
    keys: BTreeMap<u8, Key>,
    checks: BTreeSet<u8>,
    wallets: Vec<Wallet>,
    /// Each wallet's title part, as Balance shows it, in the order of `wallets`.
    names: Vec<String>,
    card: Vec<String>,
}

/// The record after a move, not yet saved.
#[derive(Clone, Debug)]
pub struct Pending {
    record: KitsRecord,
}

impl Pending {
    /// The bytes the save writes.
    pub fn bytes(&self) -> Vec<u8> {
        self.record.to_bytes()
    }
}

/// What a press of [<name> has it] asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HasIt {
    /// KP-95: another seed of the person stays in the kit.
    Kp95(String),
    /// KP-12: every other seed is with the person.
    Kp12(String),
}

/// The Kits page's model.
pub struct KitsModel {
    read: Read,
    people: Vec<Person>,
    record: KitsRecord,
    other_card: bool,
    read_only: bool,
    several: bool,
    seams: Seams,
}

/// `SEED A`, or `SEED A, seat @1` when `of_letter` seeds of one sentence have the letter
/// (spec 6.1).
pub fn seed_label(letter: char, seat: u8, of_letter: usize) -> String {
    if of_letter > 1 {
        words::seed_seat(letter, seat)
    } else {
        format!("SEED {letter}")
    }
}

fn join_and(names: &[String]) -> String {
    match names.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// `SEED F`, `SEED F and SEED G`, `SEED F, SEED G and SEED H`.
pub fn seed_names(letters: &[char]) -> String {
    let names: Vec<String> = letters.iter().map(|l| format!("SEED {l}")).collect();
    join_and(&names)
}

fn text_of(records: &[Record], kind: u16) -> impl Iterator<Item = &str> {
    records
        .iter()
        .filter(move |r| r.kind == kind)
        .filter_map(|r| std::str::from_utf8(&r.data).ok())
}

/// What an earlier card's list says of things in the world, for the new list: each person whose kit
/// was lost or whose seal was found open, with those marks and nothing of its checks. They go to
/// every present person who shares a seat with the marked one, whatever the names. Where seats
/// say nothing (the entry has none, or the set is another: not `same_set`), the name decides. An
/// entry that fits nobody stays, last. That a kit was packed, given or destroyed is said only of
/// a person with the very same seats.
fn still_true(old: &KitsRecord, same_set: bool, people: &[Person]) -> Vec<PersonState> {
    let marked: Vec<&PersonState> = old
        .people
        .iter()
        .filter(|p| p.lost() || p.opened())
        .collect();
    let fits = |p: &PersonState, q: &Person| {
        if same_set && !p.seats.is_empty() {
            p.seats.iter().any(|s| q.seats().contains(s))
        } else {
            people::same_form(&p.name) == people::same_form(&q.name)
        }
    };
    let bad = |mut state: PersonState, from: &[&PersonState]| {
        state.gone = from.iter().find(|p| p.lost()).and_then(|p| p.gone.clone());
        state.seals = from.iter().flat_map(|p| p.seals.clone()).collect();
        state
    };
    let here = people.iter().filter_map(|q| {
        let from: Vec<&PersonState> = marked.iter().copied().filter(|p| fits(p, q)).collect();
        let list = from.first()?.list.clone();
        let seats: Vec<u8> = q.seats().into_iter().collect();
        let new = PersonState::new(q.name.clone(), q.role, seats, list, 0);
        let mut state = bad(new, &from);
        let same = |p: &&&PersonState| {
            same_set && p.seats.iter().copied().collect::<BTreeSet<u8>>() == q.seats()
        };
        if let Some(p) = from.iter().find(same) {
            state.packed = p.packed.clone();
            state.given = p.given.clone();
            state.gone = state.gone.or_else(|| p.gone.clone());
        }
        Some(state)
    });
    let nobody = marked
        .iter()
        .filter(|p| !people.iter().any(|q| fits(p, q)))
        .map(|p| {
            let new = PersonState::new(p.name.clone(), p.role, Vec::new(), p.list.clone(), 0);
            bad(new, &[*p])
        });
    here.chain(nobody).collect()
}

impl KitsModel {
    /// Open the page on a saved item's records. `names`: what KP-04, KP-05 and KP-94 answered,
    /// used when neither the kit notes nor the record hold the names. `several`: the file holds
    /// more than one Refugium.
    pub fn open(
        records: &[Record],
        seams: Seams,
        names: Option<&Names>,
        several: bool,
    ) -> Result<KitsModel, OpenKits> {
        // mr's calls need its stack.
        let read = std::thread::scope(|scope| {
            std::thread::Builder::new()
                .stack_size(mr_codec::par::STACK_BYTES)
                .spawn_scoped(scope, || read_item(records, &seams.node))
                .ok()
                .and_then(|h| h.join().ok())
                .flatten()
        })
        .ok_or(OpenKits::NoCard)?;
        let fingerprints: Vec<Option<Fingerprint>> = (0..read.letters.len())
            .map(|i| {
                u8::try_from(i)
                    .ok()
                    .and_then(|s| read.keys.get(&s))
                    .and_then(|k| k.fingerprint)
            })
            .collect();
        let seeds = people::seeds(&read.letters, &fingerprints);
        let notes: String = text_of(records, KIND_KIT_NOTES)
            .collect::<Vec<_>>()
            .join("\n");
        let named = people::from_notes(&notes, &seeds, &fingerprints);
        let missing: Vec<Missing> = (0..read.letters.len())
            .filter_map(|i| {
                let seat = u8::try_from(i).ok()?;
                let key = !read.keys.contains_key(&seat);
                let check = !read.checks.contains(&seat);
                (key || check).then(|| Missing {
                    seat,
                    letter: read.letters[i],
                    shared: read
                        .letters
                        .iter()
                        .filter(|l| **l == read.letters[i])
                        .count()
                        > 1,
                    name: named.as_ref().and_then(|p| {
                        p.iter()
                            .find(|p| p.seats().contains(&seat))
                            .map(|p| p.name.clone())
                    }),
                    key,
                    check,
                })
            })
            .collect();
        if !missing.is_empty() {
            return Err(OpenKits::Missing(missing));
        }
        let unlocked: BTreeSet<u8> = read
            .wallets
            .iter()
            .flat_map(|w| &w.paths)
            .filter(|p| p.locks.is_empty())
            .flat_map(|p| p.seats.clone())
            .collect();
        let stored = records
            .iter()
            .find(|r| r.kind == KIND_KITS)
            .map(|r| KitsRecord::read(&r.data));
        let read_only = matches!(stored, Some(None));
        let stored = stored.flatten();
        let other_card = stored
            .as_ref()
            .is_some_and(|r| r.set != read.set || r.card != read.digest);
        let (kept, earlier) = if other_card {
            (None, stored)
        } else {
            (stored, None)
        };
        let mut people = match named {
            Some(p) => p,
            None => match kept.as_ref().and_then(|r| people_of(r, &seeds)) {
                Some(p) => p,
                None => people::from_names(names.unwrap_or(&Names::default()), &seeds, &unlocked)
                    .map_err(|need| OpenKits::Names {
                    need,
                    seeds: seeds.clone(),
                })?,
            },
        };
        people::sort(&mut people);
        let mut read = read;
        ask_over(&mut read, &paths::asked(&people));
        let record = kept.unwrap_or_else(|| {
            let mut new = KitsRecord::new(&read.set, &read.digest);
            if let Some(old) = &earlier {
                new.people = still_true(old, old.set == read.set, &people);
            }
            new
        });
        let mut model = KitsModel {
            record,
            read,
            people,
            other_card,
            read_only,
            several,
            seams,
        };
        model.record = model.synced(&model.record);
        Ok(model)
    }

    /// The record with one state per person in the page's order. A list that no longer fits
    /// makes every tick 0 (not on a kit whose work is over). A state of nobody here is kept.
    fn synced(&self, record: &KitsRecord) -> KitsRecord {
        let mut out = record.clone();
        let mut old = std::mem::take(&mut out.people);
        for person in &self.people {
            let cards = self.cards_of(person);
            let list = people::list_hash(&cards);
            let codes = people::codes(&cards).len();
            let form = people::same_form(&person.name);
            // Names can change, even by swapping. Prefer exact seats to a name.
            let seats: Vec<_> = person.seats().into_iter().collect();
            let matches: Vec<_> = old
                .iter()
                .enumerate()
                .filter(|(_, s)| s.seats == seats)
                .collect();
            let found = match matches.as_slice() {
                [(i, _)] if !seats.is_empty() => Some(*i),
                // No state has these very seats: the notes split a kit or joined two, or the
                // state has no seats. The name decides, for a state that shares a seat or has
                // none, so a lost kit, an open seal and a delivered kit stay with their person.
                [] => old.iter().position(|s| {
                    people::same_form(&s.name) == form
                        && (s.seats.is_empty() || s.seats.iter().any(|seat| seats.contains(seat)))
                }),
                _ => matches
                    .iter()
                    .find_map(|(i, s)| (people::same_form(&s.name) == form).then_some(*i)),
            };
            let mut state = match found {
                Some(i) => old.remove(i),
                None => PersonState::new(
                    person.name.clone(),
                    person.role,
                    seats.clone(),
                    list.clone(),
                    codes,
                ),
            };
            state.name = person.name.clone();
            state.role = person.role;
            if state.seats != seats {
                state.wheres.retain(|seat, _| seats.contains(seat));
                state.seeds.retain(|entry| seats.contains(&entry.seat));
            }
            state.seats = seats;
            let kit = self.person_kit(person);
            if (state.list != list || state.ticks.len() != codes)
                && !states::state(&state, &kit.shape(&state), record.moved.is_some()).closed()
            {
                state.list = list;
                state.ticks = vec![false; codes];
            }
            out.people.push(state);
        }
        // Every seat is one of `people`'s: a state of nobody here claims none.
        for state in &mut old {
            state.seats.clear();
            state.wheres.clear();
        }
        out.people.append(&mut old);
        out
    }

    fn cards_of(&self, person: &Person) -> Vec<KitCard> {
        let keys = self
            .read
            .keys
            .iter()
            .map(|(s, k)| (*s, k.strings.clone()))
            .collect();
        people::kit_cards(&self.read.card, &keys, person)
    }

    fn person_kit(&self, person: &Person) -> PersonKit {
        PersonKit {
            seeds: person.seeds.iter().map(Seed::seat).collect(),
            cards: self
                .cards_of(person)
                .iter()
                .map(|c| c.strings.len())
                .collect(),
        }
    }

    /// The people, in the order of the page.
    pub fn people(&self) -> &[Person] {
        &self.people
    }

    /// The place of the person `name`.
    pub fn person(&self, name: &str) -> Option<usize> {
        let form = people::same_form(name);
        self.people
            .iter()
            .position(|p| people::same_form(&p.name) == form)
    }

    /// The record as the page reads it.
    pub fn record(&self) -> &KitsRecord {
        &self.record
    }

    /// The person's part of the record.
    pub fn person_state(&self, i: usize) -> Option<&PersonState> {
        self.record.people.get(i)
    }

    /// Whether the record is an earlier card's (KP-06).
    pub fn other_card(&self) -> bool {
        self.other_card
    }

    /// The text at the top of a page that writes nothing, or asks for a new list.
    pub fn notice(&self) -> Option<&'static str> {
        if self.read_only {
            Some(words::KP_07)
        } else if self.other_card {
            Some(words::KP_06)
        } else {
            None
        }
    }

    /// The lost kits and open seals of an earlier card's list that fit nobody here, a line each.
    pub fn marks_of_nobody(&self) -> Vec<String> {
        self.record
            .people
            .iter()
            .skip(self.people.len())
            .filter_map(|p| {
                let text = if p.lost() {
                    words::KP_06A
                } else if p.opened() {
                    words::KP_06B
                } else {
                    return None;
                };
                Some(text.replace("<name>", &p.name))
            })
            .collect()
    }

    /// The card's wallets.
    pub fn wallets(&self) -> &[Wallet] {
        &self.read.wallets
    }

    /// The kinds of the person's paths, wallet by wallet: (path's place, kind).
    pub fn kinds(&self, i: usize) -> Vec<Vec<(usize, Kind)>> {
        let own = self.people.get(i).map(Person::seats).unwrap_or_default();
        self.read
            .wallets
            .iter()
            .map(|w| paths::for_wallet(&w.paths, &own, w.taproot, self.seams.node.tip))
            .collect()
    }

    /// The person's kit cards, in kit order.
    pub fn cards(&self, i: usize) -> Vec<KitCard> {
        self.people
            .get(i)
            .map(|p| self.cards_of(p))
            .unwrap_or_default()
    }

    /// The person's state.
    pub fn state(&self, i: usize) -> Option<State> {
        let p = self.record.people.get(i)?;
        let kit = self.person_kit(self.people.get(i)?);
        Some(states::state(p, &kit.shape(p), self.record.moved.is_some()))
    }

    /// The person's seeds of the kit (not brought), by first seat.
    pub fn kit_seeds(&self, i: usize) -> Vec<Seed> {
        let (Some(person), Some(state)) = (self.people.get(i), self.record.people.get(i)) else {
            return Vec::new();
        };
        person
            .seeds
            .iter()
            .filter(|s| state.wheres.get(&s.seat()) != Some(&Where::Person))
            .cloned()
            .collect()
    }

    /// The day of the online computer.
    pub fn today(&self) -> String {
        let now = self.seams.clock.now_secs();
        let secs = i64::try_from(now)
            .unwrap_or(0)
            .saturating_add(i64::from(self.seams.clock.utc_offset_secs(now)));
        chrono::DateTime::from_timestamp(secs, 0)
            .map(|t| t.format("%Y-%m-%d").to_string())
            .unwrap_or_default()
    }

    /// The record `m` would leave; nothing changes yet.
    pub fn propose(&self, m: &Move) -> Result<Pending, Refusal> {
        if self.read_only {
            return Err(Refusal::ReadOnly);
        }
        if self.several {
            return Err(Refusal::SeveralRefugia);
        }
        if *m == Move::NewList {
            if !self.other_card {
                return Err(Refusal::NoMove);
            }
            return Ok(Pending {
                record: self.record.clone(),
            });
        }
        if self.other_card {
            return Err(Refusal::NewListFirst);
        }
        let kits: Vec<PersonKit> = self.people.iter().map(|p| self.person_kit(p)).collect();
        let record = moves::apply(&self.record, &kits, m, &self.today())?;
        Ok(Pending {
            record: self.synced(&record),
        })
    }

    /// The save's answer. On `Err`, the record and the state stay as they were and the save's
    /// own text is returned.
    pub fn commit(&mut self, pending: Pending, saved: Result<(), String>) -> Result<(), String> {
        saved?;
        self.record = pending.record;
        self.other_card = false;
        Ok(())
    }

    /// KP-10: the first seed of the person without an answer, seats rising, and its question.
    pub fn next_question(&self, i: usize) -> Option<(u8, String)> {
        let person = self.people.get(i)?;
        let state = self.record.people.get(i)?;
        let seed = person
            .seeds
            .iter()
            .find(|s| !state.wheres.contains_key(&s.seat()))?;
        let text = words::KP_10
            .replace("<name>", &person.name)
            .replace("<L>", &seed.letter.to_string());
        Some((seed.seat(), text))
    }

    /// [<name> has it] for the seed at `seat`: KP-12 or KP-95. Nothing is stored.
    pub fn has_it(&self, i: usize, seat: u8) -> Option<HasIt> {
        let person = self.people.get(i)?;
        let state = self.record.people.get(i)?;
        let seed = person.seeds.iter().find(|s| s.seat() == seat)?;
        let stay: Vec<char> = person
            .seeds
            .iter()
            .filter(|s| s.seat() != seat && state.wheres.get(&s.seat()) != Some(&Where::Person))
            .map(|s| s.letter)
            .collect();
        if stay.is_empty() {
            let all: Vec<char> = person.seeds.iter().map(|s| s.letter).collect();
            let text = words::KP_12
                .replace("SEED <L>", &seed_names(&all))
                .replace("<name>", &person.name);
            return Some(HasIt::Kp12(text));
        }
        let t = if stay.len() == 1 {
            words::KP_95
        } else {
            words::KP_95_MANY
        };
        let text = t
            .replace("<SEED G>", &seed_names(&stay))
            .replace("<L>", &seed.letter.to_string())
            .replace("<name>", &person.name);
        Some(HasIt::Kp95(text))
    }

    /// Whether KP-11 shows: an heir, `oldbag` unanswered, every seed answered and not every
    /// seed brought.
    pub fn asks_oldbag(&self, i: usize) -> bool {
        let (Some(person), Some(state)) = (self.people.get(i), self.record.people.get(i)) else {
            return false;
        };
        person.role == Role::Heir
            && state.oldbag.is_none()
            && person
                .seeds
                .iter()
                .all(|s| state.wheres.contains_key(&s.seat()))
            && !self.kit_seeds(i).is_empty()
    }

    /// Look a typed ending up, from the person's page.
    pub fn ending(&self, i: usize, typed: &str) -> Ending {
        let kits: Vec<Vec<KitCard>> = self.people.iter().map(|p| self.cards_of(p)).collect();
        let ticks = self
            .record
            .people
            .get(i)
            .map(|p| p.ticks.clone())
            .unwrap_or_default();
        endings::find(&kits, i, &ticks, typed)
    }

    /// The kit request (spec 3.1) with a new number. `None` when it would list no seed, or
    /// its reader would refuse it.
    pub fn request(&self) -> Option<KitRequest> {
        let mut blocks: Vec<(u8, char, u8, KitSeed)> = Vec::new();
        for (i, person) in self.people.iter().enumerate() {
            if self.state(i) == Some(State::Gone) {
                continue;
            }
            let rank = match person.role {
                Role::Heir => 0,
                Role::CoSigner => 1,
                Role::Owner => 2,
            };
            for seed in self.kit_seeds(i) {
                let keys = seed
                    .seats
                    .iter()
                    .filter_map(|&seat| {
                        let k = self.read.keys.get(&seat)?;
                        Some(KitKey {
                            seat,
                            fingerprint: k.fingerprint.unwrap_or_default(),
                            path: k.path.clone(),
                            xpub: k.xpub,
                        })
                    })
                    .collect();
                blocks.push((
                    rank,
                    seed.letter,
                    seed.seat(),
                    KitSeed {
                        letter: seed.letter,
                        name: people::request_name(&person.name),
                        keys,
                    },
                ));
            }
        }
        blocks.sort_by_key(|b| (b.0, b.1, b.2));
        if blocks.is_empty() {
            return None;
        }
        let mut id = [0u8; 16];
        self.seams.random.fill(&mut id);
        let request = KitRequest {
            request: id.iter().map(|b| format!("{b:02x}")).collect(),
            network: self.read.network,
            set: self.read.set.clone(),
            card: self.read.digest.clone(),
            seeds: blocks.into_iter().map(|b| b.3).collect(),
        };
        kit_files::read_request(request.to_text().as_bytes()).ok()?;
        Some(request)
    }

    /// Write the request file into `dir`, then the move that records its number: it counts
    /// once saved.
    pub fn save_request(&self, dir: &Path) -> Result<(PathBuf, Move), Option<WriteError>> {
        let request = self.request().ok_or(None)?;
        let text = request.to_text();
        let path = request::write(dir, &self.read.set, &text).map_err(Some)?;
        let m = Move::RequestSaved {
            id: request.request,
            sha256: kit_files::request_sha256(text.as_bytes()),
        };
        Ok((path, m))
    }

    /// Read a check file (spec 6.4).
    pub fn read_check(&self, bytes: &[u8]) -> Result<CheckFound, CheckRefusal> {
        let states: Vec<State> = (0..self.people.len())
            .filter_map(|i| self.state(i))
            .collect();
        check::read(
            bytes,
            &self.read.set,
            &self.read.digest,
            &self.record,
            &self.people,
            &states,
        )
    }

    /// The move of a typed check code; `None` is KP-31.
    pub fn code_typed(&self, found: &CheckFound, typed: &str) -> Option<Move> {
        let code = found.agrees(typed)?;
        let f = &found.file;
        Some(Move::CheckRead {
            person: found.person,
            entry: SeedEntry {
                letter: f.letter.to_string(),
                seat: f.seat,
                copy: match f.copy {
                    CopyKind::Steel => "steel",
                    CopyKind::Paper => "paper",
                    CopyKind::Have => "have",
                }
                .to_owned(),
                from: match f.from {
                    From::Plate => "plate",
                    From::Root => "root",
                }
                .to_owned(),
                passphrase: f.passphrase == kit_files::Passphrase::Typed,
                seedhammer: match f.seedhammer {
                    SeedHammer::Erased => "erased",
                    SeedHammer::Left => "left",
                    SeedHammer::Unused => "unused",
                }
                .to_owned(),
                code,
                read: self.today(),
                request: f.request.clone(),
            },
        })
    }

    /// The person's plan files, cut at cards under the two limits.
    pub fn plans(
        &self,
        i: usize,
        max_codes: usize,
        max_bytes: usize,
    ) -> Result<Vec<PlanFile>, String> {
        let Some(person) = self.people.get(i) else {
            return Ok(Vec::new());
        };
        files::plans(
            &self.read.set,
            &person.file_name(),
            &self.cards_of(person),
            max_codes,
            max_bytes,
        )
        .map_err(|e| e.replace("<name>", &person.name))
    }

    /// The printed list of the person's cards and keys: the file's name and text.
    pub fn print_list(&self, i: usize) -> Option<(String, String)> {
        let person = self.people.get(i)?;
        let cards = self.cards_of(person);
        let titles: Vec<String> = cards.iter().map(|c| self.what_it_is(c)).collect();
        Some((
            files::print_file_name(&self.read.set, &person.file_name()),
            files::print_text(&self.read.set, &person.name, &cards, &titles),
        ))
    }

    /// What a card is: `the wallet card`, `alice's key`.
    fn what_it_is(&self, card: &KitCard) -> String {
        match card.seat {
            None => WALLET_CARD.to_owned(),
            Some(seat) => {
                let who = self.people.iter().find(|p| p.seats().contains(&seat));
                words::s_key(who.map_or("", |p| p.name.as_str()))
            }
        }
    }

    /// The people [Save the kit files] writes plans for.
    pub fn plan_people(&self) -> Vec<usize> {
        (0..self.people.len())
            .filter(|&i| {
                self.state(i).is_some_and(|s| !s.closed())
                    && self
                        .person_state(i)
                        .is_some_and(|p| p.form == Form::Steel && p.oldbag != Some(true))
            })
            .collect()
    }
}

const WALLET_CARD: &str = words::THE_WALLET_CARD;

/// The people a record of this card holds, when its seats give each seed one of them.
fn people_of(r: &KitsRecord, seeds: &[Seed]) -> Option<Vec<Person>> {
    let people: Vec<Person> = r
        .people
        .iter()
        .map(|p| Person {
            name: p.name.clone(),
            role: p.role,
            seeds: seeds
                .iter()
                .filter(|s| s.seats.iter().all(|x| p.seats.contains(x)))
                .cloned()
                .collect(),
        })
        .filter(|p| !p.seeds.is_empty())
        .collect();
    people::covers(&people, seeds).then_some(people)
}

/// The card, keys, check numbers and wallets of the item's records.
fn read_item(records: &[Record], node: &NodeView) -> Option<Read> {
    let network = crate::restore::session_network();
    // The entries as Restore reads them: its Check accepts forms the file keeps as typed.
    let mut entries = crate::restore::RestoreModel::new();
    if !entries.from_setup(records) {
        return None;
    }
    let card: Vec<String> = entries.card_values().iter().map(|v| code_form(v)).collect();
    let decoded = mr_codec::app::common::read_card(&card, network).ok()?;
    let set = decoded.set_id().to_hex();
    let digest = decoded.digest().to_hex();
    let letters: Vec<char> = decoded
        .seat_letters
        .iter()
        .map(|&l| mr_codec::header::letter_char(l))
        .collect();

    let held = crate::restore::HeldInputs {
        card: card.clone(),
        digest: entries.digest_value().unwrap_or_else(|| digest.clone()),
        plates: Vec::new(),
        seat_checks: Vec::new(),
        born: None,
    };
    let notes: String = text_of(records, KIND_KIT_NOTES)
        .collect::<Vec<_>>()
        .join("\n");
    // Plates: the item's own, then the kit notes' recipes for the seats still without one.
    let slots =
        mr_codec::app::seat::slots(&mr_codec::app::common::seating_card(&decoded, network)).ok()?;
    let lines: Vec<String> = notes.lines().map(str::to_owned).collect();
    let mut values = entries.seat_check_values();
    values.extend(
        crate::create::finish::seat_checks(&lines, &set)
            .iter()
            .filter_map(|v| seatcheck::parse(v).ok()),
    );
    let halves = key_halves(&values, &set);
    let mut found: BTreeMap<u8, Vec<Key>> = BTreeMap::new();
    // The plates as they were read: a key record is none.
    let mut read = Vec::new();
    for (value, plate) in key_entries(&entries.plate_values(), &card, network) {
        if let Some((seat, key)) = key_of(&value, &card, &decoded, &slots, &halves, network) {
            if plate {
                read.push(key.strings.join(" "));
            }
            found.entry(seat).or_default().push(key);
        }
    }
    for kit in crate::create::public_kit::PublicKit::from_saved(&notes, &held) {
        let mut by_seat: BTreeMap<u8, Vec<String>> = BTreeMap::new();
        for r in &kit.records {
            if let Some(seat) = r.seat.filter(|_| r.value.starts_with("mk1")) {
                by_seat.entry(seat).or_default().push(r.value.clone());
            }
        }
        for (seat, strings) in by_seat {
            if let Some((_, key)) = key_of(
                &format!("@{seat}={}", strings.join(" ")),
                &card,
                &decoded,
                &slots,
                &halves,
                network,
            ) {
                read.push(key.strings.join(" "));
                found.entry(seat).or_default().push(key);
            }
        }
    }
    let keys = of_one_form(one_key_each(found), &card, network, &read);
    let checks = checked_seats(
        &values,
        decoded.set_id().as_bytes(),
        &set,
        letters.len(),
        &keys,
    );

    let mut wallets = Vec::new();
    let mut shape_words = Vec::new();
    for k in 0..decoded.shape_count() {
        let shape = decoded.shape(k).ok()?;
        shape_words.push(crate::balance::title::shape_words(shape.evaluator(), false));
        let coins = match &node.coins {
            Some(c) => c.get(k).cloned().unwrap_or_default(),
            // Not known: with no epoch that takes deposits any more, a coin can be in any of them.
            None => shape
                .evaluator()
                .last_existing_epoch()
                .into_iter()
                .collect(),
        };
        let first = node.tip.map(|tip| {
            crate::balance::first_epoch(
                &card,
                k,
                crate::epoch::LEAD_DAYS,
                network,
                tip,
                &RealAddressApi,
            )
        });
        let epoch = paths::epoch_in_use(first, &coins);
        let seats = shape.seats();
        let paths = shape
            .evaluator()
            .member_key_sets(*epoch.as_ref().unwrap_or(&0), 0)
            .ok()?
            .iter()
            .map(|(p, q)| Spend::new(p, q, &seats))
            .collect();
        let template = mr_codec::describe::template_text(shape.evaluator().walk());
        wallets.push(Wallet {
            paths,
            epoch,
            taproot: template.starts_with("tr("),
        });
    }

    Some(Read {
        set,
        digest,
        network,
        letters,
        keys,
        checks,
        wallets,
        names: crate::balance::title::refuge_titles(
            &crate::balance::title::kit_note_names(&notes, decoded.shape_count()),
            &shape_words,
        ),
        card,
    })
}

/// A path past `mr`'s cap with no k-of form is read from the tree for the seat sets of `asked`.
/// Such a card is decoded a second time; every other card is left as read.
fn ask_over(read: &mut Read, asked: &[BTreeSet<u8>]) {
    let over = |p: &Spend| p.sets.is_empty() && p.groups.is_none();
    if !read.wallets.iter().flat_map(|w| &w.paths).any(over) {
        return;
    }
    std::thread::scope(|scope| {
        let spawned = std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(scope, || {
                let decoded = mr_codec::app::common::read_card(&read.card, read.network).ok()?;
                for (k, wallet) in read.wallets.iter_mut().enumerate() {
                    let shape = decoded.shape(k).ok()?;
                    let epoch = *wallet.epoch.as_ref().unwrap_or(&0);
                    let seats = shape.seats();
                    let found = shape.evaluator().member_key_sets(epoch, 0).ok()?;
                    for (spend, (path, _)) in wallet.paths.iter_mut().zip(&found) {
                        spend.ask(shape.evaluator(), path, &seats, asked);
                    }
                }
                Some(())
            });
        if let Ok(handle) = spawned {
            let _ = handle.join();
        }
    });
}

/// Whether a check number can be of this card's set. One typed without the set id can: the
/// value's hash covers the set id, so a value of another set matches nothing.
fn of_set(v: &seatcheck::SeatCheckArg, set: &str) -> bool {
    v.set_id
        .as_deref()
        .is_none_or(|id| !id.is_empty() && set.starts_with(id))
}

/// The key half of each check number of this card's set, with its seat. A value under an old
/// tag (`former`) seats nothing.
fn key_halves(values: &[seatcheck::SeatCheckArg], set: &str) -> Vec<(u8, String)> {
    values
        .iter()
        .filter(|v| !v.former)
        .filter(|v| of_set(v, set))
        .filter_map(|v| {
            Some((
                u8::try_from(v.seat).ok()?,
                seatcheck::key_half(&v.check).to_owned(),
            ))
        })
        .collect()
}

/// The seats held one key: a seat given two different keys has none.
fn one_key_each(found: BTreeMap<u8, Vec<Key>>) -> BTreeMap<u8, Key> {
    found
        .into_iter()
        .filter_map(|(seat, held)| {
            let mut held = held.into_iter();
            let first = held.next()?;
            let one = seat_key(&first.xpub);
            held.all(|k| seat_key(&k.xpub) == one)
                .then_some((seat, first))
        })
        .collect()
}

/// The seats a check number of this card's set answers for: the value is the check of the seat
/// from the keys taken. While another seat has no key, only the value's key half can be worked
/// out; a seat with no key has any value of this set.
fn checked_seats(
    values: &[seatcheck::SeatCheckArg],
    set_id: &[u8; 8],
    set: &str,
    seats: usize,
    keys: &BTreeMap<u8, Key>,
) -> BTreeSet<u8> {
    let taken: Vec<Option<SeatKey>> = (0..seats)
        .map(|i| {
            let key = u8::try_from(i).ok().and_then(|i| keys.get(&i))?;
            Some(seat_key(&key.xpub))
        })
        .collect();
    let all = taken.iter().all(Option::is_some);
    let filled: Vec<SeatKey> = taken
        .iter()
        .map(|k| k.unwrap_or(([0; 32], [0; 33])))
        .collect();
    values
        .iter()
        .filter(|v| of_set(v, set))
        .filter_map(|v| {
            let seat = u8::try_from(v.seat).ok()?;
            let at = usize::from(seat);
            let holds = match taken.get(at)? {
                None => true,
                Some(_) => {
                    let want = seat_check_over(set_id, seat, &filled);
                    !v.former
                        && if all {
                            v.check == want
                        } else {
                            seatcheck::key_half(&v.check) == seatcheck::key_half(&want)
                        }
                }
            };
            holds.then_some(seat)
        })
        .collect()
}

/// A code as the plans, the pages and the endings hold it: small letters, no space or hyphen.
fn code_form(s: &str) -> String {
    mr_codec::codex32::strip_separators(s).to_ascii_lowercase()
}

/// The keys with every kit's plates made again in one call, so that each names the wallets
/// that the keys make, or none does: no kit gets a plate of one form and another kit one of
/// the other. A plate that names other wallets, where none names these, is not taken for this
/// Refugium's key.
fn of_one_form(
    mut keys: BTreeMap<u8, Key>,
    card: &[String],
    network: mr_codec::Network,
    read: &[String],
) -> BTreeMap<u8, Key> {
    use crate::restore::ties::{NotMade, made_again};
    let records = keys
        .iter()
        .map(|(seat, k)| {
            let fp = k.fingerprint.unwrap_or_default();
            (*seat, format!("[{fp}/{}]{}", k.path, k.xpub))
        })
        .collect();
    match made_again(card, network, &records, read) {
        Ok(made) => {
            for (seat, strings) in made {
                if let Some(k) = keys.get_mut(&seat) {
                    k.strings = strings;
                }
            }
        }
        Err(NotMade::NotOfOne(own)) => {
            keys.retain(|_, k| k.names.is_empty() || k.names.iter().any(|t| own.contains(t)));
        }
        Err(NotMade::Refused) => keys.clear(),
    }
    keys
}

/// Restore's key entries, each key one value with its label kept, and whether it is a plate:
/// mr joins a plate typed in groups or string by string, as Restore's Check does. A value mr
/// refuses stays as it is.
fn key_entries(
    values: &[String],
    card: &[String],
    network: mr_codec::Network,
) -> Vec<(String, bool)> {
    let one_each = |keys: &[String]| {
        let made = mr_codec::api::record_plates(
            card.to_vec(),
            keys.to_vec(),
            network,
            mr_codec::api::PlateUse::Read,
        )
        .ok()?;
        let read = mr_codec::app::keys::read("--keys", keys, None, &mut Default::default()).ok()?;
        let plates = read.inputs.iter().map(|k| k.is_plate());
        Some(made.into_iter().zip(plates).collect::<Vec<_>>())
    };
    let (lines, keys): (Vec<String>, Vec<String>) = values
        .iter()
        .cloned()
        .partition(|v| v.starts_with(mr_codec::seatkey::PREFIX));
    let mut out = one_each(&keys).unwrap_or_else(|| {
        keys.into_iter()
            .flat_map(|v| one_each(std::slice::from_ref(&v)).unwrap_or_else(|| vec![(v, true)]))
            .collect()
    });
    out.extend(lines.into_iter().map(|l| (l, false)));
    out
}

/// One held plate, record or `seat key:` line as its seat and key; `None` when it is not a key
/// of this card: the seat is the card's, at the key's path, and no fingerprint the two give
/// differs. Without a label the seat must be the only one the key can be, or the only one whose
/// check number is made from this key.
fn key_of(
    held: &str,
    card: &[String],
    decoded: &mr_codec::card::Card,
    slots: &[Slot],
    halves: &[(u8, String)],
    network: mr_codec::Network,
) -> Option<(u8, Key)> {
    let held = held.trim();
    let labelled = held
        .strip_prefix('@')
        .and_then(|r| r.split_once('='))
        .and_then(|(i, v)| Some((i.parse::<u8>().ok()?, v)));
    let (label, value) = match labelled {
        Some((i, v)) => (Some(i), v),
        None => (None, held),
    };
    let strings: Vec<String> = if value.starts_with("mk1") {
        value.split_whitespace().map(str::to_owned).collect()
    } else {
        let line = if held.starts_with(mr_codec::seatkey::PREFIX) {
            let fps = mr_codec::app::seat::card_fingerprints(decoded);
            mr_codec::seatkey::as_record(held, None, false, Some(&fps)).ok()?
        } else {
            held.to_owned()
        };
        mr_codec::api::record_plates(
            card.to_vec(),
            vec![line],
            network,
            mr_codec::api::PlateUse::Read,
        )
        .ok()?
        .pop()?
        .split_whitespace()
        .map(str::to_owned)
        .collect()
    };
    let strings: Vec<String> = strings
        .into_iter()
        .map(|s| code_form(s.rsplit('=').next().unwrap_or_default()))
        .collect();
    let parts: Vec<&str> = strings.iter().map(String::as_str).collect();
    let key = mk_codec::decode(&parts).ok()?;
    let fingerprint = key.origin_fingerprint;
    let fits: Vec<&Slot> = slots
        .iter()
        .filter(|s| label.is_none_or(|l| l == s.seat))
        .filter(|s| s.path == key.origin_path)
        .filter(|s| s.fingerprint.zip(fingerprint).is_none_or(|(a, b)| a == b))
        .collect();
    // A slot declaring the key's own fingerprint is taken before one declaring none.
    let exact: Vec<&Slot> = fits
        .iter()
        .copied()
        .filter(|s| s.fingerprint.is_some() && s.fingerprint == fingerprint)
        .collect();
    let seat = match (exact.as_slice(), fits.as_slice()) {
        ([s], _) | ([], [s]) => s.seat,
        // Never by what is left over: only a check number says whose key this is.
        _ => {
            let (code, point) = seat_key(&key.xpub);
            let set = decoded.set_id();
            let mut tied = fits.iter().filter(|s| {
                let mut all: Vec<SeatKey> = vec![([0; 32], [0; 33]); decoded.seat_letters.len()];
                if let Some(at) = all.get_mut(usize::from(s.seat)) {
                    *at = (code, point);
                }
                let want = seat_check_over(set.as_bytes(), s.seat, &all);
                halves
                    .iter()
                    .any(|(seat, half)| *seat == s.seat && half == seatcheck::key_half(&want))
            });
            match (tied.next(), tied.next()) {
                (Some(s), None) => s.seat,
                _ => return None,
            }
        }
    };
    let slot = slots.iter().find(|s| s.seat == seat);
    let known = |f: &Fingerprint| *f != Fingerprint::default();
    Some((
        seat,
        Key {
            strings,
            fingerprint: fingerprint
                .filter(known)
                .or(slot.and_then(|s| s.fingerprint).filter(known)),
            path: key.origin_path,
            xpub: key.xpub,
            names: key.wallet_ties,
        },
    ))
}
