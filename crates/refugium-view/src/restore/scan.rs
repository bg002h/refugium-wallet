//! Intake for a keyboard scanner and the per-recipient public kit file.
//! Grouping a part is independent of Check proving its seat belongs to the wallet.
use super::birth::{BirthCode, BirthError};
use super::*;
use miniscript::bitcoin::bip32::{DerivationPath, Fingerprint, Xpub};
use mk_codec::string_layer::{StringLayerHeader, decode_string};
use mr_codec::{card, chunked, plates, seatkey};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

mod codes;

/// Maximum bytes accepted in a single scan batch or public kit file.
pub const MAX_SCAN_BYTES: usize = 256 * 1024;
const MAX_RECORDS: usize = 2048;

#[derive(Default)]
struct Parts {
    count: u8,
    rows: BTreeMap<u8, String>,
}

impl Parts {
    fn put(&mut self, count: u8, index: u8, text: String) -> Result<bool, &'static str> {
        if !self.rows.is_empty() && self.count != count {
            return Err(refugium_words::restore::CONFLICTING_PART_COUNTS_CHECK_THAT_THESE);
        }
        if let Some(old) = self.rows.get(&index) {
            return if old == &text {
                Ok(false)
            } else {
                Err(refugium_words::restore::TWO_DIFFERENT_RECORDS_CLAIM_THE_SAME)
            };
        }
        self.count = count;
        self.rows.insert(index, text);
        Ok(true)
    }

    fn complete(&self) -> bool {
        self.count > 0 && self.rows.len() == usize::from(self.count)
    }
}

#[derive(Default)]
struct Kit {
    /// A version refusal met while adding (see `note_unread`).
    unread: Option<String>,
    last_label: String,
    card_id: Option<u32>,
    card: Parts,
    /// The fields held every part of the card before the scan added a line.
    typed_card: bool,
    digest: Option<String>,
    keys: BTreeMap<String, KeyParts>,
    lines: BTreeMap<u8, String>,
    /// Keys from a signing device, in the order entered: the seat (the
    /// `@<i>=` in front, else the one the card names) and the line as entered.
    records: Vec<(Option<u8>, String)>,
    /// The key of the last line added, when that line is a key from a signing
    /// device without a seat label: its label gets the seat the card names.
    unnamed: Option<Xpub>,
    checks: BTreeMap<u32, seatcheck::SeatCheckArg>,
    /// MOH code 1 as scanned, kept whole (the session's chain is `chain`).
    birth: Option<String>,
    /// This scan read a code 1, the one held before or another.
    read_birth: bool,
    chain: &'static str,
}

/// What a scanned record's refusal says: a fixed text (borrowed), or the
/// codec's own sentence for a version it does not read (owned).
type Said = Cow<'static, str>;

/// mk-codec's sentence when `e` is a version refusal, else `other`.
fn unread_key(e: &mk_codec::Error, other: &'static str) -> Said {
    mr_codec::error::mk_version_text(e).map_or(other.into(), Cow::Owned)
}

#[derive(Default)]
struct KeyParts {
    typed_complete: bool,
    seat: Option<u8>,
    parts: Parts,
}

fn compatible_ids(a: &str, b: &str) -> bool {
    a.starts_with(b) || b.starts_with(a)
}

impl Kit {
    fn record_count(&self) -> usize {
        self.card.rows.len()
            + self.lines.len()
            + self.records.len()
            + self.checks.len()
            + self
                .keys
                .values()
                .map(|g| g.parts.rows.len())
                .sum::<usize>()
    }

    /// Keeps the codec's sentence of a version refusal: the only text made at
    /// run time that `add_card` and `add_key` return.
    fn note_unread(&mut self, said: &Said) {
        if let Cow::Owned(sentence) = said {
            self.unread = Some(sentence.clone());
        }
    }

    fn add_card(&mut self, line: &str) -> Result<bool, Said> {
        let text = mr_codec::codex32::strip_separators(line);
        // Validate the original case and checksum before folding case for duplicate scans.
        mr_codec::codex32::unwrap(&text)
            .map_err(|_| refugium_words::restore::UNREADABLE_REFUGIUM_PLATE_RESCAN_THE_MR1)?;
        let chunk = match chunked::read_chunk(&text) {
            Ok(c) => Some(c.header),
            // A version this release does not read is no single card.
            Err(e) => match mr_codec::error::version_text(&e) {
                Some(said) => return Err(said.into()),
                None => None,
            },
        };
        let id = chunk.as_ref().map(|c| c.set_id);
        if !self.card.rows.is_empty() && self.card_id != id {
            return Err(refugium_words::restore::THIS_REFUGIUM_PLATE_BELONGS_TO_A.into());
        }
        let (count, index) = chunk.map_or((1, 0), |c| (c.count, c.index));
        self.card_id = id;
        self.last_label = refugium_words::restore::wallet_card_part_of_2(index + 1, count);
        Ok(self.card.put(count, index, text.to_ascii_lowercase())?)
    }

