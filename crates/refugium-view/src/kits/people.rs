//! Who is on the page, and what each kit holds (spec 5.2 and 5.3).

use std::collections::{BTreeMap, BTreeSet};

use miniscript::bitcoin::bip32::Fingerprint;

use super::record::Role;

/// One seed: the seats it fills, known by its first seat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seed {
    /// Its letter, `A` to `P`.
    pub letter: char,
    /// Its seats, rising; never empty.
    pub seats: Vec<u8>,
}

impl Seed {
    /// The first seat: the seed's name in the record.
    pub fn seat(&self) -> u8 {
        self.seats.first().copied().unwrap_or(0)
    }
}

/// One person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    /// The name.
    pub name: String,
    /// The part.
    pub role: Role,
    /// The seeds, by first seat.
    pub seeds: Vec<Seed>,
}

impl Person {
    /// Every seat of the person.
    pub fn seats(&self) -> BTreeSet<u8> {
        self.seeds.iter().flat_map(|s| s.seats.clone()).collect()
    }

    /// The lowest seat of the person's seeds.
    pub fn lowest_seat(&self) -> u8 {
        self.seeds.iter().map(Seed::seat).min().unwrap_or(0)
    }

    /// `<name>` of a plan or page file: lower case, every character but a to z and 0 to 9
    /// becomes `-`, then `-<lowest seat>`.
    pub fn file_name(&self) -> String {
        let slug: String = self
            .name
            .chars()
            .flat_map(char::to_lowercase)
            .map(|c| {
                if c.is_ascii_lowercase() || c.is_ascii_digit() {
                    c
                } else {
                    '-'
                }
            })
            .collect();
        format!("{slug}-{}", self.lowest_seat())
    }
}

/// The seeds of a card: seats with one letter are one seed, unless their two master
/// fingerprints are known and differ.
pub fn seeds(letters: &[char], fingerprints: &[Option<Fingerprint>]) -> Vec<Seed> {
    let known = |seat: u8| fingerprints.get(usize::from(seat)).copied().flatten();
    let mut out: Vec<Seed> = Vec::new();
    for (i, &letter) in letters.iter().enumerate() {
        let Ok(seat) = u8::try_from(i) else { break };
        match out.iter_mut().find(|s| {
            s.letter == letter
                && s.seats
                    .iter()
                    .all(|x| known(*x).zip(known(seat)).is_none_or(|(a, b)| a == b))
        }) {
            Some(s) => s.seats.push(seat),
            None => out.push(Seed {
                letter,
                seats: vec![seat],
            }),
        }
    }
    out
}

/// The people the kit notes name: each `kit <name> (<role>):` that holds a seed letter, with
/// every letter of that kit. `None` when the notes name nobody, or the letters do not give each
/// seed one person. `seed F#0d9dbf98` is the seed of that letter and master fingerprint.
pub fn from_notes(
    notes: &str,
    seeds: &[Seed],
    fingerprints: &[Option<Fingerprint>],
) -> Option<Vec<Person>> {
    let mut lines: Vec<(String, Role, BTreeSet<String>)> = Vec::new();
    // The `kit` lines, and which of them are an executor's.
    let mut executors: Vec<bool> = Vec::new();
    let mut open: Option<usize> = None;
    for line in notes.lines() {
        if let Some(head) = line.strip_prefix("kit ").and_then(|h| h.strip_suffix("):")) {
            open = None;
            let Some((name, role)) = head.rsplit_once(" (") else {
                continue;
            };
            executors.push(role == "executor");
            let role = match role {
                "creator" => Role::Owner,
                "co-signer" | "executor" => Role::CoSigner,
                "heir" => Role::Heir,
                _ => {
                    executors.pop();
                    continue;
                }
            };
            lines.push((name.to_owned(), role, BTreeSet::new()));
            open = Some(lines.len() - 1);
        } else if let (Some(k), Some(rest)) = (open, line.trim_start().strip_prefix("ms1 plates:"))
        {
            for part in rest.split(',') {
                let seed = part.trim().strip_prefix("seed ").unwrap_or("");
                if seed.starts_with(|c: char| c.is_ascii_uppercase())
                    && let Some(kit) = lines.get_mut(k)
                {
                    kit.2.insert(seed.to_owned());
                }
            }
        }
    }
    // An executor's line without a letter gives no role (spec 5.2). The other lines with one name
    // are one person, under the first line's spelling.
    let mut kits: Vec<(String, Role, BTreeSet<String>)> = Vec::new();
    for ((name, role, letters), executor) in lines.into_iter().zip(executors) {
        if executor && letters.is_empty() {
            continue;
        }
        let form = same_form(&name);
        if let Some(kit) = kits.iter_mut().find(|kit| same_form(&kit.0) == form) {
            if rank(role) < rank(kit.1) {
                kit.1 = role;
            }
            kit.2.extend(letters);
        } else {
            kits.push((name, role, letters));
        }
    }
    let is = |named: &str, s: &Seed| match named.split_once('#') {
        None => named.starts_with(s.letter),
        Some((l, fp)) => {
            l == s.letter.to_string()
                && s.seats.iter().any(|x| {
                    fingerprints
                        .get(usize::from(*x))
                        .copied()
                        .flatten()
                        .is_some_and(|f| f.to_string() == fp)
                })
        }
    };
    let people: Vec<Person> = kits
        .into_iter()
        .filter(|(_, _, named)| !named.is_empty())
        .map(|(name, role, named)| Person {
            name,
            role,
            seeds: seeds
                .iter()
                .filter(|s| named.iter().any(|n| is(n, s)))
                .cloned()
                .collect(),
        })
        .collect();
    covers(&people, seeds).then_some(people)
}

