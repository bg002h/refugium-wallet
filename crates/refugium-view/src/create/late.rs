//! Create steps 6 and 7 (the Create 6-9 spec C9-4, C9-5): the engrave list, mr's closing
//! checklist and the plate spot-check, with their pure rules. The matching rules here
//! are the ones the plan's mutant vectors pin.

use std::fmt::Debug;

use super::finish::FinishSource;
use super::kits::{KitCard, TileKind};
use super::texts;

/// The label plate's row string (C9-20 item 6: `label` for the label plate).
pub const LABEL_STRING: &str = "label";

/// Where step 6 gets each seat's plate: the call `finish::held_inputs` makes to
/// `api::record_plates` (C9-4 item 2). Tests give a source that refuses.
pub trait PlateSource: Send + Sync + Debug {
    /// The plates of the card's keys: `@<s>=<plate>` per seat. `Err` is mr's refusal.
    fn plates(&self, card: &[String], keys: &[String]) -> Result<Vec<String>, String>;
}

/// The default source: `api::record_plates` on a thread with mr's stack need.
#[derive(Clone, Copy, Debug, Default)]
pub struct MrPlates;

impl PlateSource for MrPlates {
    fn plates(&self, card: &[String], keys: &[String]) -> Result<Vec<String>, String> {
        let (card, keys) = (card.to_vec(), keys.to_vec());
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(move || {
                mr_codec::api::record_plates(
                    card,
                    keys,
                    crate::restore::session_network(),
                    mr_codec::api::PlateUse::Cut,
                )
            })
            .map_err(|e| e.to_string())?
            .join()
            .map_err(|_| "record_plates did not finish".to_owned())?
            .map_err(|f| f.message)
    }
}

/// One row of step 6's list (C9-4 item 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngraveRow {
    /// The kit's place in the list.
    pub kit: usize,
    /// The row's string; [`LABEL_STRING`] for the label plate. Never holds a space.
    pub string: String,
    /// The row's title.
    pub title: String,
    /// The tile's kind (MR1 or MK1).
    pub kind: TileKind,
    /// The tile's mark: the card mark, or the seat's seed letter.
    pub mark: String,
    /// The label plate (its tick does not count towards done).
    pub label: bool,
    /// Every string of the row's card, in order (E6-3 item 5); one entry for a string row.
    pub strings: Vec<String>,
    /// The (0, 0) md1 card's row (not counted for Done, E6-4 item 6).
    pub md1: bool,
    /// The row's payload x, 1-based (E6-3 item 6); 0 for a row with no number.
    pub payload: usize,
    /// The number of payloads y; 0 for a row with no number.
    pub payload_count: usize,
    /// The card's kind word: `mr1`, `mk1` or `md1`; empty for the label plate.
    pub kind_word: &'static str,
    /// The card's handshake line (T-KE-20, T-KE-35); empty for the label plate.
    pub handshake: String,
    /// The title of each string of the card (step 7's block titles, E6-8 item 2); the same
    /// length as `strings`.
    pub string_titles: Vec<String>,
    /// The card's place in its payload, 1-based (E6-3 item 6); 0 for a row with no number.
    pub card_no: usize,
    /// The number of cards N of the row's payload; 0 for a row with no number.
    pub of: usize,
}

impl EngraveRow {
    /// The tick's accessible name: "<title>, Engraved" (T-CE-02).
    pub fn tick_name(&self) -> String {
        format!("{}, {}", self.title, super::texts::ENGRAVED)
    }
}

/// One kit's group of step 6's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngraveGroup {
    /// The kit card's built title.
    pub title: String,
    /// The kit's place in the list; `None` for a group that is no kit's.
    pub kit: Option<usize>,
    /// Its public plates, in tile order; the label plate last.
    pub rows: Vec<EngraveRow>,
}