    fn add_key(&mut self, line: &str, binding: Option<u8>) -> Result<bool, Said> {
        let clean: String = line
            .chars()
            .filter(|c| !c.is_ascii_whitespace() && !matches!(c, '-' | ','))
            .collect();
        // No version sentence here: `decode_string` checks the checksum only;
        // mk-codec reads the version from the header, below.
        let decoded = decode_string(&clean)
            .map_err(|_| refugium_words::restore::UNREADABLE_KEY_PART_RESCAN_THE_MK1)?;
        if decoded.corrections_applied != 0 {
            return Err(refugium_words::restore::KEY_PART_HAS_A_TRANSCRIPTION_ERROR.into());
        }
        let text = clean.to_ascii_lowercase();
        let (key, count, index) = match StringLayerHeader::from_5bit_symbols(decoded.data())
            .map_err(|e| unread_key(&e, refugium_words::restore::UNRECOGNIZED_KEY_PART_HEADER))?
            .0
        {
            StringLayerHeader::SingleString { .. } => (text.clone(), 1, 0),
            StringLayerHeader::Chunked {
                chunk_set_id,
                total_chunks,
                chunk_index,
                ..
            } => (format!("{chunk_set_id:05x}"), total_chunks, chunk_index),
            _ => return Err(refugium_words::restore::UNSUPPORTED_KEY_PART_FORMAT.into()),
        };
        self.last_label = if count == 1 {
            refugium_words::restore::KEY_PLATE.to_owned()
        } else {
            refugium_words::restore::key_group_part_of(index + 1, &key, count)
        };
        let group = self.keys.entry(key).or_default();
        if binding.is_some() && group.seat.is_some() && binding != group.seat {
            return Err(refugium_words::restore::CONFLICTING_SEAT_LABELS_ON_THE_SAME.into());
        }
        let bound = group.seat.is_none() && binding.is_some();
        group.seat = group.seat.or(binding);
        Ok(group.parts.put(count, index, text)? || bound)
    }

    fn add_birth(&mut self, line: &str) -> Result<bool, String> {
        // The session's chain is known to a scan; a read of the fields alone has none.
        let chain = if self.chain.is_empty() {
            line.strip_prefix("wallet birth: ")
                .and_then(|r| r.split(' ').next())
                .unwrap_or_default()
        } else {
            self.chain
        };
        match BirthCode::parse(line, chain) {
            Ok(_) => {}
            Err(BirthError::OtherChain(other)) => {
                return Err(refugium_words::restore::that_code_is_for_a_wallet(
                    refugium_node::node::chain_text(self.chain),
                    refugium_node::node::chain_text(&other),
                ));
            }
            Err(BirthError::Unreadable) => {
                return Err(refugium_words::restore::UNREADABLE_BIRTH_LINE.into());
            }
        }
        self.last_label = refugium_words::restore::WALLET_BIRTH_2.into();
        self.read_birth = true;
        // A later code 1 replaces the earlier one, silently (Brian 2026-12-14).
        if self.birth.as_deref() == Some(line) {
            return Ok(false);
        }
        self.birth = Some(line.to_owned());
        Ok(true)
    }

