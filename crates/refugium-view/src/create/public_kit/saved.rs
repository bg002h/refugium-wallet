//! Older finished setups can retain Mint's public key recipes in the saved
//! notes, even when no corresponding mk1 entries have been saved in Restore.
use super::{PublicKit, PublicKitRecord, append_seat_records};
use crate::create::{finish, kits};
use crate::restore::{HeldInputs, ties};
use std::collections::{BTreeMap, BTreeSet};

impl PublicKit {
    /// Reconstruct each named recipient's public kit from saved Mint output.
    /// Empty when the allocation or its binding to the saved card is unknown.
    pub fn from_saved(notes: &str, inputs: &HeldInputs) -> Vec<Self> {
        std::thread::scope(|scope| {
            std::thread::Builder::new()
                .stack_size(mr_codec::par::STACK_BYTES)
                .spawn_scoped(scope, || read_saved(notes, inputs))
                .ok()?
                .join()
                .ok()?
        })
        .unwrap_or_default()
    }
}

fn bound_plate(line: &str) -> Option<(usize, Vec<String>)> {
    let (seat, value) = line.trim().strip_prefix('@')?.split_once('=')?;
    let parts: Vec<_> = value.split_whitespace().map(str::to_owned).collect();
    (!parts.is_empty()
        && parts
            .iter()
            .all(|p| p.starts_with("mk1") && p.bytes().all(|b| b.is_ascii_alphanumeric())))
    .then_some((seat.parse().ok()?, parts))
}

/// The wallets that a recipe's flags name, rising: `--tie` and 8 hex, once or
/// more, or `--untied` alone, for none. Any other flag is refused.
fn named(flags: &str) -> Option<Vec<[u8; 4]>> {
    let mut words = flags.split_whitespace();
    let mut ties = BTreeSet::new();
    while let Some(flag) = words.next() {
        if flag == "--untied" {
            return (ties.is_empty() && words.next().is_none()).then(Vec::new);
        }
        let tie = words.next().filter(|_| flag == "--tie")?;
        if tie.len() != 8 || !tie.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        ties.insert(u32::from_str_radix(tie, 16).ok()?.to_be_bytes());
    }
    (!ties.is_empty()).then(|| ties.into_iter().collect())
}

/// Parse only the precise public recipe emitted by mr. Shell syntax, arbitrary
/// options and embedded commands never enter either the renderer or a process.
/// The seat, its key and the wallets that its plate names.
fn recipe(line: &str) -> Option<(usize, String, Vec<[u8; 4]>)> {
    let (seat, rest) = line
        .strip_prefix("kit mk1 plate for seat @")?
        .split_once(": `mk encode --xpub ")?;
    let seat = seat
        .split_once(" (typed @")
        .map_or(seat, |(s, _)| s)
        .parse::<u8>()
        .ok()?;
    let (command, owners) = rest.split_once("` (kit")?;
    if !owners.ends_with(')') {
        return None;
    }
    let (xpub, args) = command.split_once(' ')?;
    let (origin, rest) = args.split_once(" --origin-path \"")?;
    let fp = if origin == "--privacy-preserving" {
        "00000000"
    } else {
        origin.strip_prefix("--origin-fingerprint ")?
    };
    let (path, flags) = rest.split_once("\" ")?;
    let ties = named(flags)?;
    let origin = if path == "m" {
        fp.to_owned()
    } else {
        format!("{fp}/{}", path.strip_prefix("m/")?)
    };
    let record = format!("[{origin}]{xpub}");
    mr_codec::plates::parse_record(1, &record).ok()?;
    Some((usize::from(seat), record, ties))
}

