//! The words of a kit's cover (spec 8.2 to 8.4) and of the box's page (8.6): from what each path
//! asks and who holds each seat, never from the word heir. Nothing here reads the node or a key.

use std::collections::{BTreeMap, BTreeSet};

use mr_codec::paths::LockKind;
use refugium_words::kits_page as words;

use super::paths::{self, Kind, Spend};
use super::people::Person;
use super::record::Role;

// Pieces put into the sentences of `refugium_words::kits_page`, or looked for in them.
const OR_WITH: &str = ", or with ";
const ALONE: &str = "alone";
const PLATE_ONE: &str = "plate 1";
const BAG: &str = "bag";
const KIT: &str = "kit";

/// One path as a line says it: the path of the epoch in use, its lock, and the months.
#[derive(Clone, Debug)]
pub(super) struct Way {
    pub(super) spend: Spend,
    /// A waiting time: blocks, or units of 512 seconds.
    pub(super) wait: Option<(LockKind, i64)>,
    /// A block height or a calendar date (Unix time): the lowest over the epochs that count.
    pub(super) until: Option<(LockKind, i64)>,
    /// The months of a block height, at the tip; `None` with no synced node.
    pub(super) months: Option<(String, String)>,
    /// The tip has reached [`Way::until`].
    pub(super) reached: bool,
    /// CV-08 uses the raw lock, even when Send waits for midnight.
    pub(super) raw_reached: bool,
    /// The highest block or date over the epochs that count, with its months, when it is not
    /// [`Way::until`] and the tip has not reached it.
    pub(super) newer: Option<Newer>,
}

/// A lock and its months.
pub(super) type Newer = ((LockKind, i64), Option<(String, String)>);

impl Way {
    /// This path for the newest money that counts, when that waits longer.
    fn for_newer(&self) -> Option<Self> {
        let (until, months) = self.newer.clone()?;
        Some(Self {
            until: Some(until),
            months,
            reached: false,
            raw_reached: false,
            newer: None,
            ..self.clone()
        })
    }

    fn unlocked(&self) -> bool {
        self.wait.is_none() && (self.until.is_none() || self.reached)
    }

    fn locked(&self) -> bool {
        self.wait.is_some() || self.until.is_some()
    }
}

/// One wallet of the card.
#[derive(Clone, Debug)]
pub(super) struct WalletFacts {
    pub(super) tip: Option<refugium_node::node::Tip>,
    pub(super) name: String,
    pub(super) ways: Vec<Way>,
    /// [`super::Wallet`]'s `taproot`.
    pub(super) taproot: bool,
}

impl WalletFacts {
    pub(super) fn locked(&self) -> bool {
        !self.taproot
            && !self.ways.is_empty()
            && self.ways.iter().all(|w| !w.spend.locks.is_empty())
    }

    fn spends(&self) -> Vec<Spend> {
        self.ways.iter().map(|w| w.spend.clone()).collect()
    }

    fn seats(&self) -> BTreeSet<u8> {
        self.ways
            .iter()
            .flat_map(|w| w.spend.seats.clone())
            .collect()
    }

    fn holds(&self, own: &BTreeSet<u8>) -> bool {
        !self.seats().is_disjoint(own)
    }

    fn open_alone(&self, own: &BTreeSet<u8>) -> bool {
        self.ways
            .iter()
            .any(|w| w.spend.locks.is_empty() && w.spend.alone(own))
    }
}

/// The card's wallets and the people on them.
#[derive(Clone, Debug)]
pub(super) struct Facts<'a> {
    pub(super) wallets: Vec<WalletFacts>,
    pub(super) people: &'a [Person],
    /// The creator as `mr`'s notes name them.
    pub(super) creator: String,
}

impl Facts<'_> {
    pub(super) fn name_of(&self, seat: u8) -> Option<&str> {
        self.people
            .iter()
            .find(|p| p.seats().contains(&seat))
            .map(|p| p.name.as_str())
    }

    /// The names that hold `seats`, seats rising, each once.
    pub(super) fn names(&self, seats: &BTreeSet<u8>) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for seat in seats {
            if let Some(n) = self.name_of(*seat)
                && !out.iter().any(|o| o == n)
            {
                out.push(n.to_owned());
            }
        }
        out
    }

    /// The owner's name.
    pub(super) fn owner(&self) -> String {
        self.people
            .iter()
            .find(|p| p.role == Role::Owner)
            .map_or_else(|| self.creator.clone(), |p| p.name.clone())
    }

    /// Every co-signer but `me`, seats rising.
    pub(super) fn co_signers(&self, me: &str) -> Vec<String> {
        let seats: BTreeSet<u8> = self
            .people
            .iter()
            .filter(|p| p.role == Role::CoSigner && p.name != me)
            .map(Person::lowest_seat)
            .collect();
        self.names(&seats)
    }

    /// The kinds of the person's paths, wallet by wallet.
    pub(super) fn kinds(&self, own: &BTreeSet<u8>) -> Vec<Vec<(usize, Kind)>> {
        self.wallets
            .iter()
            .map(|w| paths::for_wallet(&w.spends(), own, w.taproot, w.tip))
            .collect()
    }

    /// The wallets, by place, in which the person has a path of `kind`.
    pub(super) fn with_kind(&self, own: &BTreeSet<u8>, kind: Kind) -> Vec<usize> {
        self.kinds(own)
            .iter()
            .enumerate()
            .filter(|(_, k)| k.iter().any(|(_, k)| k.base() == kind))
            .map(|(i, _)| i)
            .collect()
    }
}

/// `A`, `A and B`, `A, B and C`, with `last` for "and".
fn list(items: &[String], last: &str) -> String {
    match items.split_last() {
        None => String::new(),
        Some((l, [])) => l.clone(),
        Some((l, rest)) => format!("{} {last} {l}", rest.join(", ")),
    }
}

pub(super) fn and_list(items: &[String]) -> String {
    list(items, "and")
}

pub(super) fn or_list(items: &[String]) -> String {
    list(items, "or")
}

pub(super) fn count_word(n: usize) -> String {
    match crate::balance::title::COUNT_WORDS.get(n) {
        Some(w) if !w.is_empty() => (*w).to_owned(),
        _ => n.to_string(),
    }
}

pub(super) fn choose(n: usize, k: usize) -> usize {
    (0..k).fold(1, |acc, i| acc * (n - i) / (i + 1))
}

/// The plate numbers of a person's seeds, seats rising: 1, 1b, 1c.
pub(super) fn plate_number(i: usize) -> String {
    match i {
        0 => "1".to_owned(),
        _ => format!(
            "1{}",
            char::from(b'a' + u8::try_from(i).unwrap_or(25).min(25))
        ),
    }
}

/// The seeds of a person by first seat.
pub(super) fn seeds_by_seat(person: &Person) -> Vec<super::people::Seed> {
    let mut seeds = person.seeds.clone();
    seeds.sort_by_key(super::people::Seed::seat);
    seeds
}