    /// A key from a signing device: `body` is `line` without its seat label.
    fn add_device(&mut self, line: &str, body: &str) -> Result<bool, String> {
        let refused = |why: String| refugium_words::restore::device_key_refusal_line(why);
        if let Some(why) = device_reason(body) {
            return Err(refused(why));
        }
        let key = plates::parse_record(1, body).map_err(|e| refused(e.to_string()))?;
        let seat = if body == line {
            None
        } else {
            let seat = line[1..line.len() - body.len() - 1]
                .parse()
                .map_err(|_| refugium_words::restore::INVALID_KEY_PLATE_SEAT_LABEL)?;
            Some(seat)
        };
        self.last_label = seat.map_or_else(
            || refugium_words::restore::PUBLIC_KEY.to_owned(),
            refugium_words::restore::public_key_seat,
        );
        if seat.is_none() {
            self.unnamed = Some(key.xpub);
        }
        // A corrected origin can carry an explicit zero fingerprint. Keep
        // any previous seat mark and recheck the replacement against the
        // card in verify_and_describe before committing the scan. With no card
        // yet to ask, a zero fingerprint takes no known one's place.
        let known = key.fingerprint.is_some_and(|f| f.as_bytes() != &[0; 4]);
        let may_correct = known || self.card.complete();
        for (marked, text) in &mut self.records {
            if may_correct
                && let Some(old) = record(text)
                && old.xpub == key.xpub
                && old.path == key.path
                && old.fingerprint != key.fingerprint
                && !matches!((*marked, seat), (Some(a), Some(b)) if a != b)
            {
                *marked = marked.or(seat);
                *text = match *marked {
                    Some(i) => format!("@{i}={}", joined_record(body)),
                    None => joined_record(body),
                };
                return Ok(true);
            }
        }
        // One key, one entry: already there as a record, a `seat key:` line or
        // a whole `mk1` plate.
        let is_record = self
            .records
            .iter()
            .any(|(_, t)| record(t).is_some_and(|r| same_key(&r.xpub, &key.xpub)));
        let is_line = self
            .lines
            .values()
            .filter_map(|l| seatkey::parse(l).ok())
            .any(|l| same_key(&l[0].xpub, &key.xpub));
        let is_plate = self.keys.values().filter(|g| g.parts.complete()).any(|g| {
            let rows: Vec<_> = g.parts.rows.values().map(String::as_str).collect();
            plates::read_key(1, &rows).is_ok_and(|plate| same_key(&plate.xpub, &key.xpub))
        });
        if is_record || is_line || is_plate {
            // The new mark proves nothing about an already-entered key. Use
            // the ordinary unmarked lookup against the retained records.
            self.last_label = refugium_words::restore::PUBLIC_KEY.to_owned();
            self.unnamed = Some(key.xpub);
            return Ok(false);
        }
        self.records.push((seat, joined_record(line)));
        Ok(true)
    }

    /// A `seat key:` line or an `mk1` plate takes the place of the record of
    /// its key.
    fn drop_record(&mut self, xpub: &Xpub) {
        self.records
            .retain(|(_, t)| record(t).is_none_or(|r| !same_key(&r.xpub, xpub)));
    }

    fn add(&mut self, line: &str) -> Result<bool, String> {
        self.unnamed = None;
        let body = after_seat_label(line).unwrap_or(line);
        if device_shape(body) {
            return self.add_device(line, body);
        }
        if line.starts_with("wallet birth:") {
            return self.add_birth(line);
        }
        self.add_record(line).map_err(Cow::into_owned)
    }

