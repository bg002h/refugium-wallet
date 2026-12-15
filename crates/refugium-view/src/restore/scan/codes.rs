//! MOH R3 (RW-5a, RW-5b): the wallet restore page's codes, which of them the
//! scans have read, the panel line that names the missing ones, and whether the
//! panel may check at once. Code order is the page's: code 1 (the wallet's
//! birth), the card's parts, one `Seat check <L>` per seat the card leaves
//! untied (seat order), then each such seat's key plate parts.
use super::{KeyParts, Kit, seat_fits};
use mr_codec::{card, chunked, plates};
use std::collections::{BTreeMap, BTreeSet};

/// The panel's line and whether the records are complete enough to check.
pub(super) struct Progress {
    pub text: String,
    pub ready: bool,
}

struct Entry {
    number: Option<usize>,
    label: String,
    read: bool,
}

/// The listed codes, numbered while every earlier group's size is known.
struct List {
    entries: Vec<Entry>,
    next: Option<usize>,
}

impl List {
    fn push(&mut self, label: String, read: bool) {
        self.entries.push(Entry {
            number: self.next,
            label,
            read,
        });
        if let Some(n) = &mut self.next {
            *n += 1;
        }
    }

    /// A group none of whose parts is read: its size, and so every later number, is unknown.
    fn push_group(&mut self, label: String) {
        self.entries.push(Entry {
            number: None,
            label,
            read: false,
        });
        self.next = None;
    }
}

fn letter(c: &card::Card, seat: u8) -> char {
    c.seat_letters
        .get(usize::from(seat))
        .map_or('?', |&l| mr_codec::header::letter_char(l))
}

impl Kit {
    pub(super) fn progress(&self, net: mr_codec::Network) -> Progress {
        let mut list = List {
            entries: Vec::new(),
            next: Some(1),
        };
        list.push("Wallet birth".into(), self.birth.is_some());
        let card = if self.card.complete() {
            let rows: Vec<_> = self.card.rows.values().collect();
            chunked::decode_strings(&rows, net).ok()
        } else {
            None
        };
        if self.card.count > 0 {
            for i in 0..self.card.count {
                list.push(
                    format!("Wallet card, part {} of {}", i + 1, self.card.count),
                    self.card.rows.contains_key(&i),
                );
            }
        } else {
            list.push_group("Wallet card".into());
        }
        let mut ready = false;
        if let Some(c) = &card {
            let used: BTreeSet<u8> = (0..c.shape_count())
                .filter_map(|i| c.shape(i).ok())
                .flat_map(|s| s.seats())
                .collect();
            let required: Vec<u8> = c.card_seats().untied.intersection(&used).copied().collect();
            for &seat in &required {
                list.push(
                    format!("Seat check {}", letter(c, seat)),
                    self.checks.contains_key(&u32::from(seat)),
                );
            }
            let assigned = self.assign(c, &required);
            let mut plates_read = true;
            for &seat in &required {
                if self.lines.contains_key(&seat) {
                    continue;
                }
                let l = letter(c, seat);
                match assigned.get(&seat) {
                    Some(g) => {
                        for i in 0..g.parts.count {
                            list.push(
                                format!("Key plate {l}, part {} of {}", i + 1, g.parts.count),
                                g.parts.rows.contains_key(&i),
                            );
                        }
                        plates_read &= g.parts.complete();
                    }
                    None => {
                        list.push_group(format!("Key plate {l}"));
                        plates_read = false;
                    }
                }
            }
            ready = plates_read
                && required
                    .iter()
                    .all(|s| self.checks.contains_key(&u32::from(*s)));
        }
        let missing: Vec<String> = list
            .entries
            .iter()
            .filter(|e| !e.read)
            .map(|e| match e.number {
                Some(n) => format!("code {n} ({})", e.label),
                None => e.label.clone(),
            })
            .collect();
        let head = if list.next.is_some() {
            let read = list.entries.iter().filter(|e| e.read).count();
            format!("Read {read} of {} codes.", list.entries.len())
        } else {
            let read = usize::from(self.birth.is_some())
                + self.card.rows.len()
                + self.checks.len()
                + self
                    .keys
                    .values()
                    .map(|g| g.parts.rows.len())
                    .sum::<usize>();
            if read == 1 {
                "Read 1 code so far.".to_owned()
            } else {
                format!("Read {read} codes so far.")
            }
        };
        let text = if missing.is_empty() {
            head
        } else {
            format!("{head} Still needed: {}.", missing.join(", "))
        };
        Progress { text, ready }
    }

    /// Which key group is each required seat's: by the seat label typed with
    /// it, by the one seat a complete group fits, and last by elimination (one
    /// group left over and one seat left over).
    fn assign(&self, c: &card::Card, required: &[u8]) -> BTreeMap<u8, &KeyParts> {
        let mut out: BTreeMap<u8, &KeyParts> = BTreeMap::new();
        let mut loose: Vec<&KeyParts> = Vec::new();
        for g in self.keys.values() {
            if let Some(seat) = g.seat {
                out.entry(seat).or_insert(g);
                continue;
            }
            let fits = if g.parts.complete() {
                let rows: Vec<_> = g.parts.rows.values().map(String::as_str).collect();
                plates::read_key(1, &rows).ok().map(|key| {
                    required
                        .iter()
                        .copied()
                        .filter(|&i| seat_fits(c, i, &key.path, key.fingerprint, &key.xpub))
                        .collect::<Vec<_>>()
                })
            } else {
                None
            };
            match fits.as_deref() {
                Some([seat]) => {
                    out.entry(*seat).or_insert(g);
                }
                _ => loose.push(g),
            }
        }
        let free: Vec<u8> = required
            .iter()
            .copied()
            .filter(|s| !out.contains_key(s) && !self.lines.contains_key(s))
            .collect();
        if let ([g], [seat]) = (loose.as_slice(), free.as_slice()) {
            out.insert(*seat, g);
        }
        out
    }
}