/// One line of what a person can do, without its plates.
#[derive(Clone, Debug)]
pub(super) struct Line {
    wallet: usize,
    pub(super) text: String,
    /// The plates that sign it: the alternatives.
    plates: Vec<BTreeSet<usize>>,
    /// Unlocked and this person's alone (CV-01).
    pub(super) today: bool,
}

/// The lock of a path as CV-04 to CV-08 say it; `there` is CV-05's "rested there".
fn lock_text(way: &Way, there: bool) -> String {
    let day = |v| {
        if there {
            crate::send::timing::calendar(u64::try_from(v).unwrap_or_default())
        } else {
            date_of(v)
        }
    };
    let until = way.until.map(|(kind, value)| {
        if kind == LockKind::Time {
            words::FROM_DATE.replace("<date>", &day(value))
        } else {
            let block = mr_codec::tip::fmt_int(i128::from(value));
            match &way.months {
                Some((a, b)) => words::FROM_BLOCK
                    .replace("<from>", a)
                    .replace("<to>", b)
                    .replace("<H>", &block),
                None => words::FROM_BLOCK_BARE.replace("<H>", &block),
            }
        }
    });
    let Some((kind, value)) = way.wait else {
        return until.unwrap_or_default();
    };
    let wait = match kind {
        LockKind::Blocks => mr_codec::hot::blocks_wait_text(i128::from(value)),
        _ if there => refugium_words::send::about_days(crate::send::timing::days(
            u32::try_from(value).unwrap_or_default(),
        )),
        _ => words::ABOUT_DAYS.replace("<D>", &(i128::from(value) * 512 / 86_400).to_string()),
    };
    let mut text = if there {
        words::RESTED_THERE
    } else {
        words::RESTED
    }
    .replace("<wait>", &wait);
    if !(if there { way.reached } else { way.raw_reached })
        && let Some((kind, value)) = way.until
    {
        if kind == LockKind::Time {
            text.push_str(&words::NOT_BEFORE_DATE.replace("<date>", &day(value)));
        } else {
            let block = mr_codec::tip::fmt_int(i128::from(value));
            text.push_str(&match &way.months {
                Some((a, b)) => words::NOT_BEFORE_BLOCK
                    .replace("<from>", a)
                    .replace("<to>", b)
                    .replace("<H>", &block),
                None => words::NOT_BEFORE_BLOCK_BARE.replace("<H>", &block),
            });
        }
    }
    text
}

/// `<day month year>` of a Unix time.
fn date_of(secs: i64) -> String {
    chrono::DateTime::from_timestamp(secs, 0)
        // not words: a chrono format.
        .map(|t| t.format("%-d %B %Y").to_string())
        .unwrap_or_default()
}

/// CV-03 past mr's cap when nothing can be counted: everybody else on the path.
fn enough_of(facts: &Facts<'_>, way: &Way, own: &BTreeSet<u8>) -> String {
    format!(
        "{} {}",
        words::ENOUGH_OF,
        and_list(&facts.names(&way.spend.seats.difference(own).copied().collect()))
    )
}

/// The person's line for one path, `None` when no set of it holds a seat of `own`.
fn own_line(
    facts: &Facts<'_>,
    wallet: usize,
    way: &Way,
    own: &BTreeSet<u8>,
    plate_of: &BTreeMap<u8, usize>,
) -> Option<Line> {
    if way.spend.seats.is_disjoint(own) {
        return None;
    }
    let name = &facts.wallets.get(wallet)?.name;
    let mut rests: Vec<BTreeSet<u8>> = Vec::new();
    // Past mr's cap: who else must sign, and how many more of each group.
    let mut many: Option<String> = None;
    if way.spend.sets.is_empty() {
        if way.spend.alone(own) {
            rests.push(BTreeSet::new());
        } else if let Some((mand, groups)) = &way.spend.groups {
            let every = facts.names(&mand.difference(own).copied().collect());
            let mut of_groups = Vec::new();
            // "<k> of <names>" counts people: false when one name holds several of the seats.
            let mut twice = false;
            for (k, s) in groups {
                let more = k.saturating_sub(s.intersection(own).count());
                if more > 0 {
                    let seats: BTreeSet<u8> = s.difference(own).copied().collect();
                    let left = facts.names(&seats);
                    twice |= left.len() < seats.len();
                    of_groups.push(format!("{} of {}", count_word(more), and_list(&left)));
                }
            }
            many = Some(if twice {
                enough_of(facts, way, own)
            } else if of_groups.is_empty() {
                and_list(&every)
            } else {
                // `join(", and ")` would read to the words check as a compared text (create.rs
                // has it too).
                (!every.is_empty())
                    .then(|| every.join(", "))
                    .into_iter()
                    .chain(of_groups)
                    .reduce(words::and)
                    .unwrap_or_default()
            });
        } else {
            many = Some(enough_of(facts, way, own));
        }
    } else {
        for set in way.spend.sets.iter().filter(|s| !s.is_disjoint(own)) {
            rests.push(set.difference(own).copied().collect());
        }
    }
    let all = rests.clone();
    rests.retain(|r| !all.iter().any(|o| o != r && o.is_subset(r)));
    rests.sort();
    rests.dedup();
    let alone = rests.iter().any(BTreeSet::is_empty);

    // The plates of each set that leaves one of these rests.
    let mut plates: Vec<BTreeSet<usize>> = way
        .spend
        .sets
        .iter()
        .filter(|s| !s.is_disjoint(own))
        .filter(|s| rests.contains(&s.difference(own).copied().collect()))
        .map(|s| {
            s.intersection(own)
                .filter_map(|seat| plate_of.get(seat).copied())
                .collect()
        })
        .collect();
    if plates.is_empty() {
        plates.push(
            way.spend
                .seats
                .intersection(own)
                .filter_map(|seat| plate_of.get(seat).copied())
                .collect(),
        );
    }
    let every = plates.clone();
    plates.retain(|p| !every.iter().any(|o| o != p && o.is_subset(p)));
    plates.sort();
    plates.dedup();

    // By name: one person can hold several of the other seats.
    let mut others: Vec<Vec<String>> = Vec::new();
    for names in rests.iter().map(|r| facts.names(r)) {
        if !others.iter().any(|o| o.iter().all(|n| names.contains(n))) {
            others.retain(|o| !names.iter().all(|n| o.contains(n)));
            others.push(names);
        }
    }
    // Sets that are no "k of these": CV-03 lists them.
    let mut listed = false;
    let together = if alone {
        None
    } else if let Some(names) = many {
        Some((None, names))
    } else {
        let mut union: BTreeSet<u8> = BTreeSet::new();
        union.extend(rests.iter().flatten().copied());
        let union = facts.names(&union);
        let k = others.first().map_or(0, Vec::len);
        let uniform = others.iter().all(|o| o.len() == k) && others.len() == choose(union.len(), k);
        Some(if uniform && k == union.len() {
            (None, and_list(&union))
        } else if uniform {
            (Some(count_word(k)), and_list(&union))
        } else {
            let sets: Vec<String> = others.iter().map(|o| and_list(o)).collect();
            listed = true;
            (None, sets.join(OR_WITH))
        })
    };

    let text = if way.unlocked() {
        match together {
            None => words::CV_01.replace("<w>", name),
            Some((Some(k), names)) => words::CV_02
                .replace("<k>", &k)
                .replace("<names>", &names)
                .replace("<w>", name),
            Some((None, sets)) if listed => {
                words::CV_03.replace("<sets>", &sets).replace("<w>", name)
            }
            Some((None, names)) => words::CV_02_ALL
                .replace("<names>", &names)
                .replace("<w>", name),
        }
    } else {
        let template = if way.wait.is_some() {
            words::CV_05
        } else {
            words::CV_04
        };
        let who = match together {
            None => ALONE.to_owned(),
            Some((k, names)) => {
                let names = match k {
                    Some(k) => format!("{k} of {names}"),
                    None => names,
                };
                words::TOGETHER.replace("<names>", &names)
            }
        };
        template
            .replace(ALONE, &who)
            .replace("<lock>", &lock_text(way, true))
            .replace("<w>", name)
    };
    Some(Line {
        wallet,
        text,
        plates,
        today: alone && way.unlocked(),
    })
}