/// Which role a person with several kit lines has: the lowest.
fn rank(role: Role) -> u8 {
    match role {
        Role::Owner => 0,
        Role::CoSigner => 1,
        Role::Heir => 2,
    }
}

/// Whether every seed is one person's, and every person has a seed.
pub fn covers(people: &[Person], seeds: &[Seed]) -> bool {
    !people.is_empty()
        && people.iter().all(|p| !p.seeds.is_empty())
        && seeds.iter().all(|s| {
            people
                .iter()
                .filter(|p| p.seeds.iter().any(|x| x.seat() == s.seat()))
                .count()
                == 1
        })
}

/// What KP-04 and KP-05 answered: a name per seed (by first seat), and the owner's seed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    /// Each seed's name.
    pub by_seat: BTreeMap<u8, String>,
    /// KP-05: the owner's seed.
    pub owner: u8,
    /// KP-94 answered [Yes, one person], by the name's comparing form ([`same_form`]).
    pub one_person: BTreeSet<String>,
}

/// KP-94: a name given to more than one seed, not yet answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SameName {
    /// The spelling of the lowest seat, trimmed.
    pub name: String,
    /// Its seeds, by first seat.
    pub seats: Vec<u8>,
}

impl SameName {
    /// KP-94's text.
    pub fn text(&self) -> String {
        use refugium_words::kits::{KP_94, KP_94_MANY};
        let t = if self.seats.len() == 2 {
            KP_94.to_owned()
        } else {
            KP_94_MANY.replace("<n>", &self.seats.len().to_string())
        };
        t.replace("<name>", &self.name)
    }

    /// The comparing form of the name.
    pub fn form(&self) -> String {
        same_form(&self.name)
    }

    /// [No, change a name]: every one of those name fields but the lowest seat's is emptied.
    pub fn change(&self, names: &mut Names) {
        for seat in self.seats.iter().skip(1) {
            names.by_seat.remove(seat);
        }
    }
}

/// A name as names are compared: trimmed, runs of spaces as one, without letter case.
pub fn same_form(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// A character of a name the request file takes (spec 3.1).
fn name_char(c: char) -> bool {
    c.is_alphanumeric() || " .,'-\u{2019}_()".contains(c)
}

/// The most characters of a name.
const NAME_MAX: usize = 64;

/// Why KP-04 does not take `name` (KP-96, KP-96a); `None`: it does, or the field is empty.
pub fn name_refusal(name: &str) -> Option<String> {
    use refugium_words::kits::{KP_96, KP_96A};
    let name = name.trim();
    if let Some(c) = name.chars().find(|c| !name_char(*c)) {
        return Some(KP_96.replace("<character>", &c.to_string()));
    }
    if let Err(e) = crate::field_guard::check(name) {
        return Some(e.text().to_owned());
    }
    let n = name.chars().count();
    (n > NAME_MAX).then(|| KP_96A.replace("<n>", &n.to_string()))
}

/// The name as the request file writes it: a character it does not take is `-`, and the name
/// ends at 64 characters. Kit notes can hold such a name; nothing else can.
pub fn request_name(name: &str) -> String {
    let s: String = name
        .trim()
        .chars()
        .map(|c| if name_char(c) { c } else { '-' })
        .take(NAME_MAX)
        .collect();
    s.trim().to_owned()
}

/// Why the answers give no people yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NamesNeed {
    /// A seed has no name.
    Missing,
    /// KP-96 or KP-96a: the seed at this first seat has a name the page does not take.
    Refused(u8, String),
    /// KP-94.
    Same(SameName),
}