    fn add_record(&mut self, line: &str) -> Result<bool, Said> {
        if let Some(d) = line
            .strip_prefix("card digest:")
            .map(str::trim)
            .or_else(|| (line.len() == 16).then_some(line))
        {
            if d.len() != 16 || !d.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(refugium_words::restore::UNREADABLE_CARD_DIGEST.into());
            }
            self.last_label = refugium_words::restore::CARD_DIGEST.into();
            let d = d.to_ascii_lowercase();
            if let Some(old) = &self.digest {
                return if old == &d {
                    Ok(false)
                } else {
                    Err(refugium_words::restore::THIS_DIGEST_CONFLICTS_WITH_THE_CARD.into())
                };
            }
            self.digest = Some(d);
            return Ok(true);
        }
        if let Some(raw) = line.strip_prefix("--seat-check ").or_else(|| {
            line.as_bytes()
                .windows(4)
                .any(|w| w.eq_ignore_ascii_case(b"=sc:"))
                .then_some(line)
        }) {
            let arg = seatcheck::parse(raw)
                .map_err(|_| refugium_words::restore::UNREADABLE_MINT_ISSUED_SEAT_CHECK)?;
            if arg.former {
                return Err(refugium_words::restore::FORMER_FORMAT_SEAT_CHECK_RE_EXPORT.into());
            }
            if let Some(id) = arg.set_id.as_deref()
                && self
                    .checks
                    .values()
                    .filter_map(|c| c.set_id.as_deref())
                    .any(|other| !compatible_ids(other, id))
            {
                return Err(
                    refugium_words::restore::SEAT_CHECKS_NAME_DIFFERENT_REFUGIUM_SETS.into(),
                );
            }
            self.last_label = refugium_words::restore::mint_issued_check_seat(arg.seat);
            if let Some(old) = self.checks.get_mut(&arg.seat) {
                if old.check != arg.check {
                    return Err(refugium_words::restore::CONFLICTING_CHECK_FOR_THE_SAME_SEAT.into());
                }
                if old.set_id.as_ref().map_or(0, String::len)
                    < arg.set_id.as_ref().map_or(0, String::len)
                {
                    *old = arg;
                    return Ok(true);
                }
                return Ok(false);
            }
            self.checks.insert(arg.seat, arg);
            return Ok(true);
        }
        if line.starts_with(seatkey::PREFIX) {
            let parsed = seatkey::parse(line)
                .map_err(|_| refugium_words::restore::UNREADABLE_PUBLIC_SEAT_KEY_LINE)?;
            let first = parsed
                .first()
                .ok_or(refugium_words::restore::UNREADABLE_PUBLIC_SEAT_KEY_LINE)?;
            let network = miniscript::bitcoin::NetworkKind::from(session_network().to_bitcoin());
            if first.xpub.network != network {
                return Err(refugium_words::restore::unreadable_seat_key_line(
                    refugium_words::restore::DEVICE_KEY_MAIN_NETWORK,
                )
                .into());
            }
            let seat = first.seat;
            self.last_label = refugium_words::restore::public_key_seat(seat);
            if let Some(old) = self.lines.get(&seat) {
                return if old == line {
                    Ok(false)
                } else {
                    Err(refugium_words::restore::CONFLICTING_PUBLIC_KEY_LINES_FOR_THE.into())
                };
            }
            self.drop_record(&first.xpub);
            self.lines.insert(seat, line.to_owned());
            return Ok(true);
        }
        if line.get(..3).is_some_and(|s| s.eq_ignore_ascii_case("mr1")) {
            return self
                .add_card(line)
                .inspect_err(|said| self.note_unread(said));
        }
        let (binding, line) = if let Some(body) = after_seat_label(line) {
            let seat = line[1..line.len() - body.len() - 1]
                .parse()
                .map_err(|_| refugium_words::restore::INVALID_KEY_PLATE_SEAT_LABEL)?;
            (Some(seat), body)
        } else {
            (None, line)
        };
        if begins_mk1(line) {
            // A manually entered key plate may already hold several mk1 strings.
            let pieces: Vec<_> = line.split_ascii_whitespace().collect();
            let records = plates::join_mk1_groups(&pieces);
            let mut changed = false;
            for s in records {
                changed |= self
                    .add_key(&s, binding)
                    .inspect_err(|said| self.note_unread(said))?;
            }
            return Ok(changed);
        }
        Err(refugium_words::restore::UNRECOGNIZED_PUBLIC_RECORD_SCAN_AN_MR1.into())
    }

    fn from_fields(m: &RestoreModel) -> Result<Self, String> {
        if m.first_refusal().is_some() {
            return Err(refugium_words::restore::CORRECT_THE_REFUSED_MANUAL_INPUT_BEFORE.into());
        }
        let mut kit = Self {
            birth: m.birth_line.clone(),
            ..Self::default()
        };
        let raw = m
            .card_values()
            .into_iter()
            .chain(m.digest_value())
            .chain(
                m.plates
                    .iter()
                    .map(|e| field_guard::value(e.text.text()))
                    .filter(|s| !s.is_empty()),
            )
            .chain(m.seat_check_values().into_iter().map(|v| check_text(&v)));
        for line in raw {
            // A typed entry of a version this release does not read is named.
            if kit.add(&line).is_err() {
                return Err(kit.unread.take().map_or_else(
                    || refugium_words::restore::AN_EXISTING_MANUAL_ENTRY_COULD_NOT.into(),
                    |said| refugium_words::restore::an_existing_manual_entry_is_not_read(&said),
                ));
            }
        }
        kit.typed_card = kit.card.complete();
        for key in kit.keys.values_mut() {
            key.typed_complete = key.parts.complete();
        }
        Ok(kit)
    }

    fn verify_and_describe(&mut self, net: mr_codec::Network) -> Result<String, String> {
        let card = if self.card.complete() {
            let rows: Vec<_> = self.card.rows.values().collect();
            Some(chunked::decode_strings(&rows, net).map_err(|e| {
                match mr_codec::error::version_text(&e) {
                    // A complete typed card: named as a typed entry is.
                    Some(said) if self.typed_card => {
                        refugium_words::restore::an_existing_manual_entry_is_not_read(&said)
                    }
                    Some(said) => said,
                    None => {
                        refugium_words::restore::THE_COMPLETED_REFUGIUM_PLATE_IS_INVALID.to_owned()
                    }
                }
            })?)
        } else {
            None
        };
        if let Some(c) = &card {
            if self
                .digest
                .as_ref()
                .is_some_and(|d| d != &c.digest().to_hex())
            {
                return Err(refugium_words::restore::THE_CARD_AND_SUPPLIED_DIGEST_DIFFER.into());
            }
            let id = c.set_id().to_hex();
            if self.checks.values().any(|k| {
                k.set_id.as_deref().is_some_and(|s| !id.starts_with(s))
                    || k.seat as usize >= c.card_seats().paths.len()
            }) {
                return Err(refugium_words::restore::A_SEAT_CHECK_BELONGS_TO_ANOTHER.into());
            }
        }
        let mut covered = BTreeMap::new();
        let mut cover = |seat: u8, key: &Xpub| -> Result<(), String> {
            if let Some(previous) = covered.insert(seat, *key)
                && mr_codec::render::seat_key(&previous) != mr_codec::render::seat_key(key)
            {
                return Err(refugium_words::restore::conflicting_public_keys_for_seat(
                    seat,
                ));
            }
            Ok(())
        };
        for (seat, text) in &self.lines {
            let lines =
                seatkey::parse(text).map_err(|_| refugium_words::restore::UNREADABLE_SEAT_KEY)?;
            let line = &lines[0];
            if let Some(c) = &card
                && !seat_fits(c, *seat, &line.path, line.fingerprint, &line.xpub)
            {
                return Err(refugium_words::restore::the_seat_key_line_does_not(seat));
            }
            cover(*seat, &line.xpub)?;
        }
        for (seat, text) in &mut self.records {
            let Some(key) = record(text) else { continue };
            if let Some(c) = &card {
                // A seat already set by a mark must be one the key fits.
                let marked = *seat;
                let seats: Vec<u8> = (0..c.card_seats().paths.len())
                    .filter_map(|i| u8::try_from(i).ok())
                    .filter(|&i| {
                        marked.is_none_or(|j| i == j)
                            && seat_fits(c, i, &key.path, key.fingerprint, &key.xpub)
                    })
                    .collect();
                *seat = matching_seat(marked, &seats)?;
            }
            if let Some(i) = *seat {
                cover(i, &key.xpub)?;
            }
        }
        let mut plated = Vec::new();
        // Each complete plate that Check will be given, as it was read, and its group.
        let mut read = Vec::new();
        let mut groups = Vec::new();
        // The plates of another network that are set aside.
        let mut aliases = Vec::new();
        let network = miniscript::bitcoin::NetworkKind::from(net.to_bitcoin());
        for (id, k) in &mut self.keys {
            if !k.parts.complete() {
                continue;
            }
            let rows: Vec<_> = k.parts.rows.values().map(String::as_str).collect();
            let key = plates::read_key(read.len() + 1, &rows).map_err(|e| match e {
                mr_codec::Error::KeyUnread { text, .. } if k.typed_complete => {
                    refugium_words::restore::an_existing_manual_entry_is_not_read(&text)
                }
                // The codec's sentence alone for keys completed by this scan: the position is
                // this reader's own.
                mr_codec::Error::KeyUnread { text, .. } => text,
                _ => refugium_words::restore::THESE_PARTS_DO_NOT_FORM_A.to_owned(),
            })?;
            plated.push(key.xpub);
            if let Some(c) = &card {
                let seats: Vec<_> = (0..c.card_seats().paths.len())
                    .filter_map(|i| u8::try_from(i).ok())
                    .filter(|&i| {
                        k.seat.is_none_or(|j| i == j)
                            && seat_fits(c, i, &key.path, key.fingerprint, &key.xpub)
                    })
                    .collect();
                if seats.is_empty() {
                    return Err(refugium_words::restore::THIS_KEY_PLATE_FITS_NO_SEAT.into());
                }
                if let [seat] = seats.as_slice() {
                    cover(*seat, &key.xpub)?;
                    // Check sets aside a plate of another network. Keep
                    // the device record or the `seat key:` line only when it
                    // independently fits this seat and names the same key and
                    // chain code.
                    let same = |xpub: &Xpub| {
                        xpub.network == network
                            && mr_codec::render::seat_key(xpub)
                                == mr_codec::render::seat_key(&key.xpub)
                    };
                    if key.xpub.network != network
                        && (self.records.iter().any(|(i, text)| {
                            *i == Some(*seat)
                                && record(text).is_some_and(|r| {
                                    r.fingerprint == key.fingerprint && same(&r.xpub)
                                })
                        }) || self
                            .lines
                            .get(seat)
                            .and_then(|l| seatkey::parse(l).ok())
                            .is_some_and(|l| same(&l[0].xpub)))
                    {
                        aliases.push(id.clone());
                        // Not in `read`: Check never sees a plate that is set aside, so what it
                        // names must not decide here either.
                        continue;
                    }
                    // The physical plate and the holder's printed seat line may
                    // describe the same key. Send one bound key through Check.
                    if self.lines.remove(seat).is_some() {
                        k.seat = Some(*seat);
                    }
                }
            } else if let Some(seat) = k.seat {
                cover(seat, &key.xpub)?;
            }
            read.push(key);
            groups.push(id.clone());
        }
        let mut of = ties::OfPlates::default();
        if let Some(c) = &card {
            let used: BTreeSet<u8> = (0..c.shape_count())
                .filter_map(|i| c.shape(i).ok())
                .flat_map(|s| s.seats())
                .collect();
            let mut keys = c.card_seats().xpubs.clone();
            for (i, xpub) in &covered {
                keys[usize::from(*i)] = Some(*xpub);
            }
            // Which wallet the plates name can be compared only when every key is there.
            of = ties::once_complete(c, net, &keys, &read).unwrap_or_default();
            if of.said == ties::PlateTies::Wrong {
                return Err(refugium_words::restore::KEY_PLATES_NOT_OF_ONE.into());
            }
            let unused: BTreeSet<_> = (0..keys.len())
                .map(|i| i as u8)
                .filter(|i| !used.contains(i))
                .collect();
            if let Some(values) =
                mr_codec::render::seat_checks_used(c.set_id().as_bytes(), &keys, &unused)
            {
                for (&seat, check) in &self.checks {
                    if !unused.contains(&(seat as u8)) && check.check != values[seat as usize] {
                        return Err(refugium_words::restore::the_original_mint_check_for_seat(
                            seat,
                        ));
                    }
                }
            }
        }
        for id in aliases {
            self.keys.remove(&id);
        }
        for xpub in &plated {
            self.drop_record(xpub);
        }
        // The card names the seat of a key entered without one.
        if let Some(xpub) = self.unnamed
            && let Some(seat) = self
                .records
                .iter()
                .find_map(|(seat, t)| seat.filter(|_| record(t).is_some_and(|r| r.xpub == xpub)))
        {
            self.last_label = refugium_words::restore::public_key_seat(seat);
        }
        let mut text = self.progress(net).text;
        if of.said == ties::PlateTies::NoWallet {
            text.push(' ');
            text.push_str(refugium_words::restore::KEY_PLATES_NAME_NO_WALLET);
        }
        // Step 3 lists the groups in this order, before every other key.
        for id in of.strays.iter().filter_map(|k| groups.get(k - 1)) {
            if let Some(at) = self.keys.keys().position(|k| k == id) {
                text.push(' ');
                text.push_str(&refugium_words::restore::key_plate_of_another_wallet(
                    at + 1,
                ));
            }
        }
        Ok(text)
    }

    fn commit(self, m: &mut RestoreModel) {
        let card = self.card.rows.into_values().collect::<Vec<_>>().join("\n");
        let mut keys: Vec<_> = self
            .keys
            .into_values()
            .map(|k| {
                let mut s = k.seat.map(|i| format!("@{i}=")).unwrap_or_default();
                s.push_str(&k.parts.rows.into_values().collect::<Vec<_>>().join(" "));
                s
            })
            .collect();
        keys.extend(self.lines.into_values());
        keys.extend(self.records.into_iter().map(|(_, text)| text));
        let entries = |rows: Vec<String>| {
            rows.into_iter()
                .map(|s| {
                    let mut e = Entry::default();
                    e.text.edit(&s);
                    e
                })
                .collect()
        };
        m.edit_with(move |m| {
            if m.card.text() != card {
                m.kit_notes = None;
                m.roles_known = false;
                m.card.edit(&card);
            }
            m.digest.edit(&self.digest.unwrap_or_default());
            if m.birth_line != self.birth {
                m.earlier_birth_line = None;
            }
            m.birth_line = self.birth;
            // A code 1 held from before does not come along to another card.
            m.keep_code_1_with_its_card();
            m.bring_back(m.birth_line.clone());
            m.keep_code_1_with_its_card();
            m.plates = entries(keys);
            m.seat_checks = entries(self.checks.values().map(check_text).collect());
            false
        });
    }
}

