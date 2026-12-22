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
    /// The code as the page prints it, when it is read.
    string: Option<String>,
}

/// The listed codes, numbered while every earlier group's size is known.
struct List {
    entries: Vec<Entry>,
    next: Option<usize>,
}

impl List {
    fn push(&mut self, label: String, string: Option<String>) {
        self.entries.push(Entry {
            number: self.next,
            label,
            read: string.is_some(),
            string,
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
            string: None,
        });
        self.next = None;
    }
}

fn letter(c: &card::Card, seat: u8) -> char {
    c.seat_letters
        .get(usize::from(seat))
        .map_or('?', |&l| mr_codec::header::letter_char(l))
}

/// The seats a wallet of the card uses and whose key is not on the card.
fn needed(c: &card::Card) -> Vec<u8> {
    let used: BTreeSet<u8> = (0..c.shape_count())
        .filter_map(|i| c.shape(i).ok())
        .flat_map(|s| s.seats())
        .collect();
    c.card_seats().untied.intersection(&used).copied().collect()
}

impl Kit {
    pub(super) fn progress(&self, net: mr_codec::Network) -> Progress {
        self.listed(net).0
    }

    /// The wallet restore page's codes in print order, each with its string, when every code is
    /// read (a restored wallet's page prints exactly the codes read; `birth` is code 1 when R3
    /// read none).
    pub(super) fn page(
        &self,
        net: mr_codec::Network,
        birth: &str,
    ) -> Option<Vec<(usize, usize, String, String)>> {
        let list = self.listed(net).1;
        let total = list.len();
        let mut out = Vec::new();
        for (i, e) in list.into_iter().enumerate() {
            let string = if i == 0 {
                e.string.unwrap_or_else(|| birth.to_owned())
            } else {
                e.string?
            };
            out.push((e.number?, total, e.label, string));
        }
        Some(out)
    }

    fn listed(&self, net: mr_codec::Network) -> (Progress, Vec<Entry>) {
        let mut list = List {
            entries: Vec::new(),
            next: Some(1),
        };
        list.push(
            refugium_words::restore::WALLET_BIRTH_3.into(),
            self.birth.clone(),
        );
        let card = if self.card.complete() {
            let rows: Vec<_> = self.card.rows.values().collect();
            chunked::decode_strings(&rows, net).ok()
        } else {
            None
        };
        if self.card.count > 0 {
            for i in 0..self.card.count {
                list.push(
                    refugium_words::restore::wallet_card_part_of_3(i + 1, self.card.count),
                    self.card.rows.get(&i).cloned(),
                );
            }
        } else {
            list.push_group(refugium_words::restore::WALLET_CARD.into());
        }
        let mut ready = false;
        if let Some(c) = &card {
            let required = needed(c);
            for &seat in &required {
                list.push(
                    refugium_words::restore::seat_check_3(letter(c, seat)),
                    self.checks.get(&u32::from(seat)).map(|a| match &a.set_id {
                        Some(id) => format!("{id}:@{}={}", a.seat, a.check),
                        None => format!("@{}={}", a.seat, a.check),
                    }),
                );
            }
            let assigned = self.assign(c, &required);
            let mut plates_read = true;
            for &seat in &required {
                let l = letter(c, seat);
                // A `seat key:` line or a key from a signing device is the
                // seat's one code.
                let single = self.lines.get(&seat).cloned();
                if let Some(text) = single.or_else(|| self.record_of(c, seat)) {
                    list.push(refugium_words::restore::key_plate(l), Some(text));
                    continue;
                }
                match assigned.get(&seat) {
                    Some(g) => {
                        for i in 0..g.parts.count {
                            list.push(
                                refugium_words::restore::key_plate_part_of_2(
                                    i + 1,
                                    g.parts.count,
                                    l,
                                ),
                                g.parts.rows.get(&i).cloned(),
                            );
                        }
                        plates_read &= g.parts.complete();
                    }
                    None => {
                        list.push_group(refugium_words::restore::key_plate(l));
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
                Some(n) => refugium_words::restore::code_2(&e.label, n),
                None => e.label.clone(),
            })
            .collect();
        let head = if list.next.is_some() {
            let read = list.entries.iter().filter(|e| e.read).count();
            refugium_words::restore::read_of_codes(list.entries.len(), read)
        } else {
            let read = usize::from(self.birth.is_some())
                + self.card.rows.len()
                + self.checks.len()
                + self.lines.len()
                + self.records.len()
                + self
                    .keys
                    .values()
                    .map(|g| g.parts.rows.len())
                    .sum::<usize>();
            if read == 1 {
                refugium_words::restore::READ_1_CODE_SO_FAR.to_owned()
            } else {
                refugium_words::restore::read_codes_so_far(read)
            }
        };
        let text = if missing.is_empty() {
            head
        } else {
            format!("{head} Still needed: {}.", missing.join(", "))
        };
        (Progress { text, ready }, list.entries)
    }

    /// The seat's key from a signing device, written with its seat label: the
    /// record of that seat, or one without a seat that fits this seat alone.
    fn record_of(&self, c: &card::Card, seat: u8) -> Option<String> {
        self.records.iter().find_map(|(marked, text)| {
            let at = marked.or_else(|| {
                let key = super::record(text)?;
                let mut fits = (0..c.card_seats().paths.len())
                    .filter_map(|i| u8::try_from(i).ok())
                    .filter(|&i| seat_fits(c, i, &key.path, key.fingerprint, &key.xpub));
                fits.next().filter(|_| fits.next().is_none())
            })?;
            let body = super::after_seat_label(text).unwrap_or(text);
            (at == seat).then(|| format!("@{seat}={body}"))
        })
    }

    /// RS-01's words, when the card is read and exactly one needed seat has
    /// no key: no plate (one read in part counts), no `seat key:` line and no
    /// key from a signing device.
    pub(super) fn own_key_help(mut self, net: mr_codec::Network) -> Option<String> {
        self.verify_and_describe(net).ok()?;
        if !self.card.complete() {
            return None;
        }
        let rows: Vec<_> = self.card.rows.values().collect();
        let c = chunked::decode_strings(&rows, net).ok()?;
        let required = needed(&c);
        let keys = self.assign(&c, &required);
        let mut missing = required.iter().copied().filter(|s| {
            !keys.contains_key(s) && !self.lines.contains_key(s) && self.record_of(&c, *s).is_none()
        });
        let seat = missing.next()?;
        if missing.next().is_some() {
            return None;
        }
        let n = usize::from(seat);
        let seats = c.card_seats();
        let path = card::path_text(seats.paths.get(n)?);
        let declared = seats
            .fingerprints
            .get(n)
            .copied()
            .flatten()
            .is_some_and(|f| f.as_bytes() != &[0; 4]);
        let check_first = if declared || !self.checks.is_empty() {
            ""
        } else {
            refugium_words::restore::OWN_KEY_CHECK_FIRST
        };
        Some(refugium_words::restore::own_key_help(
            seat,
            path,
            check_first,
        ))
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
            .filter(|s| {
                !out.contains_key(s)
                    && !self.lines.contains_key(s)
                    && self.record_of(c, *s).is_none()
            })
            .collect();
        if let ([g], [seat]) = (loose.as_slice(), free.as_slice()) {
            out.insert(*seat, g);
        }
        out
    }
}