/// The people of the answers. `unlocked` holds the seats with an unlocked path.
pub fn from_names(
    names: &Names,
    seeds: &[Seed],
    unlocked: &BTreeSet<u8>,
) -> Result<Vec<Person>, NamesNeed> {
    if seeds.iter().any(|s| {
        names
            .by_seat
            .get(&s.seat())
            .is_none_or(|n| n.trim().is_empty())
    }) {
        return Err(NamesNeed::Missing);
    }
    if let Some((seat, text)) = seeds.iter().find_map(|s| {
        let name = names.by_seat.get(&s.seat())?;
        Some((s.seat(), name_refusal(name)?))
    }) {
        return Err(NamesNeed::Refused(seat, text));
    }
    let mut by_seat: Vec<&Seed> = seeds.iter().collect();
    by_seat.sort_by_key(|s| s.seat());
    // Each name's seeds, in the order of the name's first seat.
    let mut groups: Vec<(String, String, Vec<Seed>)> = Vec::new();
    for seed in by_seat {
        let name = names.by_seat.get(&seed.seat()).map_or("", |n| n.trim());
        let form = same_form(name);
        match groups.iter_mut().find(|g| g.0 == form) {
            Some(g) => g.2.push(seed.clone()),
            None => groups.push((form, name.to_owned(), vec![seed.clone()])),
        }
    }
    if let Some((_, name, seeds)) = groups
        .iter()
        .find(|g| g.2.len() > 1 && !names.one_person.contains(&g.0))
    {
        return Err(NamesNeed::Same(SameName {
            name: name.clone(),
            seats: seeds.iter().map(Seed::seat).collect(),
        }));
    }
    Ok(groups
        .into_iter()
        .map(|(_, name, seeds)| {
            let role = if seeds.iter().any(|s| s.seats.contains(&names.owner)) {
                Role::Owner
            } else if seeds
                .iter()
                .any(|s| s.seats.iter().any(|x| unlocked.contains(x)))
            {
                Role::CoSigner
            } else {
                Role::Heir
            };
            Person { name, role, seeds }
        })
        .collect())
}

/// The order of the page: heirs, co-signers, the owner last; inside each group by the first
/// letter, then by the seat.
pub fn sort(people: &mut [Person]) {
    people.sort_by_key(|p| {
        (
            match p.role {
                Role::Heir => 0,
                Role::CoSigner => 1,
                Role::Owner => 2,
            },
            p.seeds.iter().map(|s| s.letter).min().unwrap_or('A'),
            p.lowest_seat(),
        )
    });
}

/// One card of a kit: the wallet card (`seat` none) or the key of a seat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitCard {
    /// The key's seat; `None` for the wallet card.
    pub seat: Option<u8>,
    /// The card's strings (its codes), in order.
    pub strings: Vec<String>,
}

/// A kit's cards (spec 5.3): the wallet card, then the key of every seat that is not the
/// person's, seats rising.
pub fn kit_cards(
    card: &[String],
    keys: &BTreeMap<u8, Vec<String>>,
    person: &Person,
) -> Vec<KitCard> {
    let own = person.seats();
    let mut out = vec![KitCard {
        seat: None,
        strings: card.to_vec(),
    }];
    out.extend(
        keys.iter()
            .filter(|(seat, _)| !own.contains(seat))
            .map(|(seat, strings)| KitCard {
                seat: Some(*seat),
                strings: strings.clone(),
            }),
    );
    out
}

/// Every code of a kit, in kit order.
pub fn codes(cards: &[KitCard]) -> Vec<&str> {
    cards
        .iter()
        .flat_map(|c| c.strings.iter().map(String::as_str))
        .collect()
}

/// The first 16 hex of SHA-256 over the kit's codes, each followed by a line feed.
pub fn list_hash(cards: &[KitCard]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for c in codes(cards) {
        h.update(c.as_bytes());
        h.update(b"\n");
    }
    h.finalize()[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