/// Step 6's list for `cards` (E6-3 items 2 and 5, C9-4 item 2), one group per kit: each MR1 tile
/// is one card row holding the Minted card's strings and each MK1 tile one card row holding its
/// seat's plate strings (the seat's `@<s>=` dropped, the rest split at spaces); the cards are
/// numbered `card k of N`. `label_roots` holds the numbers of root label plates to list last in
/// the Creator's group (not numbered).
pub fn engrave_groups(
    src: &FinishSource,
    cards: &[KitCard],
    plates: &dyn PlateSource,
    label_roots: &[u32],
    md1: bool,
) -> Result<Vec<EngraveGroup>, String> {
    let held = plates.plates(&src.card, &src.keys)?;
    // E6-3 item 2: a kit card that still reads plain gives mr's panel (its own lines), and
    // step 6 is not done.
    if let Some(plain) = cards.iter().find(|c| c.plain) {
        return Err(plain.notes.join("\n"));
    }
    let seat_plate = |s: usize| -> Vec<String> {
        let head = format!("@{s}=");
        held.iter()
            .find_map(|p| p.strip_prefix(head.as_str()))
            .map(|rest| {
                rest.split(' ')
                    .filter(|x| !x.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut out = Vec::new();
    let creator = cards.iter().position(|c| c.role == "creator");
    for (kit, card) in cards.iter().enumerate() {
        let mut rows = Vec::new();
        let mut keys = card.key_seats.iter();
        for tile in &card.tiles {
            match tile.kind {
                TileKind::Seed => {}
                TileKind::Card => {
                    let n = src.card.len();
                    rows.push(EngraveRow {
                        kit,
                        string: src.card.first().cloned().unwrap_or_default(),
                        title: refugium_words::create::the_card(&card.title),
                        kind: TileKind::Card,
                        mark: tile.mark.clone(),
                        label: false,
                        md1: false,
                        payload: 0,
                        payload_count: 0,
                        kind_word: "mr1",
                        handshake: String::new(),
                        strings: src.card.clone(),
                        string_titles: (1..=n)
                            .map(|i| refugium_words::create::card_string_of(&card.title, i, n))
                            .collect(),
                        card_no: 0,
                        of: 0,
                    });
                }
                TileKind::Key => {
                    let Some(seat) = keys.next() else { continue };
                    let strings = seat_plate(*seat);
                    let m = strings.len();
                    rows.push(EngraveRow {
                        kit,
                        string: strings.first().cloned().unwrap_or_default(),
                        title: refugium_words::create::key_2(&card.title, &tile.mark),
                        kind: TileKind::Key,
                        mark: tile.mark.clone(),
                        label: false,
                        md1: false,
                        payload: 0,
                        payload_count: 0,
                        kind_word: "mk1",
                        handshake: String::new(),
                        string_titles: (1..=m)
                            .map(|j| {
                                refugium_words::create::key_string_of(&card.title, &tile.mark, j, m)
                            })
                            .collect(),
                        strings,
                        card_no: 0,
                        of: 0,
                    });
                }
            }
        }
        if creator == Some(kit) {
            for n in label_roots {
                let title = refugium_words::create::root_s_label_plate(&card.title, n);
                rows.push(EngraveRow {
                    kit,
                    string: LABEL_STRING.to_owned(),
                    title: title.clone(),
                    kind: TileKind::Key,
                    mark: String::new(),
                    label: true,
                    md1: false,
                    payload: 0,
                    payload_count: 0,
                    kind_word: "",
                    handshake: String::new(),
                    strings: vec![LABEL_STRING.to_owned()],
                    string_titles: vec![title],
                    card_no: 0,
                    of: 0,
                });
            }
        }
        out.push(EngraveGroup {
            title: card.title.clone(),
            kit: Some(kit),
            rows,
        });
    }
    let extras: Vec<EngraveRow> = extra_seats(&src.stdout)
        .into_iter()
        .filter_map(|j| {
            let strings = seat_plate(j);
            let m = strings.len();
            Some(EngraveRow {
                kit: cards.len(),
                string: strings.first()?.clone(),
                title: fill(texts::EXTRA_ROW_TITLE, &[("<j>", &j.to_string())]),
                kind: TileKind::Key,
                mark: String::new(),
                label: false,
                md1: false,
                payload: 0,
                payload_count: 0,
                kind_word: "mk1",
                handshake: String::new(),
                string_titles: (1..=m)
                    .map(|i| {
                        fill(
                            texts::EXTRA_STRING_TITLE,
                            &[
                                ("<j>", &j.to_string()),
                                ("<i>", &i.to_string()),
                                ("<m>", &m.to_string()),
                            ],
                        )
                    })
                    .collect(),
                strings,
                card_no: 0,
                of: 0,
            })
        })
        .collect();
    if !extras.is_empty() {
        out.push(EngraveGroup {
            title: texts::EXTRA_GROUP.to_owned(),
            kit: None,
            rows: extras,
        });
    }
    // E6-3 item 4: the (0, 0) md1 card, last, when the switch is on.
    let md1_strings = md1_strings(&src.stdout);
    if md1 && !md1_strings.is_empty() {
        let n = md1_strings.len();
        out.push(EngraveGroup {
            title: texts::MD1_ROW_TITLE.to_owned(),
            kit: None,
            rows: vec![EngraveRow {
                kit: cards.len() + 1,
                string: md1_strings[0].clone(),
                title: texts::MD1_ROW_TITLE.to_owned(),
                kind: TileKind::Key,
                mark: String::new(),
                label: false,
                md1: true,
                payload: 0,
                payload_count: 0,
                kind_word: "md1",
                handshake: String::new(),
                string_titles: (1..=n)
                    .map(|i| {
                        fill(
                            texts::MD1_STRING_TITLE,
                            &[("<i>", &i.to_string()), ("<n>", &n.to_string())],
                        )
                    })
                    .collect(),
                strings: md1_strings,
                card_no: 0,
                of: 0,
            }],
        });
    }
    number_cards(&mut out, cards.len());
    Ok(out)
}

/// The cut of the cards of `groups` (every row but the label plate's) into payloads: the
/// positions in that order of each payload's cards. `n_kits` is the number of kits: a row of a
/// later kit index is an extra mk1 card or the md1 card.
fn cut_of(groups: &[EngraveGroup], n_kits: usize) -> Result<Vec<Vec<usize>>, usize> {
    let cards: Vec<CutCard> = groups
        .iter()
        .flat_map(|g| &g.rows)
        .filter(|r| !r.label)
        .map(|r| CutCard {
            kit: r.kit,
            kind: r.kind_word,
            strings: r.strings.clone(),
            tail: r.kit >= n_kits,
        })
        .collect();
    cut_payloads(&cards)
}

/// Number the cards of `groups` (every row but the label plate's) within their payload, `card k
/// of N`, and give each its handshake line (T-KE-20, T-KE-35 when there is more than one
/// payload). When one kit's cards alone break a limit nothing is numbered (E6-3 item 6).
fn number_cards(groups: &mut [EngraveGroup], n_kits: usize) {
    let Ok(cut) = cut_of(groups, n_kits) else {
        return;
    };
    let y = cut.len();
    let mut place: Vec<(usize, usize, usize)> = Vec::new(); // (x, k, N) by card position
    place.resize(cut.iter().map(Vec::len).sum(), (0, 0, 0));
    for (i, payload) in cut.iter().enumerate() {
        for (k, pos) in payload.iter().enumerate() {
            place[*pos] = (i + 1, k + 1, payload.len());
        }
    }
    for (r, (x, k, n)) in groups
        .iter_mut()
        .flat_map(|g| &mut g.rows)
        .filter(|r| !r.label)
        .zip(place)
    {
        r.payload = x;
        r.payload_count = y;
        r.card_no = k;
        r.of = n;
        let first: String = r
            .strings
            .first()
            .map_or_else(String::new, |s| s.chars().take(8).collect());
        let last: String = r.strings.last().map_or_else(String::new, |s| {
            let n = s.chars().count();
            s.chars().skip(n.saturating_sub(4)).collect()
        });
        let text = if y > 1 {
            texts::HANDSHAKE_Y
        } else {
            texts::HANDSHAKE
        };
        r.handshake = fill(
            text,
            &[
                ("<x>", &x.to_string()),
                ("<k>", &k.to_string()),
                ("<N>", &n.to_string()),
                ("<kind>", r.kind_word),
                ("<first 8>", &first),
                ("<last 4>", &last),
            ],
        );
    }
}

/// The records a payload may hold (Q-20).
const MAX_RECORDS: usize = 255;
/// The bytes of a payload's section: the records joined by one LF (Q-21).
const MAX_BYTES: usize = 32_734;

/// The cut of the cards into payloads (E6-3 item 6): the indices of `cards` of each payload, in
/// order. A payload takes a kit's cards whole while its records number at most 255 and its
/// section (the records joined by one LF) is at most 32,734 bytes; the next kit that would
/// break either starts the next payload. The cards of items 3 and 4 (`tail`) go with the last
/// kit that has a card. `Err(kit)` is the first kit whose cards alone break a limit.
pub fn cut_payloads(cards: &[CutCard]) -> Result<Vec<Vec<usize>>, usize> {
    // The cards of each kit, in order of the kit's first card; tail cards join the last kit.
    let mut kits: Vec<(usize, Vec<usize>)> = Vec::new();
    for (i, c) in cards.iter().enumerate().filter(|(_, c)| !c.tail) {
        match kits.last_mut() {
            Some((k, v)) if *k == c.kit => v.push(i),
            _ => kits.push((c.kit, vec![i])),
        }
    }
    let tail: Vec<usize> = cards
        .iter()
        .enumerate()
        .filter(|(_, c)| c.tail)
        .map(|(i, _)| i)
        .collect();
    match kits.last_mut() {
        Some((_, v)) => v.extend(tail),
        None if !tail.is_empty() => kits.push((0, tail)),
        None => {}
    }
    // (records, the strings' bytes) of a list of cards.
    let size = |idx: &[usize]| -> (usize, usize) {
        idx.iter()
            .flat_map(|i| &cards[*i].strings)
            .fold((0, 0), |(n, b), s| (n + 1, b + s.len()))
    };
    // The section's bytes: the strings and one LF between records.
    let section = |(n, b): (usize, usize)| b + n.saturating_sub(1);
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut cur: Vec<usize> = Vec::new();
    for (kit, idx) in kits {
        let (n, b) = size(&idx);
        if n > MAX_RECORDS || section((n, b)) > MAX_BYTES {
            return Err(kit);
        }
        let mut joined = cur.clone();
        joined.extend(&idx);
        let (jn, jb) = size(&joined);
        if !cur.is_empty() && (jn > MAX_RECORDS || section((jn, jb)) > MAX_BYTES) {
            out.push(std::mem::take(&mut cur));
        }
        cur.extend(idx);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    Ok(out)
}

/// The strings of mr's `(0, 0) md1 card:` block: the lines after that line that start with two
/// spaces, each without them (E6-3 item 4).
pub fn md1_strings(stdout: &[String]) -> Vec<String> {
    let Some(at) = stdout.iter().position(|l| l == "(0, 0) md1 card:") else {
        return Vec::new();
    };
    stdout[at + 1..]
        .iter()
        .map_while(|l| l.strip_prefix("  "))
        .map(str::to_owned)
        .collect()
}

/// The seat numbers of mr's `extra plate for seat @<j>: ` lines, in mr's order (E6-3 item 3).
pub fn extra_seats(stdout: &[String]) -> Vec<usize> {
    stdout
        .iter()
        .filter_map(|l| {
            let rest = l.strip_prefix("extra plate for seat @")?;
            rest.split_once(": ")?.0.parse().ok()
        })
        .collect()
}

/// The root numbers of mr's `kit <x>: label root <n>'s plate "…"` lines.
pub fn label_roots(stdout: &[String]) -> Vec<u32> {
    stdout
        .iter()
        .filter_map(|l| {
            let rest = l.strip_prefix("kit ")?.split_once(": label root ")?.1;
            rest.split_once("'s plate \"")?.0.parse().ok()
        })
        .collect()
}

/// Keep the original verification command, set id and role checks intact.
pub(super) fn paper_checklist_line(line: &str) -> String {
    line.replace(
        "this set is unrecoverable until this card is engraved and ",
        refugium_words::create::CHECK_THE_CARD_FROM_YOUR_PAPER,
    )
    .replace("before engraving:", "before distributing the kits:")
    .replace("engrave nothing, record nothing", "stop preparing the kits")
}

/// One row of step 6's Part 1, the seed plates (E6-3 item 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeedRow {
    /// The row's kit, as the record keeps it: the kit that names the plate; `None` for the
    /// phone wallet seed's plate.
    pub kit: Option<usize>,
    /// The kit the row belongs to for T-KE-24: the kit that names the plate, or for the phone
    /// wallet seed's plate the kit whose `  ms1 plates: ` line carries the `hot child` entry.
    pub owner: Option<usize>,
    /// The plate's name as the record keeps it: `seed <L>`, `root <n>` or `hot <C>`.
    pub name: String,
    /// The plate's mark: the letter, `R<n>` for a root, the child's letter.
    pub mark: String,
    /// The row's title (T-KE-04, T-KE-05, T-KE-06).
    pub title: String,
    /// The hint line under the title (Q-6).
    pub hint: String,
    /// The tick's accessible name: "<title>, Engraved".
    pub tick_name: String,
    /// Ticked.
    pub ticked: bool,
}

/// Part 1's rows from mr's Minted `lines`, the kit `cards` (each header's block of `lines` is
/// one card, in order), the rows' `titles` (token, row title; the holder of a kit), whether a
/// seed letter's make is drawn or grown (`sitting_made`) and the phone wallet seed's letter
/// when its plate is wanted (E6-3 item 1, E6-4 item 2).
pub fn seed_rows(
    lines: &[String],
    cards: &[KitCard],
    titles: &[(String, String)],
    sitting_made: &dyn Fn(&str) -> bool,
    phone: Option<&str>,
) -> Vec<SeedRow> {
    let mut seeds: Vec<(String, usize)> = Vec::new();
    let mut roots: Vec<(u32, usize)> = Vec::new();
    let mut hot_owner: Option<usize> = None;
    for (kit, block) in super::kits::kit_blocks(lines).iter().enumerate() {
        for l in block {
            if let Some(rest) = l.strip_prefix("  ms1 plates: ") {
                for entry in rest.split(", ") {
                    if let Some(letter) = entry.strip_prefix("seed ") {
                        seeds.push((letter.to_owned(), kit));
                    } else if entry.starts_with("hot child ") {
                        hot_owner = hot_owner.or(Some(kit));
                    }
                }
            } else if let Some(rest) = l.strip_prefix("  root plates: ") {
                let list = rest.split_once(" (").map_or(rest, |(a, _)| a);
                for entry in list.split(", ") {
                    if let Some(n) = entry.strip_prefix("root ").and_then(|n| n.parse().ok()) {
                        roots.push((n, kit));
                    }
                }
            }
        }
    }
    seeds.sort_by(|a, b| a.0.cmp(&b.0));
    roots.sort_by_key(|r| r.0);
    let kit_title = |kit: usize| cards.get(kit).map(|c| c.title.clone()).unwrap_or_default();
    let holder = |kit: usize| {
        cards
            .get(kit)
            .and_then(|c| titles.iter().find(|(t, _)| *t == c.token))
            .map_or_else(|| texts::NO_HOLDER.to_owned(), |(_, title)| title.clone())
    };
    let row = |kit, owner, name: String, mark: String, title: String, hint: String| SeedRow {
        kit,
        owner,
        name,
        mark,
        tick_name: format!("{title}, {}", texts::ENGRAVED),
        title,
        hint,
        ticked: false,
    };
    let mut out = Vec::new();
    for (letter, kit) in seeds {
        let hint = if sitting_made(&letter) {
            texts::ENGRAVED_IN_SITTING.to_owned()
        } else {
            fill(texts::ENGRAVED_BY, &[("<holder>", &holder(kit))])
        };
        let title = fill(
            texts::SEED_ROW_TITLE,
            &[("<L>", &letter), ("<kit title>", &kit_title(kit))],
        );
        out.push(row(
            Some(kit),
            Some(kit),
            format!("seed {letter}"),
            letter,
            title,
            hint,
        ));
    }
    for (n, kit) in roots {
        let title = fill(
            texts::ROOT_ROW_TITLE,
            &[("<n>", &n.to_string()), ("<kit title>", &kit_title(kit))],
        );
        out.push(row(
            Some(kit),
            Some(kit),
            format!("root {n}"),
            format!("R{n}"),
            title,
            texts::ENGRAVED_IN_SITTING.to_owned(),
        ));
    }
    if let Some(c) = phone {
        out.push(row(
            None,
            hot_owner,
            format!("hot {c}"),
            c.to_owned(),
            fill(texts::PHONE_ROW_TITLE, &[("<C>", c)]),
            texts::ENGRAVED_IN_SITTING.to_owned(),
        ));
    }
    out
}

/// One payload of the kit payload as Part 2 shows it (E6-3 item 6, E6-4 item 3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayloadView {
    /// The payload's place x, 1-based.
    pub x: usize,
    /// The number of payloads y.
    pub y: usize,
    /// The number of cards N.
    pub cards: usize,
    /// The number of records R.
    pub records: usize,
    /// The counts line (T-KE-09, T-KE-34 when y > 1).
    pub counts: String,
    /// The Payload Digest (E6-6): 8 groups of 4 lower-case hex digits; empty while the plan is
    /// refused.
    pub digest: String,
    /// The plan file's name `refugium-kit-<set id first 8>-<x>.txt`.
    pub file_name: String,
    /// T-KE-31 when a string of the payload is not public: no plan is written.
    pub refusal: Option<String>,
}

/// One card as the cut of E6-3 item 6 sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CutCard {
    /// The kit the card belongs to (its place in the list).
    pub kit: usize,
    /// The card's kind word.
    pub kind: &'static str,
    /// The card's strings, in order.
    pub strings: Vec<String>,
    /// An extra mk1 card or the md1 card: goes with the last kit that has a card.
    pub tail: bool,
}

/// A payload's Payload Digest (E6-6): mnemonic-engrave's systemwide `public_data_hash` with the
/// unsealed flag over `records` in order, in 8 groups of 4 lower-case hex digits.
pub fn payload_digest(records: &[String]) -> String {
    use mr_codec::sitting::sealed::{format_hash, public_data_hash};
    let refs: Vec<&str> = records.iter().map(String::as_str).collect();
    format_hash(&public_data_hash(&refs, false))
}

/// The characters a public string holds after its kind (bech32's, E6-5 item 3).
const PUBLIC_CHARS: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";

/// Whether `s` is a public string of `kind`: it starts with the kind, then holds only bech32
/// lower-case characters (no space, no upper case).
fn is_public(kind: &str, s: &str) -> bool {
    s.strip_prefix(kind)
        .is_some_and(|rest| rest.chars().all(|c| PUBLIC_CHARS.contains(c)))
}

/// The kit payload plan file's text for payload `x` of `y` of set `set_id` over `cards`, in
/// order (E6-5 item 2); `Err` is T-KE-31 for the first card holding a string that is not a
/// public mr1, mk1 or md1 string (E6-5 item 3).
pub fn plan_text(
    set_id: &str,
    x: usize,
    y: usize,
    cards: &[&EngraveRow],
) -> Result<String, String> {
    for c in cards {
        if !c.strings.iter().all(|s| is_public(c.kind_word, s)) {
            return Err(fill(
                texts::PLAN_REFUSED,
                &[("<the card's row title>", &c.title)],
            ));
        }
    }
    let records: Vec<String> = cards.iter().flat_map(|c| c.strings.clone()).collect();
    let mut lines = vec![
        "refugium-kit-payload 1".to_owned(),
        format!("set {}", set_id.to_ascii_lowercase()),
        // not words: a line of the `refugium-kit-payload 1` format.
        format!("payload {x} of {y}"),
        format!("digest {}", payload_digest(&records)),
        format!("records {}", records.len()),
    ];
    for (k, c) in cards.iter().enumerate() {
        lines.push(format!("card {} {}", k + 1, c.kind_word));
        lines.extend(c.strings.iter().map(|s| format!("record {s}")));
    }
    lines.push("end".to_owned());
    Ok(lines.iter().map(|l| format!("{l}\n")).collect())
}

/// What the finalizer keeps for one Minted card: the md1 choice.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Late {
    /// The md1 switch (E6-3 item 4).
    pub md1: bool,
}

// ---- the model's side: the plate list ----------------------------------------------------

use super::CreateModel;
use crate::wizard::texts::fill;
use std::sync::Arc;

/// The string rows of one card row: one row per string, titled as step 7's block is.
fn string_rows(card: EngraveRow) -> Vec<EngraveRow> {
    card.strings
        .iter()
        .zip(&card.string_titles)
        .map(|(s, t)| EngraveRow {
            string: s.clone(),
            strings: vec![s.clone()],
            title: t.clone(),
            string_titles: vec![t.clone()],
            ..card.clone()
        })
        .collect()
}

impl CreateModel {
    /// The cards of each payload, in engraving order (E6-3 item 6); empty when one kit's cards
    /// alone break a limit (no payload exists).
    fn payload_cards(&self) -> Vec<Vec<EngraveRow>> {
        let Some(Ok(groups)) = self.engrave_list() else {
            return Vec::new();
        };
        let cards: Vec<EngraveRow> = groups
            .into_iter()
            .flat_map(|g| g.rows)
            .filter(|r| !r.label)
            .collect();
        let y = cards.iter().map(|r| r.payload).max().unwrap_or(0);
        if cards.iter().any(|r| r.payload == 0) {
            return Vec::new();
        }
        (1..=y)
            .map(|x| cards.iter().filter(|r| r.payload == x).cloned().collect())
            .collect()
    }

    /// T-KE-37 when one kit's cards alone are more than one payload holds.
    pub fn payload_refusal(&self) -> Option<String> {
        let Some(Ok(groups)) = self.engrave_list() else {
            return None;
        };
        let n_kits = groups.iter().filter_map(|g| g.kit).count();
        let kit = cut_of(&groups, n_kits).err()?;
        let title = groups
            .iter()
            .find(|g| g.kit == Some(kit))
            .map_or_else(String::new, |g| g.title.clone());
        Some(fill(texts::NO_PAYLOAD, &[("<kit title>", &title)]))
    }

    /// The payloads of the kit payload, as Part 2 shows them; empty with no list.
    pub fn payloads(&self) -> Vec<PayloadView> {
        let Some(m) = self.minted.as_ref() else {
            return Vec::new();
        };
        let all = self.payload_cards();
        let y = all.len();
        let id8: String = m.view.set_id.chars().take(8).collect();
        all.iter()
            .enumerate()
            .map(|(i, cards)| {
                let x = i + 1;
                let records: Vec<String> = cards.iter().flat_map(|c| c.strings.clone()).collect();
                let refs: Vec<&EngraveRow> = cards.iter().collect();
                let plan = plan_text(&m.view.set_id, x, y, &refs);
                let digest = if plan.is_ok() {
                    payload_digest(&records)
                } else {
                    String::new()
                };
                PayloadView {
                    x,
                    y,
                    cards: cards.len(),
                    records: records.len(),
                    counts: fill(
                        if y > 1 {
                            texts::PAYLOAD_COUNTS_Y
                        } else {
                            texts::PAYLOAD_COUNTS
                        },
                        &[
                            ("<x>", &x.to_string()),
                            ("<y>", &y.to_string()),
                            ("<N>", &cards.len().to_string()),
                            ("<R>", &records.len().to_string()),
                        ],
                    ),
                    digest,
                    file_name: format!("refugium-kit-{id8}-{x}.txt"),
                    refusal: plan.err(),
                }
            })
            .collect()
    }

    /// Payload `x`'s plan file text (E6-5); `None` with no payload `x`, `Err` T-KE-31.
    pub fn payload_plan(&self, x: usize) -> Option<Result<String, String>> {
        let m = self.minted.as_ref()?;
        let all = self.payload_cards();
        let cards = all.get(x.checked_sub(1)?)?;
        let refs: Vec<&EngraveRow> = cards.iter().collect();
        Some(plan_text(&m.view.set_id, x, all.len(), &refs))
    }

    /// Part 1's rows, with their ticks (E6-3 item 1); empty with no card.
    pub fn seed_rows(&self) -> Vec<SeedRow> {
        let Some(m) = self.minted.as_ref() else {
            return Vec::new();
        };
        let Some(step5) = self.kit_step(false) else {
            return Vec::new();
        };
        let sitting_made = |letter: &str| {
            self.entry == super::Entry::BuildMyOwn
                && self.build_seeds().into_iter().any(|s| {
                    self.seed_letter(s).is_some_and(|l| l.to_string() == letter)
                        && matches!(
                            self.makes.get(s),
                            Some(super::menu::seeds::Make::Draws | super::menu::seeds::Make::Grown)
                        )
                })
        };
        let phone = if self.entry == super::Entry::BuildMyOwn {
            self.phone_plate_letter()
        } else {
            None
        };

        seed_rows(
            &m.stdout,
            &step5.cards,
            &self.kit_titles(),
            &sitting_made,
            phone.as_deref(),
        )
    }

    /// The md1 switch (E6-3 item 4).
    pub fn md1_on(&self) -> bool {
        self.minted.as_ref().is_some_and(|m| m.late.md1)
    }

    /// Turn the md1 switch on or off. Ignored when mr printed no md1 card, and refused while
    /// a row of Part 3 but the label plate's is ticked (E6-4 item 4).
    pub fn set_md1(&mut self, on: bool) {
        let Some(m) = self.minted.as_mut() else {
            return;
        };
        if m.late.md1 == on || md1_strings(&m.stdout).is_empty() {
            return;
        }
        m.late.md1 = on;
        m.rows.replace(None);
        m.inventory_id.take();
        if self.sitting.hot.backup_binding.is_some()
            && let Some((path, _)) = self.sit_command().and_then(|c| c.closing)
        {
            self.sitting.hot.backups = None;
            if let Err(e) = self.write_inventory(&path) {
                self.sitting.closing.note = Some(
                    refugium_words::create::could_not_update_the_kit_inventory(&e),
                );
            }
        }
    }

    /// Give step 6 another plate source (tests: a source that refuses).
    pub fn set_plate_source(&mut self, source: Arc<dyn PlateSource>) {
        self.plate_source = source;
        if let Some(m) = &mut self.minted {
            m.rows.replace(None);
            m.inventory_id.take();
        }
    }

    /// Step 6's list (C9-4 item 2), once Minted: `Err` is mr's refusal of `api::record_plates`.
    pub fn engrave_list(&self) -> Option<Result<Vec<EngraveGroup>, String>> {
        let m = self.minted.as_ref()?;
        if let Some(c) = m.rows.borrow().as_ref() {
            return Some(c.clone());
        }
        let src = self.finish_source()?;
        let built = self.kit_step(false).ok_or_else(String::new).and_then(|s| {
            let roots = if self.entry == super::Entry::BuildMyOwn && self.sitting.label {
                label_roots(&m.stdout)
            } else {
                Vec::new()
            };
            engrave_groups(&src, &s.cards, &*self.plate_source, &roots, m.late.md1)
        });
        m.rows.replace(Some(built.clone()));
        Some(built)
    }

    /// Every string of step 6's list, one row each in list order (the label plate's row too);
    /// empty while the list is refused or there is no card. Step 7 and the step record read
    /// strings, not cards (E6-14 item 7).
    pub fn engrave_rows(&self) -> Vec<EngraveRow> {
        let Some(_m) = self.minted.as_ref() else {
            return Vec::new();
        };
        // E6-8 item 1: the md1 card has blocks only when it is ticked.
        self.all_string_rows()
            .into_iter()
            .filter(|r| !r.md1)
            .collect()
    }

    /// Every string of step 6's list, the md1 card's too (what a tick may name).
    fn all_string_rows(&self) -> Vec<EngraveRow> {
        match self.engrave_list() {
            Some(Ok(groups)) => groups
                .into_iter()
                .flat_map(|g| g.rows)
                .flat_map(string_rows)
                .collect(),
            _ => Vec::new(),
        }
    }
}

#[test]
fn paper_checklist_does_not_instruct_engraving() {
    assert_eq!(
        paper_checklist_line("before engraving: engrave nothing, record nothing"),
        "before distributing the kits: stop preparing the kits"
    );
}