/// The line of one path without its plates (KP-54).
pub(super) fn bare_line(
    facts: &Facts<'_>,
    wallet: usize,
    way: &Way,
    own: &BTreeSet<u8>,
) -> Option<String> {
    own_line(facts, wallet, way, own, &BTreeMap::new()).map(|l| l.text)
}

/// What the person's paths say, in the order Now, Later, Others.
pub(super) struct Said {
    pub(super) now: Vec<Line>,
    pub(super) later: Vec<Line>,
    /// CV-08.
    pub(super) others: Vec<String>,
    /// One of them says "now".
    pub(super) now_others: bool,
    /// CV-07 or CV-07a.
    pub(super) cannot: Option<&'static str>,
}

/// The lines of the person who holds `own`; `plate_of` gives each seat's plate.
pub(super) fn said(facts: &Facts<'_>, own: &BTreeSet<u8>, plate_of: &BTreeMap<u8, usize>) -> Said {
    let mut now: Vec<Line> = Vec::new();
    let mut later: Vec<Line> = Vec::new();
    let mut others: Vec<String> = Vec::new();
    let mut now_others = false;
    let mut alone = false;
    let mut alone_later = false;
    for (k, wallet) in facts.wallets.iter().enumerate() {
        if !wallet.holds(own) {
            continue;
        }
        let open_alone = wallet.open_alone(own);
        for way in &wallet.ways {
            if way.spend.seats.is_disjoint(own) {
                if way.locked() {
                    let names = facts.names(&way.spend.seats);
                    let line = if way.wait.is_none() && way.raw_reached {
                        now_others = true;
                        words::CV_08_NOW
                    } else {
                        words::CV_08
                    }
                    .replace("<name>", &and_list(&names))
                    .replace("<w>", &wallet.name)
                    .replace("<lock>", &lock_text(way, false));
                    if !names.is_empty() && !others.contains(&line) {
                        others.push(line);
                    }
                }
                continue;
            }
            if open_alone && !way.spend.locks.is_empty() {
                continue;
            }
            let Some(line) = own_line(facts, k, way, own, plate_of) else {
                continue;
            };
            alone |= way.spend.alone(own);
            alone_later |= way.spend.alone(own) && !way.unlocked();
            // The person's own date: the lowest block alone would promise newer money too early.
            let newer = way
                .for_newer()
                .and_then(|w| own_line(facts, k, &w, own, plate_of))
                .map(|l| Line {
                    text: words::NEWER_MONEY.replace("<line>", &l.text),
                    ..l
                });
            let add = |line: Line, into: &mut Vec<Line>| {
                if !into
                    .iter()
                    .any(|l| l.text == line.text && l.plates == line.plates)
                {
                    into.push(line);
                }
            };
            add(line, if way.unlocked() { &mut now } else { &mut later });
            if let Some(line) = newer {
                add(line, &mut later);
            }
        }
    }
    let today = now.iter().any(|l| l.today);
    let cannot = if !alone {
        Some(words::CV_07)
    } else if !today && alone_later {
        Some(words::CV_07A)
    } else {
        None
    };
    Said {
        now,
        later,
        others,
        now_others,
        cannot,
    }
}

/// The plate numbers of one alternative: `1`, `1 and 1b`.
fn numbers(plates: &BTreeSet<usize>) -> String {
    and_list(&plates.iter().map(|i| plate_number(*i)).collect::<Vec<_>>())
}

/// `plate 1b`, `plates 1 and 1b`, `plate 1 or 1b`: whether the plural, and the numbers.
fn alternatives(plates: &[BTreeSet<usize>]) -> (bool, String) {
    match plates {
        [one] => (one.len() > 1, numbers(one)),
        many => (
            many.iter().all(|p| p.len() > 1),
            or_list(&many.iter().map(numbers).collect::<Vec<_>>()),
        ),
    }
}

/// The line as the cover prints it: with its plates for a person with several seeds.
fn printed(line: &Line, several: bool) -> String {
    if !several {
        return line.text.clone();
    }
    let (plural, n) = alternatives(&line.plates);
    let end = if plural {
        words::PLATES_OF_LINE
    } else {
        words::PLATE_OF_LINE
    }
    .replace("<n>", &n);
    let body = line.text.strip_suffix('.').unwrap_or(&line.text);
    format!("{body}{end}.")
}

/// TO SPEND's first sentence for a person with several seeds.
fn needs(facts: &Facts<'_>, lines: &[&Line]) -> String {
    let mut out: Vec<String> = Vec::new();
    for (k, wallet) in facts.wallets.iter().enumerate() {
        let mine: Vec<&&Line> = lines.iter().filter(|l| l.wallet == k).collect();
        let Some(first) = mine.first() else {
            continue;
        };
        let differ = mine.iter().any(|l| l.plates != first.plates);
        let one = if differ {
            let all: BTreeSet<usize> = mine
                .iter()
                .flat_map(|l| l.plates.iter().flatten().copied())
                .collect();
            let n = or_list(&all.iter().map(|i| plate_number(*i)).collect::<Vec<_>>());
            format!(
                "{}{}",
                words::NEEDS.replace("<n>", &n),
                words::AS_ITS_LINES_SAY
            )
        } else {
            let (plural, n) = alternatives(&first.plates);
            if plural {
                words::NEEDS_BOTH
            } else {
                words::NEEDS
            }
            .replace("<n>", &n)
        };
        out.push(one.replace("<w>", &wallet.name));
    }
    words::PUT_SEEDS.replace("<needs>", &out.join("; "))
}