fn read_saved(notes: &str, inputs: &HeldInputs) -> Option<Vec<PublicKit>> {
    let network = crate::restore::session_network();
    let card = mr_codec::chunked::decode_strings(&inputs.card, network).ok()?;
    let set = card.set_id().to_hex();
    let digest = card.digest().to_hex();
    if !digest.eq_ignore_ascii_case(&inputs.digest) {
        return None;
    }
    let lines: Vec<_> = notes.lines().map(str::to_owned).collect();
    let blocks = kits::kit_blocks(&lines);
    let mut headers = BTreeSet::new();
    let mut titles = Vec::new();
    for block in &blocks {
        let head = block.first()?;
        if !headers.insert(head) {
            return None;
        }
        let (token, _) = head.strip_prefix("kit ")?.split_once(" (")?;
        titles.push((token.to_owned(), token.to_owned()));
        if !block.iter().any(|l| l.trim() == format!("set id {set}"))
            || !block
                .iter()
                .any(|l| l.trim().starts_with(&format!("card digest {digest}:")))
        {
            return None;
        }
    }
    if blocks.is_empty() {
        return None;
    }
    let ctx = kits::KitContext {
        titles,
        seat_names: (0..=u8::MAX).map(|s| format!("seat @{s}")).collect(),
        seat_letters: Vec::new(),
    };
    let allocated = kits::read(&lines, &ctx).cards;
    if allocated.iter().any(|k| k.plain) {
        return None;
    }
    let mut plates = BTreeMap::new();
    for (seat, parts) in inputs.plates.iter().filter_map(|p| bound_plate(p)) {
        if plates
            .insert(seat, parts.clone())
            .is_some_and(|prev| prev != parts)
        {
            return None;
        }
    }
    // Each seat's key, the wallets its printed line names, and every plate as it was read.
    let mut records: BTreeMap<u8, String> = BTreeMap::new();
    let mut lines_name: BTreeMap<usize, Vec<[u8; 4]>> = BTreeMap::new();
    let mut read: Vec<String> = Vec::new();
    for (seat, parts) in &plates {
        records.insert((*seat).try_into().ok()?, ties::record_of(parts)?.0);
        read.push(parts.join(" "));
    }
    for line in lines
        .iter()
        .filter(|l| l.starts_with("kit mk1 plate for seat @"))
    {
        let (seat, record, names) = recipe(line)?;
        // One key a seat, and one form of its plate in every kit.
        let plate = ties::plate_of(&record, &names)?;
        let record = ties::record_of(&plate)?.0;
        if records
            .insert(seat.try_into().ok()?, record.clone())
            .is_some_and(|prev| prev != record)
            || lines_name
                .insert(seat, names.clone())
                .is_some_and(|prev| prev != names)
        {
            return None;
        }
        read.push(plate.join(" "));
    }
    // A key whose plate goes into no kit is in its own holder's `seat key:` line.
    let fps = mr_codec::app::seat::card_fingerprints(&card);
    for line in lines.iter().map(|l| l.trim()) {
        if !line.starts_with(mr_codec::seatkey::PREFIX) {
            continue;
        }
        let Ok(bound) = mr_codec::seatkey::as_record(line, None, false, Some(&fps)) else {
            continue;
        };
        if let Some((seat, record)) = bound.strip_prefix('@').and_then(|b| b.split_once('=')) {
            let record = ties::record_of(&ties::plate_of(record, &[])?)?.0;
            records.entry(seat.parse().ok()?).or_insert(record);
        }
    }
    // One call with every key: a printed line that names another wallet than these keys
    // make is no line of this card.
    for (seat, made) in ties::made_again(&inputs.card, network, &records, &read).ok()? {
        let seat = usize::from(seat);
        let plate = match lines_name.get(&seat) {
            Some(names) if names.is_empty() => ties::plate_of(&ties::record_of(&made)?.0, &[])?,
            Some(names) if *names != ties::record_of(&made)?.1 => return None,
            Some(_) => made,
            // Only its holder's own line gives this key: no kit has its plate.
            None if !plates.contains_key(&seat) => continue,
            None => made,
        };
        plates.insert(seat, plate);
    }
    let all_checks = finish::seat_checks(&lines, &set);
    allocated
        .into_iter()
        .map(|kit| {
            let file_title = kit.file_title();
            let mut records = Vec::new();
            let mut seats = BTreeSet::new();
            if kit.tiles.iter().any(|t| t.kind == kits::TileKind::Card) {
                records.push(PublicKitRecord {
                    label: refugium_words::create::REFUGIUM_CARD_DIGEST_2.into(),
                    seat: None,
                    value: format!("card digest: {digest}"),
                });
                parts(
                    &mut records,
                    refugium_words::create::REFUGIUM_CARD_2,
                    &inputs.card,
                    None,
                );
            }
            for seat in kit.key_seats {
                seats.insert(seat);
                parts(
                    &mut records,
                    &refugium_words::create::key_seat_2(seat),
                    plates.get(&seat)?,
                    Some(seat.try_into().ok()?),
                );
            }
            append_seat_records(&mut records, &kit.notes, &set, &mut seats, &all_checks)?;
            Some(PublicKit {
                file_title,
                title: kit.title,
                records,
            })
        })
        .collect()
}

fn parts(records: &mut Vec<PublicKitRecord>, label: &str, parts: &[String], seat: Option<u8>) {
    for (i, value) in parts.iter().enumerate() {
        records.push(PublicKitRecord {
            label: refugium_words::create::part_of_4(i + 1, parts.len(), label),
            seat,
            value: value.clone(),
        });
    }
}