/// The lines the scan reads, trimmed, the empty ones left out. A key record
/// cut after its `]` by a line break is one line: brackets alone, then a key
/// alone on the next line, with no empty line between.
fn scan_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut gap = false;
    // A CR LF is one line break, not an empty line.
    for line in text
        .replace("\r\n", "\n")
        .split(['\r', '\n'])
        .map(str::trim)
    {
        if line.is_empty() {
            gap = true;
            continue;
        }
        let key_alone = device_shape(line) && !line.starts_with('[');
        match lines.last_mut() {
            Some(last) if !gap && key_alone && origin_alone(last) => last.push_str(line),
            _ => lines.push(line.to_owned()),
        }
        gap = false;
    }
    lines
}

/// Whether `line` is a key record's brackets with no key after them.
fn origin_alone(line: &str) -> bool {
    let body = after_seat_label(line).unwrap_or(line);
    body.starts_with('[') && body.find(']') == Some(body.len() - 1)
}

/// Whether two public keys are one key, on one network: a device can write another parent
/// fingerprint beside it than a plate holds.
fn same_key(a: &Xpub, b: &Xpub) -> bool {
    a.network == b.network && mr_codec::render::seat_key(a) == mr_codec::render::seat_key(b)
}

/// A kept record's key, its seat label left out.
fn record(text: &str) -> Option<plates::KeyInput> {
    plates::parse_record(1, after_seat_label(text).unwrap_or(text)).ok()
}