/// What the cover needs of one person besides the card.
#[derive(Clone, Debug)]
pub(super) struct Holder<'a> {
    pub(super) person: &'a Person,
    /// How many cards the kit holds.
    pub(super) cards: usize,
    /// The first seats of the seeds the person already has the plate of.
    pub(super) brought: BTreeSet<u8>,
    /// The first seats of the seeds that have a passphrase.
    pub(super) passphrase: BTreeSet<u8>,
    /// The owner typed "arranged" (KP-51).
    pub(super) arranged: bool,
    /// The day the page is made, `21 December 2026`.
    pub(super) day: String,
    /// The download address as the page prints it.
    pub(super) address: String,
    /// The original notes for this holder and set, if saved.
    pub(super) notes: Option<String>,
}

use crate::send::{schedule::Choice, timing::TIME_FLAG};

#[derive(Default)]
struct Instructions {
    together: BTreeSet<usize>,
    dated: BTreeSet<usize>,
    clock: bool,
}
impl Instructions {
    fn intro(
        &self,
        facts: &Facts<'_>,
        head: String,
        waits: &[Choice],
        joint: &mut Vec<String>,
    ) -> String {
        let mut intro = head.clone();
        if !waits.is_empty() {
            let days = waits.iter().any(|c| c.sequence & TIME_FLAG != 0);
            let blocks = waits.iter().any(|c| c.sequence & TIME_FLAG == 0);
            let units = match (days, blocks) {
                (true, true) => refugium_words::kits_page::BLOCKS_OR_DAYS,
                (true, false) => "days",
                _ => "blocks",
            };
            intro.push_str(&words::EACH_SUM.replace("<units>", units));
            if !self.dated.is_empty() {
                intro.push_str(&words::REST_DATE.replace(
                    "<w>",
                    &wallet_names(facts, &self.dated.iter().copied().collect::<Vec<_>>()),
                ));
            }
        }
        if self.clock {
            intro.push_str(words::DATE_CLOCK);
        }
        if !self.together.is_empty() {
            joint.push(head.trim_end_matches('.').to_owned());
            intro.push_str(&words::TOGETHER_HERE.replace(
                "<w>",
                &wallet_names(facts, &self.together.iter().copied().collect::<Vec<_>>()),
            ));
        }
        intro
    }
}
struct Blocks {
    date: Vec<usize>,
    rest: Vec<usize>,
    waits: Vec<Choice>,
    labels: Vec<(Choice, bool)>,
    absolute: [BTreeSet<usize>; 2],
    dates: Instructions,
    rests: Instructions,
    shared: Vec<usize>,
    uncovered: bool,
}
fn blocks(facts: &Facts<'_>, own: &BTreeSet<u8>) -> Blocks {
    let date = facts.with_kind(own, Kind::Date);
    let rest = facts.with_kind(own, Kind::Rest);
    let mut dates = Instructions::default();
    let mut rests = Instructions::default();
    let mut absolute = [BTreeSet::new(), BTreeSet::new()];
    let mut choices = BTreeSet::new();
    let mut shared = Vec::new();
    let mut uncovered = false;
    for (k, (wallet, kinds)) in facts.wallets.iter().zip(facts.kinds(own)).enumerate() {
        let mut joint = false;
        let open = wallet.ways.iter().any(|w| w.spend.locks.is_empty());
        for (i, way) in wallet.ways.iter().enumerate() {
            if way.spend.seats.is_disjoint(own) {
                continue;
            }
            let kind = kinds.iter().find(|(j, _)| *j == i).map(|(_, kind)| *kind);
            if !way.spend.alone(own) {
                if wallet.taproot || kind.is_none() || kind == Some(Kind::Unwritten) {
                    uncovered = true;
                } else {
                    joint = true;
                }
            }
            let Some(kind) = kind else { continue };
            let info = match kind.base() {
                Kind::Date => &mut dates,
                Kind::Rest => &mut rests,
                _ => continue,
            };
            if kind.together() {
                info.together.insert(k);
            }
            if let Some((l, _)) = way.until {
                if !open && kind.base() == Kind::Date {
                    absolute[usize::from(l == LockKind::Time)].insert(k);
                }
                info.dated.insert(k);
                info.clock |= l == LockKind::Time;
            }
            if let Some((unit, n)) = way.wait {
                let sequence = u32::try_from(n).unwrap_or_default()
                    | if unit == LockKind::Seconds {
                        TIME_FLAG
                    } else {
                        0
                    };
                choices.insert((
                    Choice {
                        sequence,
                        together: kind.together(),
                        dated: way.until.is_some(),
                    },
                    !open && !kind.together(),
                ));
            }
        }
        if joint {
            shared.push(k);
        }
    }
    let mut labels: Vec<_> = choices.into_iter().collect();
    labels.sort_by_key(|(c, locked)| {
        let (n, t, g, d) = c.order();
        (n, t, g, d, *locked)
    });
    let waits = labels.iter().map(|(c, _)| *c).collect();
    Blocks {
        date,
        rest,
        waits,
        labels,
        absolute,
        dates,
        rests,
        shared,
        uncovered,
    }
}

fn rest_choices(waits: &[(Choice, bool)]) -> String {
    let quoted: Vec<_> = waits
        .iter()
        .map(|(c, l)| {
            format!(
                "\"{}\"",
                if *l {
                    crate::send::locked::label(*c)
                } else {
                    c.label()
                }
            )
        })
        .collect();
    let mut out = quoted.join(" or ");
    if quoted.len() > 1 {
        out.push_str(words::AS_YOUR_LINE_SAYS);
    }
    out
}

fn steps(facts: &Facts<'_>, at: &[usize], text: &str) -> String {
    let scripted: Vec<_> = at
        .iter()
        .copied()
        .filter(|&i| facts.wallets[i].taproot)
        .collect();
    let note = if scripted.is_empty() {
        String::new()
    } else {
        words::TAPROOT_STEP.replace("<w>", &wallet_names(facts, &scripted))
    };
    text.replace("<device>", &note)
}

fn wallet_names(facts: &Facts<'_>, at: &[usize]) -> String {
    and_list(
        &at.iter()
            .filter_map(|i| facts.wallets.get(*i))
            .map(|w| w.name.clone())
            .collect::<Vec<_>>(),
    )
}

