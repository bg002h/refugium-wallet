//! Intake for a keyboard scanner and the per-recipient public kit file.
//! Grouping a part is independent of Check proving its seat belongs to the wallet.
use super::birth::{BirthCode, BirthError};
use super::*;
use miniscript::bitcoin::bip32::{DerivationPath, Fingerprint, Xpub};
use mk_codec::string_layer::{StringLayerHeader, decode_string};
use mr_codec::{card, chunked, plates, seatkey};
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
            return Err("Conflicting part counts. Check that these are the same plate.");
        }
        if let Some(old) = self.rows.get(&index) {
            return if old == &text {
                Ok(false)
            } else {
                Err("Two different records claim the same part. Check the plate and part number.")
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
    last_label: String,
    card_id: Option<u32>,
    card: Parts,
    digest: Option<String>,
    keys: BTreeMap<String, KeyParts>,
    lines: BTreeMap<u8, String>,
    checks: BTreeMap<u32, seatcheck::SeatCheckArg>,
    /// MOH code 1 as scanned, kept whole (the session's chain is `chain`).
    birth: Option<String>,
    chain: &'static str,
}

#[derive(Default)]
struct KeyParts {
    seat: Option<u8>,
    parts: Parts,
}

fn compatible_ids(a: &str, b: &str) -> bool {
    a.starts_with(b) || b.starts_with(a)
}

impl Kit {
    fn add_card(&mut self, line: &str) -> Result<bool, &'static str> {
        let text = mr_codec::codex32::strip_separators(line);
        // Validate the original case and checksum before folding case for duplicate scans.
        mr_codec::codex32::unwrap(&text)
            .map_err(|_| "Unreadable Refugium plate. Rescan the mr1 record.")?;
        let chunk = chunked::read_chunk(&text).ok().map(|c| c.header);
        let id = chunk.as_ref().map(|c| c.set_id);
        if !self.card.rows.is_empty() && self.card_id != id {
            return Err("This Refugium plate belongs to a different group.");
        }
        let (count, index) = chunk.map_or((1, 0), |c| (c.count, c.index));
        self.card_id = id;
        self.last_label = format!("Wallet card, part {} of {count}", index + 1);
        self.card.put(count, index, text.to_ascii_lowercase())
    }

    fn add_key(&mut self, line: &str, binding: Option<u8>) -> Result<bool, &'static str> {
        let clean: String = line
            .chars()
            .filter(|c| !c.is_ascii_whitespace() && !matches!(c, '-' | ','))
            .collect();
        let decoded =
            decode_string(&clean).map_err(|_| "Unreadable key part. Rescan the mk1 record.")?;
        if decoded.corrections_applied != 0 {
            return Err("Key part has a transcription error. Rescan the original copy.");
        }
        let text = clean.to_ascii_lowercase();
        let (key, count, index) = match StringLayerHeader::from_5bit_symbols(decoded.data())
            .map_err(|_| "Unrecognized key part header.")?
            .0
        {
            StringLayerHeader::SingleString { .. } => (text.clone(), 1, 0),
            StringLayerHeader::Chunked {
                chunk_set_id,
                total_chunks,
                chunk_index,
                ..
            } => (format!("{chunk_set_id:05x}"), total_chunks, chunk_index),
            _ => return Err("Unsupported key part format."),
        };
        self.last_label = if count == 1 {
            "Key plate".to_owned()
        } else {
            format!("Key group {key} · part {} of {count}", index + 1)
        };
        let group = self.keys.entry(key).or_default();
        if binding.is_some() && group.seat.is_some() && binding != group.seat {
            return Err("Conflicting seat labels on the same key plate.");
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
                return Err(format!(
                    "That code is for a {other} wallet, and this Refugium runs on {}.",
                    self.chain
                ));
            }
            // Not a code 1 the parser reads: the generic refusal of an unknown line.
            Err(BirthError::Unreadable) => return self.add_record(line).map_err(str::to_owned),
        }
        self.last_label = "Wallet birth".into();
        // A later code 1 replaces the earlier one, silently (Brian 2026-12-14).
        if self.birth.as_deref() == Some(line) {
            return Ok(false);
        }
        self.birth = Some(line.to_owned());
        Ok(true)
    }

    fn add(&mut self, line: &str) -> Result<bool, String> {
        if line.starts_with("wallet birth:") {
            return self.add_birth(line);
        }
        self.add_record(line).map_err(str::to_owned)
    }

    fn add_record(&mut self, line: &str) -> Result<bool, &'static str> {
        if let Some(d) = line
            .strip_prefix("card digest:")
            .map(str::trim)
            .or_else(|| (line.len() == 16).then_some(line))
        {
            if d.len() != 16 || !d.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("Unreadable card digest.");
            }
            self.last_label = "Card digest".into();
            let d = d.to_ascii_lowercase();
            if let Some(old) = &self.digest {
                return if old == &d {
                    Ok(false)
                } else {
                    Err("This digest conflicts with the card digest already entered.")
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
            let arg = seatcheck::parse(raw).map_err(|_| "Unreadable mint-issued seat check.")?;
            if arg.former {
                return Err("Former-format seat check. Re-export the original mint notes.");
            }
            if let Some(id) = arg.set_id.as_deref()
                && self
                    .checks
                    .values()
                    .filter_map(|c| c.set_id.as_deref())
                    .any(|other| !compatible_ids(other, id))
            {
                return Err("Seat checks name different Refugium sets.");
            }
            self.last_label = format!("Mint-issued check · seat @{}", arg.seat);
            if let Some(old) = self.checks.get_mut(&arg.seat) {
                if old.check != arg.check {
                    return Err("Conflicting check for the same seat.");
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
            let seat = seatkey::parse(line)
                .ok()
                .and_then(|v| v.first().map(|v| v.seat))
                .ok_or("Unreadable public seat-key line.")?;
            self.last_label = format!("Public key · seat @{seat}");
            if let Some(old) = self.lines.get(&seat) {
                return if old == line {
                    Ok(false)
                } else {
                    Err("Conflicting public key lines for the same seat.")
                };
            }
            self.lines.insert(seat, line.to_owned());
            return Ok(true);
        }
        if line.get(..3).is_some_and(|s| s.eq_ignore_ascii_case("mr1")) {
            return self.add_card(line);
        }
        let (binding, line) = if let Some(body) = after_seat_label(line) {
            let seat = line[1..line.len() - body.len() - 1]
                .parse()
                .map_err(|_| "Invalid key plate seat label.")?;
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
                changed |= self.add_key(&s, binding)?;
            }
            return Ok(changed);
        }
        Err(
            "Unrecognized public record. Scan an mr1, mk1, card digest, public seat-key line or mint-issued seat check.",
        )
    }

    fn from_fields(m: &RestoreModel) -> Result<Self, String> {
        if m.first_refusal().is_some() {
            return Err("Correct the refused manual input before adding scans.".into());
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
            kit.add(&line).map_err(|_| "An existing manual entry could not be grouped. Correct that field before scanning.")?;
        }
        Ok(kit)
    }

    fn verify_and_describe(&mut self, net: mr_codec::Network) -> Result<String, String> {
        let card = if self.card.complete() {
            let rows: Vec<_> = self.card.rows.values().collect();
            Some(
                chunked::decode_strings(&rows, net)
                    .map_err(|_| "The completed Refugium plate is invalid for this network.")?,
            )
        } else {
            None
        };
        if let Some(c) = &card {
            if self
                .digest
                .as_ref()
                .is_some_and(|d| d != &c.digest().to_hex())
            {
                return Err("The card and supplied digest differ.".into());
            }
            let id = c.set_id().to_hex();
            if self.checks.values().any(|k| {
                k.set_id.as_deref().is_some_and(|s| !id.starts_with(s))
                    || k.seat as usize >= c.card_seats().paths.len()
            }) {
                return Err("A seat check belongs to another set or names an absent seat.".into());
            }
        }
        let stubs = card
            .as_ref()
            .map(plates::CardStubSet::of_card)
            .transpose()
            .map_err(|_| "Could not read the wallet policy.")?;
        let mut covered = BTreeMap::new();
        let mut cover = |seat: u8, key: &Xpub| -> Result<(), String> {
            if let Some(previous) = covered.insert(seat, *key)
                && mr_codec::render::seat_key(&previous) != mr_codec::render::seat_key(key)
            {
                return Err(format!("Conflicting public keys for seat @{seat}."));
            }
            Ok(())
        };
        for (seat, text) in &self.lines {
            let lines = seatkey::parse(text).map_err(|_| "Unreadable seat key.")?;
            let line = &lines[0];
            if let Some(c) = &card
                && !seat_fits(c, *seat, &line.path, line.fingerprint, &line.xpub)
            {
                return Err(format!(
                    "The seat-key line does not fit this card's seat @{seat}."
                ));
            }
            cover(*seat, &line.xpub)?;
        }
        for k in self.keys.values_mut() {
            if !k.parts.complete() {
                continue;
            }
            let rows: Vec<_> = k.parts.rows.values().map(String::as_str).collect();
            let key = plates::read_key(1, &rows)
                .map_err(|_| "These parts do not form a valid public key plate.")?;
            if let (Some(expected), plates::KeySource::Plate { stubs }) = (&stubs, &key.source)
                && !expected.matched_by(stubs)
            {
                return Err("This key plate belongs to a different wallet policy.".into());
            }
            if let Some(c) = &card {
                let seats: Vec<_> = (0..c.card_seats().paths.len())
                    .filter_map(|i| u8::try_from(i).ok())
                    .filter(|&i| {
                        k.seat.is_none_or(|j| i == j)
                            && seat_fits(c, i, &key.path, key.fingerprint, &key.xpub)
                    })
                    .collect();
                if seats.is_empty() {
                    return Err("This key plate fits no seat on the current card.".into());
                }
                if let [seat] = seats.as_slice() {
                    cover(*seat, &key.xpub)?;
                    // The physical plate and the holder's printed seat line may
                    // describe the same key. Send one bound key through Check.
                    if self.lines.remove(seat).is_some() {
                        k.seat = Some(*seat);
                    }
                }
            } else if let Some(seat) = k.seat {
                cover(seat, &key.xpub)?;
            }
        }
        if let Some(c) = &card {
            let used: BTreeSet<u8> = (0..c.shape_count())
                .filter_map(|i| c.shape(i).ok())
                .flat_map(|s| s.seats())
                .collect();
            let mut keys = c.card_seats().xpubs.clone();
            for (i, xpub) in &covered {
                keys[usize::from(*i)] = Some(*xpub);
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
                        return Err(format!(
                            "The original mint check for seat @{seat} differs from the collected keys."
                        ));
                    }
                }
            }
        }
        Ok(self.progress(net).text)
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
            m.birth_line = self.birth;
            m.plates = entries(keys);
            m.seat_checks = entries(self.checks.values().map(check_text).collect());
            false
        });
    }
}