fn check_text(arg: &seatcheck::SeatCheckArg) -> String {
    let id = arg
        .set_id
        .as_ref()
        .map(|s| format!("{s}:"))
        .unwrap_or_default();
    format!("{id}@{}={}", arg.seat, arg.check)
}

// The candidate list is already restricted to the marked seat, if any.
fn matching_seat(marked: Option<u8>, seats: &[u8]) -> Result<Option<u8>, String> {
    if seats.is_empty() {
        return Err(marked.map_or_else(
            || refugium_words::restore::DEVICE_KEY_FITS_NO_SEAT.to_owned(),
            refugium_words::restore::device_key_does_not_fit_seat,
        ));
    }
    Ok(match seats {
        [one] => Some(*one),
        // Old cards can share paths. Such a key claims no particular seat.
        _ => None,
    })
}

fn fingerprint_fits(actual: Option<Fingerprint>, expected: Option<Fingerprint>) -> bool {
    match (actual, expected) {
        (Some(a), Some(e)) => e.as_bytes() == &[0; 4] || e == a,
        _ => true,
    }
}

fn seat_fits(
    c: &card::Card,
    i: u8,
    path: &DerivationPath,
    fp: Option<Fingerprint>,
    key: &Xpub,
) -> bool {
    let seats = c.card_seats();
    let n = usize::from(i);
    let Some(origin) = seats.paths.get(n) else {
        return false;
    };
    if card::path_text(origin) != plates::show_path(path) {
        return false;
    }
    if !fingerprint_fits(fp, seats.fingerprints[n]) {
        return false;
    }
    seats.xpubs[n]
        .as_ref()
        .is_none_or(|k| k.public_key == key.public_key && k.chain_code == key.chain_code)
}