/// The cover, one paragraph per item.
pub(super) fn cover(
    facts: &Facts<'_>,
    holder: &Holder<'_>,
    release_key: Option<&str>,
) -> Vec<String> {
    let person = holder.person;
    let own = person.seats();
    let seeds = seeds_by_seat(person);
    let several = seeds.len() > 1;
    let plate_of: BTreeMap<u8, usize> = seeds
        .iter()
        .enumerate()
        .flat_map(|(i, s)| s.seats.iter().map(move |seat| (*seat, i)))
        .collect();
    let owner = facts.owner();
    // The owner's own page: no sentence tells her to ask, or to tell, herself.
    let owners_page = person.role == Role::Owner;
    let said = said(facts, &own, &plate_of);
    let in_open = facts.wallets.iter().any(|w| {
        w.ways
            .iter()
            .any(|w| w.spend.locks.is_empty() && !w.spend.seats.is_disjoint(&own))
    });
    let blocks = blocks(facts, &own);
    let locked = !blocks.date.is_empty() || !blocks.rest.is_empty();
    let line = |l: &Line| printed(l, several);
    let lines: Vec<&Line> = said.now.iter().chain(&said.later).collect();
    let any_today = said.now.iter().any(|l| l.today);

    let plate = if several { words::ANY_PLATE } else { PLATE_ONE };
    let held: Vec<String> = facts
        .wallets
        .iter()
        .filter(|w| w.holds(&own))
        .map(|w| w.name.clone())
        .collect();
    let first = words::FIRST_LINE
        .replace("<NAME>", &person.name.to_uppercase())
        .replace(
            "<plates>",
            &if several {
                words::SEED_PLATES.replace("<n>", &seeds.len().to_string())
            } else {
                words::ONE_PLATE.to_owned()
            },
        )
        .replace(
            "<cards>",
            &if holder.cards == 1 {
                words::ONE_CARD.to_owned()
            } else {
                words::CARDS.replace("<n>", &holder.cards.to_string())
            },
        )
        .replace(
            "<wallets>",
            &if held.len() == 1 {
                words::ONE_WALLET.replace("<w>", &and_list(&held))
            } else {
                words::WALLETS.replace("<list>", &and_list(&held))
            },
        )
        .replace("<owner>", &owner)
        .replace("<day>", &holder.day);

    let mut secret: Vec<String> = vec![if several {
        let list: Vec<String> = seeds
            .iter()
            .enumerate()
            .map(|(i, s)| {
                words::PLATE_AND_SEED
                    .replace("<n>", &plate_number(i))
                    .replace("<L>", &s.letter.to_string())
            })
            .collect();
        words::PLATES_SECRET.replace("<list>", &list_caps(&list))
    } else {
        words::PLATE_SECRET.replace(
            "<L>",
            &seeds
                .first()
                .map(|s| s.letter.to_string())
                .unwrap_or_default(),
        )
    }];
    for (i, seed) in seeds.iter().enumerate() {
        if holder.passphrase.contains(&seed.seat()) {
            let mut text = words::CV_10.replace("<n>", &plate_number(i));
            if holder.arranged && locked && !owners_page {
                text.push(' ');
                text.push_str(&words::CV_11.replace("<owner>", &owner));
            }
            secret.push(text);
        }
    }

    let cards = words::THE_CARDS.to_owned();
    let open = refugium_words::shell::OPEN_FROM_PLATES;
    let (look, get) = if release_key.is_some() {
        (words::TO_LOOK_CHECKED, words::GET_CHECKED)
    } else {
        (words::TO_LOOK, words::GET)
    };
    let look = look
        .replace("<address>", &holder.address)
        .replace("<open>", open)
        .replace("<plate>", plate);
    let to_spend = if holder.notes.is_none() {
        words::TO_SPEND_BARE
    } else {
        words::TO_SPEND
    };
    let spend = to_spend.replace(
        "<first>",
        &if several {
            needs(facts, &lines)
        } else {
            words::PUT_SEED.to_owned()
        },
    );
    let before_move = words::BEFORE_MOVE.replace("<plate>", plate);

    // The date block and the rest block; `alone` when they are the only parts with a wallet.
    let both = !blocks.date.is_empty() && !blocks.rest.is_empty();
    let with_others = in_open || both;
    let mut joint = Vec::new();
    let mut money: Vec<String> = Vec::new();
    let sign = words::SIGN_AND_SEND
        .replace("<fee>", crate::send::FEE_LABEL)
        .replace("<build>", crate::send::BUILD_LABEL)
        .replace("<save>", crate::send::SAVE_LABEL)
        .replace("<card>", crate::restore::policy::POLICY_HEADING);
    if !blocks.date.is_empty() {
        let names = wallet_names(facts, &blocks.date);
        let head = if in_open {
            words::DATE_HEAD_IN.replace("<w>", &names)
        } else {
            words::DATE_HEAD.to_owned()
        };
        let head = blocks.dates.intro(facts, head, &[], &mut joint);
        let eight = if with_others {
            words::STEP_EIGHT_DATES.replace("<w>", &names)
        } else {
            words::STEP_EIGHT_ALL.to_owned()
        };
        let mut text = steps(facts, &blocks.date, words::DATE_STEPS)
            .replace("<get>", get)
            .replace("<open>", open)
            .replace("<everything>", crate::send::EVERYTHING_LABEL)
            .replace("<plate>", plate);
        if blocks.date.iter().all(|&k| facts.wallets[k].locked()) {
            text=text.replace("Never send only a part: what you leave behind can be locked again, often for about a year.",words::LW_64);
        }
        for (names, label) in blocks
            .absolute
            .iter()
            .zip([refugium_words::send::LW_40, refugium_words::send::LW_41])
        {
            if !names.is_empty() {
                text += &words::LW_60
                    .replace(
                        "<w>",
                        &wallet_names(facts, &names.iter().copied().collect::<Vec<_>>()),
                    )
                    .replace("<label>", label);
            }
        }
        money.push(format!(
            "{head}{text}{sign}{eight}{}",
            words::STEP_EIGHT_END
        ));
    }
    if !blocks.rest.is_empty() {
        let names = wallet_names(facts, &blocks.rest);
        let head = if with_others {
            words::REST_HEAD_IN.replace("<w>", &names)
        } else {
            words::REST_HEAD.to_owned()
        };
        let head = blocks.rests.intro(facts, head, &blocks.waits, &mut joint);
        let five = words::REST_STEP_FIVE
            .replace("<who>", crate::send::WHO_WILL_SIGN)
            .replace("<everything>", crate::send::EVERYTHING_RESTED_LABEL)
            .replace("<choice>", &rest_choices(&blocks.labels));
        money.push(format!(
            "{head}{}{five}{sign}{}",
            steps(facts, &blocks.rest, words::REST_STEPS)
                .replace("<get>", get)
                .replace("<open>", open)
                .replace("<plate>", plate),
            words::REST_STEP_EIGHT
        ));
    }

    // Who can still use a wallet is worked out without the owner's seats and this person's.
    let mut gone = own.clone();
    gone.extend(
        facts
            .people
            .iter()
            .filter(|p| p.name == owner)
            .flat_map(Person::seats),
    );
    let still: Vec<String> = facts
        .wallets
        .iter()
        .filter(|w| w.holds(&own))
        .filter_map(|w| {
            let seats: BTreeSet<u8> = w
                .ways
                .iter()
                .filter(|way| way.spend.locks.is_empty())
                .flat_map(|way| way.spend.without(&gone))
                .collect();
            let names: Vec<String> = facts.names(&seats);
            (!names.is_empty()).then(|| {
                words::STILL_USE
                    .replace("<names>", &and_list(&names))
                    .replace("<w>", &w.name)
            })
        })
        .collect();
    let co_signers = facts.co_signers(&person.name);
    let mut died = words::DIED.replace("<OWNER>", &owner.to_uppercase());
    if in_open {
        if !co_signers.is_empty() {
            died.push(' ');
            died.push_str(&words::TALK_TO.replace("<names>", &and_list(&co_signers)));
        }
    } else if !still.is_empty() {
        died = format!("{died} {} {}", still.join(" "), words::TALK_TO_THEM);
    }
    // The people to ask: in an heir's cover, those of the first wallet that has a co-signer.
    let ask = if in_open {
        co_signers.clone()
    } else {
        facts
            .wallets
            .iter()
            .filter(|w| w.holds(&own))
            .map(|w| {
                let seats = w.seats();
                let here = facts.names(&seats);
                co_signers
                    .iter()
                    .filter(|n| here.contains(n))
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .find(|n| !n.is_empty())
            .unwrap_or_default()
    };
    let every = if owners_page {
        words::OWNER_CHECK_EVERY
    } else {
        words::CHECK_EVERY
    };
    let check = every
        .replace("<owner>", &owner)
        .replace("<thing>", if in_open { KIT } else { BAG })
        .replace(
            "<ask>",
            &if ask.is_empty() {
                String::new()
            } else {
                words::AND_ASK.replace("<names>", &or_list(&ask))
            },
        );

    let mut out = vec![first, words::ONE_CARD_LINE.to_owned()];
    let mine: Vec<String> = lines
        .iter()
        .map(|l| line(l))
        .chain(said.cannot.map(str::to_owned))
        .collect();
    let has_date = !blocks.date.is_empty() || !blocks.rests.dated.is_empty();
    let mut when = mine.join(" ");
    if has_date {
        let moved = if blocks
            .date
            .iter()
            .chain(&blocks.rests.dated)
            .all(|&k| facts.wallets[k].locked())
        {
            words::LW_66
        } else if owners_page {
            words::OWNER_MOVED_LATER
        } else {
            words::MOVED_LATER
        };
        when.push(' ');
        when.push_str(&moved.replace("<owner>", &owner));
    }
    if in_open {
        out.push(words::WHAT_YOU_CAN_DO.replace("<lines>", &when));
    } else {
        out.push(words::WHEN_YOU_CAN.replace("<lines>", &when));
        if !any_today {
            let template = match (!has_date, owners_page) {
                (true, false) => words::BEFORE_THAT,
                (false, false) => words::BEFORE_THEN,
                (true, true) => words::OWNER_BEFORE_THAT,
                (false, true) => words::OWNER_BEFORE_THEN,
            };
            let (what, at) = if several {
                (words::ALL_PLATES, words::WHERE_THEM)
            } else {
                (PLATE_ONE, words::WHERE_IT)
            };
            out.push(
                template
                    .replace("<plate>", what)
                    .replace("<where>", at)
                    .replace("<owner>", &owner),
            );
        }
    }
    if !said.others.is_empty() {
        let head = if said.now_others {
            words::NOW_OTHERS
        } else {
            words::LATER_OTHERS
        };
        out.push(head.replace("<lines>", &said.others.join(" ")));
    }
    out.extend(secret);
    out.push(cards);
    if let Some(key) = release_key {
        out.extend(words::TO_GET.map(|p| {
            p.replace("<address>", &holder.address)
                .replace("<key>", key)
        }));
    }
    out.extend([look, spend, words::PLATE_DAMAGED.to_owned()]);
    if !blocks.shared.is_empty() {
        let mut para = if blocks.uncovered {
            words::SIGN_IN.replace("<w>", &wallet_names(facts, &blocks.shared))
        } else {
            words::SIGN_ALL.to_owned()
        };
        para.push_str(words::SIGN_START);
        if !joint.is_empty() {
            para.push_str(&words::SIGN_LOCKED.replace("<blocks>", &joint.join(" or ")));
        }
        para.push_str(
            &words::SIGN_TOGETHER
                .replace("<build>", crate::send::BUILD_LABEL)
                .replace("<save>", crate::send::SAVE_LABEL)
                .replace("<card>", crate::restore::policy::POLICY_HEADING),
        );
        out.push(para);
    }
    if !owners_page {
        out.push(died);
    }
    if !owners_page || !in_open {
        let stranger = if owners_page {
            words::OWNER_NO_STRANGER
        } else {
            words::NO_STRANGER
        };
        let warning = if !in_open {
            words::HEAD_STRANGER
        } else if several {
            words::HEAD_PLATES
        } else {
            words::HEAD_PLATE
        };
        out.push(
            stranger
                .replace("<warning>", warning)
                .replace("<whose>", if several { "their" } else { "its" })
                .replace("<plate>", plate)
                .replace("<owner>", &owner),
        );
    }
    if locked {
        out.push(before_move);
        out.extend(money);
    }
    if locked || !in_open {
        out.push(check);
    }
    if in_open {
        out.push(words::IF_YOU_LOSE.to_owned());
        if owners_page {
            out.push(words::OWNER_PLATE_LOST.to_owned());
        } else {
            let mut lost = words::PLATE_LOST.replace("<owner>", &owner);
            if !co_signers.is_empty() {
                lost.push_str(
                    &words::IF_DIED_TELL
                        .replace("<owner>", &owner)
                        .replace("<names>", &or_list(&co_signers)),
                );
            }
            out.push(lost);
            out.extend(last_lines(&owner, &seeds, &holder.brought));
        }
    }
    if holder.notes.is_none() {
        out.push(words::CV_20.to_owned());
    } else if holder.notes.as_deref().is_some_and(|notes| {
        // Match the executor wording in the original mr kit notes.
        notes.contains("with executor ")
    }) {
        out.push(words::EXECUTOR_CARD.to_owned());
    }
    out
}

/// `A AND B`, `A, B AND C`.
fn list_caps(items: &[String]) -> String {
    list(items, "AND")
}

/// The co-signer's last lines: what the owner kept of this person's seeds.
fn last_lines(owner: &str, seeds: &[super::people::Seed], brought: &BTreeSet<u8>) -> Vec<String> {
    let numbered = |want: bool| -> Vec<String> {
        seeds
            .iter()
            .enumerate()
            .filter(|(_, s)| brought.contains(&s.seat()) == want)
            .map(|(i, _)| plate_number(i))
            .collect()
    };
    let with = numbered(true);
    let kit = numbered(false);
    let ask = || match kit.as_slice() {
        [one] if one == "1" => words::ASK_ONE.to_owned(),
        [one] => words::ASK_ONE.replace(PLATE_ONE, &format!("plate {one}")),
        many => words::ASK_MANY.replace("<list>", &and_list(many)),
    };
    let out = match (kit.is_empty(), with.as_slice()) {
        (false, []) => vec![ask()],
        (true, [_]) => vec![words::ONLY_PLATE.to_owned()],
        (true, many) => vec![words::ALL_BROUGHT.replace("<list>", &and_list(many))],
        (false, [one]) => vec![words::ONE_BROUGHT.replace("<n>", one), ask()],
        (false, many) => vec![words::ALL_BROUGHT.replace("<list>", &and_list(many)), ask()],
    };
    out.into_iter()
        .map(|s| s.replace("<owner>", owner))
        .collect()
}

/// What the maker answered for one seed (KP-90, KP-90a).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InBox {
    /// [Its own plate].
    Own,
    /// [Its root plate].
    Root,
    /// [No], then whether the card with the person's key is in the box.
    No {
        /// KP-90a's answer.
        card: bool,
    },
}

/// `SEED E and SEED F`.
pub(super) fn seeds_said(seeds: &[(char, u8)]) -> String {
    and_list(
        &seeds
            .iter()
            .map(|&(l, seat)| super::seed_label(l, seat, seeds.iter().filter(|s| s.0 == l).count()))
            .collect::<Vec<_>>(),
    )
}

// KP-90 tells us which seeds grow from a root, not which of them share a root.
fn root_plates(roots: &[(char, u8)]) -> String {
    let added = if roots.len() == 1 {
        words::ROOT_PLATE
    } else {
        words::ROOT_PLATES
    };
    added.replace("SEED <L>", &seeds_said(roots))
}

/// The box's page, one paragraph per item, and the letters of its seeds not in `checked`, seats
/// rising. `answers`, `passphrase` and `checked` go by the seed's first seat.
pub(super) fn box_cover(
    facts: &Facts<'_>,
    answers: &BTreeMap<u8, InBox>,
    passphrase: &BTreeSet<u8>,
    checked: &BTreeSet<u8>,
) -> (Vec<String>, Vec<(char, u8)>) {
    let mut plates: Vec<String> = Vec::new();
    let mut roots: Vec<(char, u8)> = Vec::new();
    let mut here: BTreeSet<u8> = BTreeSet::new();
    let mut absent: Vec<String> = Vec::new();
    let mut cards = 0usize;
    for person in facts.people {
        for seed in seeds_by_seat(person) {
            match answers.get(&seed.seat()) {
                Some(InBox::Own) => {
                    plates.push(
                        words::BOX_PLATE
                            .replace("<L>", &seed.letter.to_string())
                            .replace("<name>", &person.name),
                    );
                    here.extend(seed.seats.iter().copied());
                }
                Some(InBox::Root) => {
                    roots.push((seed.letter, seed.seat()));
                    here.extend(seed.seats.iter().copied());
                }
                Some(InBox::No { card: true }) => cards += 1,
                Some(InBox::No { card: false }) | None => {
                    if !absent.contains(&person.name) {
                        absent.push(person.name.clone());
                    }
                }
            }
        }
    }
    let count = if plates.len() == 1 {
        words::ONE_PLATE.to_owned()
    } else {
        words::SEED_PLATES.replace("<n>", &plates.len().to_string())
    };
    let mut what = words::BOX_WHAT
        .replace("<n>", &count)
        .replace("<list>", &plates.join(", "))
        .replace(
            "<m>",
            &if cards == 1 {
                words::OTHER_CARD.to_owned()
            } else {
                words::OTHER_CARDS.replace("<m>", &cards.to_string())
            },
        );
    if !roots.is_empty() {
        what.push(' ');
        what.push_str(&root_plates(&roots));
    }
    let mut can = if absent.is_empty() {
        let said = said(facts, &here, &BTreeMap::new());
        let lines: Vec<String> = said
            .now
            .iter()
            .chain(&said.later)
            .map(|l| l.text.clone())
            .collect();
        let lines = if lines.is_empty() {
            words::CV_07.to_owned()
        } else {
            lines.join(" ")
        };
        words::BOX_CAN.replace("<lines>", &lines)
    } else {
        let owner = facts.owner();
        let line = if plates.len() + roots.len() == 1 {
            words::BOX_CANNOT_ONE
        } else {
            words::BOX_CANNOT
        };
        let mut cannot = line.replace("<names>", &and_list(&absent));
        let others: Vec<String> = absent.iter().filter(|n| **n != owner).cloned().collect();
        if !others.is_empty() {
            cannot.push_str(&words::ASK_FOR_IT.replace("<names>", &and_list(&others)));
        }
        if absent.contains(&owner) {
            cannot.push_str(&words::LOOK_AMONG.replace("<owner>", &owner));
        }
        cannot
    };
    for seed in facts.people.iter().flat_map(seeds_by_seat) {
        if here.contains(&seed.seat()) && passphrase.contains(&seed.seat()) {
            can.push_str(&words::BOX_PASSPHRASE.replace("<L>", &seed.letter.to_string()));
        }
    }
    // A seed with no check file may have a passphrase that nothing here knows of.
    let unchecked: BTreeMap<u8, char> = facts
        .people
        .iter()
        .flat_map(seeds_by_seat)
        .filter(|s| here.contains(&s.seat()) && !checked.contains(&s.seat()))
        .map(|s| (s.seat(), s.letter))
        .collect();
    let unchecked: Vec<(char, u8)> = unchecked.into_iter().map(|(s, l)| (l, s)).collect();
    match unchecked.as_slice() {
        [] => {}
        [one] => can.push_str(&words::BOX_UNCHECKED_ONE.replace("<L>", &one.0.to_string())),
        many => can.push_str(&words::BOX_UNCHECKED.replace("<seeds>", &seeds_said(many))),
    }
    let mut holders: Vec<String> = Vec::new();
    for p in facts.people.iter().filter(|p| p.role != Role::Owner) {
        if !holders.contains(&p.name) {
            holders.push(p.name.clone());
        }
    }
    let mut out = vec![what, can];
    match holders.as_slice() {
        [] => {}
        [one] => out.push(words::BOX_KIT.replace("<name>", one)),
        many => out.push(words::BOX_KITS.replace("<names>", &and_list(many))),
    }
    let co_signers = facts.co_signers("");
    let mut settle = words::BOX_SETTLE.to_owned();
    if !co_signers.is_empty() {
        settle.push_str(&words::BOX_TALK.replace("<names>", &and_list(&co_signers)));
    }
    out.push(settle);
    (out, unchecked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::people::Seed;

    // Disposable public fixture. Never a release key.
    const TEST_KEY: &str = "RWSXWlx8d+0dAxURRKZlqRcSHrOTlgK5r4/3Q57fD6XlUOCi0We6R3Me";

    #[test]
    fn ts_kit_steps() {
        let people: Vec<_> = ["Brian", "Liz"]
            .into_iter()
            .zip(0u8..)
            .map(|(name, seat)| Person {
                name: name.into(),
                role: if seat == 0 { Role::Owner } else { Role::Heir },
                seeds: vec![Seed {
                    letter: if seat == 0 { 'B' } else { 'C' },
                    seats: vec![seat],
                }],
            })
            .collect();
        let holder = Holder {
            person: &people[1],
            cards: 1,
            brought: BTreeSet::new(),
            passphrase: BTreeSet::new(),
            arranged: false,
            day: "Today".into(),
            address: "example.org".into(),
            notes: None,
        };
        for rest in [false, true] {
            let lock = if rest {
                (LockKind::Blocks, 20)
            } else {
                (LockKind::Height, 300)
            };
            let way = |seat: u8| Way {
                spend: Spend {
                    seats: BTreeSet::from([seat]),
                    locks: if seat == 0 { vec![] } else { vec![lock] },
                    sets: vec![BTreeSet::from([seat])],
                    groups: None,
                    known: vec![],
                },
                wait: (seat == 1 && rest).then_some(lock),
                until: (seat == 1 && !rest).then_some(lock),
                months: None,
                reached: false,
                raw_reached: false,
                newer: None,
            };
            let wallet = |name: &str, taproot| WalletFacts {
                tip: None,
                name: name.into(),
                taproot,
                ways: vec![way(0), way(1)],
            };
            for wallets in [
                vec![wallet("Family", true)],
                vec![wallet("Family", true), wallet("Vault", false)],
                vec![wallet("Vault", false)],
            ] {
                let facts = Facts {
                    wallets,
                    people: &people,
                    creator: "Brian".into(),
                };
                let insert = if facts.wallets[0].taproot {
                    words::TAPROOT_STEP.replace("<w>", "Family")
                } else {
                    String::new()
                };
                for key in [None, Some(TEST_KEY)] {
                    let lines = cover(&facts, &holder, key);
                    let page = lines.join(" ");
                    let html = crate::kits::page::cover_html(&lines, Some(&holder.address), key);
                    let step = if key.is_some() {
                        words::GET_CHECKED
                    } else {
                        words::GET
                    };
                    assert!(page.contains(&format!("without them the money is gone when the device breaks. {insert}2. {step}")), "{page}");
                    assert_eq!(
                        page.matches("the device must be able to sign a taproot script")
                            .count(),
                        usize::from(!insert.is_empty())
                    );
                    assert!(
                        html.contains(r#"<span style="white-space:nowrap">example.org</span>"#)
                    );
                    assert!(!page.contains("<get>") && !page.contains("<key>"));
                    if key.is_some() {
                        assert!(
                            page.find("TO GET REFUGIUM WALLET. ").unwrap()
                                < page.find("TO LOOK. ").unwrap()
                        );
                        assert!(page.contains(&format!("[minisign -Vm SHA256SUMS -P {TEST_KEY}]")));
                        assert!(page.contains("Get and check Refugium Wallet as above"));
                        for (item, face) in words::TO_GET_TYPED
                            .map(|t| (t, ""))
                            .into_iter()
                            .chain([(TEST_KEY, ";font-family:monospace,monospace")])
                        {
                            let count = if item == "https://jedisct1.github.io/minisign/" {
                                2
                            } else {
                                1
                            };
                            let span =
                                format!(r#"<span style="white-space:nowrap{face}">{item}</span>"#);
                            assert_eq!(html.matches(&span).count(), count, "{item}");
                            assert_eq!(page.matches(item).count(), count, "{item}");
                        }
                    } else {
                        assert!(page.contains("Get Refugium Wallet only from example.org"));
                        for word in [
                            "TO GET REFUGIUM WALLET",
                            "minisign",
                            "SHA256SUMS",
                            "Get and check",
                            TEST_KEY,
                        ] {
                            assert!(!html.contains(word) && !page.contains(word), "{word}");
                        }
                    }
                }
                assert!(
                    facts
                        .kinds(&BTreeSet::from([1]))
                        .iter()
                        .all(|k| k == &[(1, if rest { Kind::Rest } else { Kind::Date })])
                );
            }
        }
    }

    /// CV-03 past mr's cap. No card of the goldens has two seats that every set needs there, so
    /// the path is built here.
    #[test]
    fn kits_past_cap_names_joined() {
        const NAMES: [&str; 9] = [
            "Bob", "Cara", "Me", "Dan", "Eve", "Fay", "Gus", "Hal", "Ida",
        ];
        let people: Vec<Person> = (0u8..)
            .zip(NAMES)
            .map(|(seat, name)| Person {
                name: name.to_owned(),
                role: Role::CoSigner,
                seeds: vec![Seed {
                    letter: 'A',
                    seats: vec![seat],
                }],
            })
            .collect();
        let facts = Facts {
            wallets: vec![WalletFacts {
                tip: None,
                name: "W".to_owned(),
                ways: Vec::new(),
                taproot: false,
            }],
            people: &people,
            creator: String::new(),
        };
        let line = |mand: &[u8], need: usize| {
            let mand: BTreeSet<u8> = mand.iter().copied().collect();
            let group: BTreeSet<u8> = (2..9).collect();
            let way = Way {
                spend: Spend {
                    seats: mand.union(&group).copied().collect(),
                    locks: Vec::new(),
                    sets: Vec::new(),
                    groups: Some((mand, vec![(need, group)])),
                    known: Vec::new(),
                },
                wait: None,
                until: None,
                months: None,
                reached: false,
                raw_reached: false,
                newer: None,
            };
            own_line(&facts, 0, &way, &BTreeSet::from([2]), &BTreeMap::new())
                .expect("a line")
                .text
        };
        const OF: &str = "six of Dan, Eve, Fay, Gus, Hal and Ida.";
        assert_eq!(
            line(&[0, 1], 7),
            format!("Spend from W together with Bob, Cara, and {OF}")
        );
        assert_eq!(
            line(&[0], 7),
            format!("Spend from W together with Bob, and {OF}")
        );
        // Nothing more is needed of the group.
        assert_eq!(line(&[0, 1], 1), "Spend from W together with Bob and Cara.");
    }
}

#[cfg(test)]
mod seeds_said_tests {
    #[test]
    fn kits_root_plates_of_one_letter_show_seats() {
        assert_eq!(
            super::root_plates(&[('E', 0), ('E', 1)]),
            "The root plate or plates from which SEED E, seat @0 and SEED E, seat @1 grow."
        );
        assert_eq!(
            super::root_plates(&[('F', 2)]),
            "1 root plate, from which SEED F grows."
        );
    }

    #[test]
    fn kits_unchecked_seeds_of_one_letter_show_seats() {
        assert_eq!(
            super::seeds_said(&[('E', 0), ('E', 1), ('F', 2)]),
            "SEED E, seat @0, SEED E, seat @1 and SEED F"
        );
    }

    /// Step 5 of the rest block with one waiting time and with two (heir spec K2).
    #[test]
    fn kits_rest_step_quotes_every_wait() {
        let choice = |sequence| super::Choice {
            sequence,
            dated: false,
            together: false,
        };
        let of = |w| {
            let wait = crate::dashboard::format::wait_text(w);
            format!("\"An heir whose money must rest {wait}, alone\"")
        };
        assert_eq!(super::rest_choices(&[(choice(65_535), false)]), of(65_535));
        assert_eq!(
            super::rest_choices(&[(choice(9), false), (choice(20), false)]),
            format!(
                "{} or {}, as your line for that wallet above says",
                of(9),
                of(20)
            )
        );
    }
}