fn check_text(arg: &seatcheck::SeatCheckArg) -> String {
    let id = arg
        .set_id
        .as_ref()
        .map(|s| format!("{s}:"))
        .unwrap_or_default();
    format!("{id}@{}={}", arg.seat, arg.check)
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
    if let (Some(actual), Some(want)) = (fp, seats.fingerprints[n])
        && want.as_bytes() != &[0; 4]
        && want != actual
    {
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
                .unwrap_or_else(|| "Restore inputs are busy.".into()));
        }
        if text.len() > MAX_SCAN_BYTES {
            return Err("Public kit is too large.".into());
        }
        if field_guard::check(text).is_err() {
            return Err("Private seed input refused. Use the offline sitting for seeds.".into());
        }
        let mut kit = Kit::from_fields(self)?;
        kit.chain = node.network().chain();
        let mut accepted = 0;
        let mut repeats = 0;
        for line in text
            .split(['\r', '\n'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if line.starts_with("# Refugium public kit v") && line != "# Refugium public kit v1" {
                return Err("Unsupported public kit version.".into());
            }
            if line.starts_with("# ") {
                continue;
            }
            if line.len() > 4096 || accepted + repeats >= MAX_RECORDS {
                return Err("Too many records or an oversized record.".into());
            }
            if kit.add(line)? {
                accepted += 1;
            } else {
                repeats += 1;
            }
        }
        if accepted + repeats == 0 {
            return Err("No public records found.".into());
        }
        let records = kit.card.rows.len()
            + kit.lines.len()
            + kit.checks.len()
            + kit.keys.values().map(|g| g.parts.rows.len()).sum::<usize>();
        if records > MAX_RECORDS {
            return Err("Too many records in this Restore.".into());
        }
        // The public card decoder needs mr's larger stack on all platforms.
        let network = session_network();
        let (kit, summary) = std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(move || {
                let result = kit.verify_and_describe(network);
                (kit, result)
            })
            .map_err(|_| "Cannot start the public record reader.")?
            .join()
            .map_err(|_| "The public record reader stopped.")?;
        let summary = summary?;
        let label = if accepted + repeats == 1 {
            format!("{}. ", kit.last_label)
        } else {
            String::new()
        };
        if accepted > 0 {
            kit.commit(self);
        }
        Ok(format!(
            "{label}{accepted} added · {repeats} already entered. {summary}"
        ))
    }

    /// MOH K1 for a restored wallet: the "Wallet restore page" of exactly the codes read at R3,
    /// numbered as a created wallet's page is, code 1 from the wallet's state, else the read
    /// code 1, else its `unknown yet` form with the Core wallet's name; `None` until every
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