impl RestoreModel {
    /// Merge a scanner record or per-recipient public kit into Restore atomically.
    /// Status never includes supplied record text. Check remains the authority for verification.
    pub fn scan_public_records(&mut self, node: &Node, text: &str) -> Result<String, String> {
        let gate = self.inputs_gate(node);
        if !gate.enabled {
            return Err(gate
                .reason
                .unwrap_or_else(|| refugium_words::restore::RESTORE_INPUTS_ARE_BUSY.into()));
        }
        if text.len() > MAX_SCAN_BYTES {
            return Err(refugium_words::restore::PUBLIC_KIT_IS_TOO_LARGE.into());
        }
        match field_guard::check(text) {
            Ok(()) => {}
            Err(field_guard::Refused::Seed) => {
                return Err(refugium_words::restore::PRIVATE_SEED_INPUT_REFUSED_USE_THE.into());
            }
            // RS-04 alone.
            Err(r @ field_guard::Refused::PrivateKey) => return Err(r.text().into()),
        }
        let mut kit = Kit::from_fields(self)?;
        kit.chain = node.network().chain();
        let mut accepted = 0;
        let mut repeats = 0;
        for line in &scan_lines(text) {
            if line.starts_with("# Refugium public kit v") && line != "# Refugium public kit v1" {
                return Err(refugium_words::restore::UNSUPPORTED_PUBLIC_KIT_VERSION.into());
            }
            if line.starts_with("# ") {
                continue;
            }
            if line.len() > 4096 || accepted + repeats >= MAX_RECORDS {
                return Err(refugium_words::restore::TOO_MANY_RECORDS_OR_AN_OVERSIZED.into());
            }
            if kit.add(line)? {
                accepted += 1;
            } else {
                repeats += 1;
            }
        }
        if accepted + repeats == 0 {
            return Err(refugium_words::restore::NO_PUBLIC_RECORDS_FOUND.into());
        }
        if kit.record_count() > MAX_RECORDS {
            return Err(refugium_words::restore::TOO_MANY_RECORDS_IN_THIS_RESTORE.into());
        }
        // The public card decoder needs mr's larger stack on all platforms.
        let network = session_network();
        let (kit, summary) = std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(move || {
                let result = kit.verify_and_describe(network);
                (kit, result)
            })
            .map_err(|_| refugium_words::restore::CANNOT_START_THE_PUBLIC_RECORD_READER)?
            .join()
            .map_err(|_| refugium_words::restore::THE_PUBLIC_RECORD_READER_STOPPED)?;
        let summary = summary?;
        let label = if accepted + repeats == 1 {
            format!("{}. ", kit.last_label)
        } else {
            String::new()
        };
        // A code 1 read by this scan is new, also when it is the one held: no card is its yet.
        if kit.read_birth {
            self.birth_card = None;
        }
        if accepted > 0 {
            kit.commit(self);
        } else {
            self.keep_code_1_with_its_card();
        }
        Ok(refugium_words::restore::added_already_entered(
            &label, accepted, repeats, &summary,
        ))
    }

    /// RS-01, for the scan panel: `None` while an entry of steps 2 to 4 is
    /// refused, else what [`Kit::own_key_help`] says.
    pub fn own_key_help(&self) -> Option<String> {
        if self.first_refusal().is_some() {
            return None;
        }
        let kit = Kit::from_fields(self).ok()?;
        let network = session_network();
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(move || kit.own_key_help(network))
            .ok()?
            .join()
            .ok()?
    }

    /// MOH K1 for a restored wallet: the "Wallet restore page" of exactly the codes read at R3,
    /// numbered as a created wallet's page is, code 1 from the wallet's state, else the read
    /// code 1, else its `unknown yet` form with `watch-<set id first 8>`; `None` until every
    /// code of the page is read and the check gave the set id.
    pub fn restored_page(&self, node: &Node) -> Option<state::RestoredPage> {
        let kit = Kit::from_fields(self).ok()?;
        let set_id = self.step5(node).set_id?;
        let chain = refugium_node::node::Network::session().chain();
        let name = self
            .birth_line
            .as_deref()
            .and_then(|l| BirthCode::parse(l, chain).ok())
            .map_or_else(|| run::wallet_name(&set_id), |b| b.name);
        let unknown = format!("wallet birth: {chain} unknown yet {name}");
        let network = session_network();
        let rows = std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(move || kit.page(network, &unknown))
            .ok()?
            .join()
            .ok()??;
        let mut codes: Vec<state::PageCode> = rows
            .into_iter()
            .map(|(number, total, label, string)| state::PageCode {
                number,
                total,
                label,
                string,
            })
            .collect();
        if let Some(code1) = self.wallet_state.as_ref().and_then(|w| w.code1())
            && let Some(first) = codes.first_mut()
        {
            first.string = code1;
        }
        Some(state::RestoredPage {
            codes,
            warning: state::RESTORED_WARNING,
        })
    }

    /// MOH R3 (RW-5b): whether the records in the fields are enough for the
    /// panel to check at once: the card, every key plate (or seat-key line) and
    /// the check of every seat the card leaves untied are read. Code 1 and the
    /// card digest never hold it back; whether the records agree is Check's.
    pub fn auto_check_due(&self) -> bool {
        if self.results.is_some() || self.first_refusal().is_some() {
            return false;
        }
        let Ok(kit) = Kit::from_fields(self) else {
            return false;
        };
        let network = session_network();
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(move || kit.progress(network).ready)
            .ok()
            .and_then(|h| h.join().ok())
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn a_shared_path_does_not_choose_the_first_seat() {
        assert_eq!(matching_seat(None, &[1, 3]), Ok(None));
        assert_eq!(matching_seat(None, &[3]), Ok(Some(3)));
        assert!(matching_seat(Some(1), &[]).is_err());
    }

    #[test]
    fn card_zero_fingerprint_is_unspecified() {
        let fp = Some(Fingerprint::from([1; 4]));
        assert!(fingerprint_fits(fp, Some(Fingerprint::from([0; 4]))));
        assert!(fingerprint_fits(fp, fp));
        assert!(!fingerprint_fits(fp, Some(Fingerprint::from([2; 4]))));
    }

    #[test]
    fn joined_records_count_toward_the_cumulative_limit() {
        let mut kit = Kit::default();
        kit.records.resize(MAX_RECORDS, (None, String::new()));
        assert_eq!(kit.record_count(), MAX_RECORDS);
        kit.records.push((Some(1), String::new()));
        assert!(kit.record_count() > MAX_RECORDS);
    }

    /// The same public key and chain code on two networks is two keys.
    #[test]
    fn restore_device_key_same_key_network() {
        // BIP-32 test vector 1, chain m.
        let main = Xpub::from_str("xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8").unwrap();
        let test = Xpub {
            network: miniscript::bitcoin::NetworkKind::Test,
            ..main
        };
        assert!(same_key(&main, &main));
        assert!(!same_key(&main, &test));
    }
}

#[test]
fn only_a_change_of_card_discards_kit_names() {
    let mut model = RestoreModel::new();
    model.card.edit("first");
    model.kit_notes = Some("first kit".to_owned());
    model.roles_known = true;
    for (card, keep) in [("first", true), ("second", false)] {
        let mut kit = Kit::default();
        kit.card.rows.insert(1, card.to_owned());
        kit.commit(&mut model);
        assert_eq!(model.kit_notes.as_deref(), keep.then_some("first kit"));
        assert_eq!(model.roles_known, keep);
    }
}
