//! Create steps 6 and 7 (the Create 6-9 spec C9-4, C9-5): the engrave list, mr's closing
//! checklist and the plate spot-check, with their pure rules. The matching rules here
//! are the ones the plan's mutant vectors pin.

use std::collections::{BTreeMap, BTreeSet};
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
                mr_codec::api::record_plates(card, keys, crate::restore::session_network())
            })
            .map_err(|e| e.to_string())?
            .join()
            .map_err(|_| "record_plates did not finish".to_owned())?
            .map_err(|f| f.message)
    }
}

/// Picks the two ranges of a spot-check (C9-5 item 4): the start positions, 1-based, of two
/// ranges of 4 characters inside `lo..=hi` that do not overlap. Tests give a fixed picker.
pub trait RangePicker: Send + Sync + Debug {
    /// Two start positions in `lo..=hi`.
    fn pick(&self, lo: usize, hi: usize) -> (usize, usize);
}

/// The default picker: the OS random source (`OsRandom`).
#[derive(Clone, Copy, Debug, Default)]
pub struct OsPicker;

impl RangePicker for OsPicker {
    fn pick(&self, lo: usize, hi: usize) -> (usize, usize) {
        use crate::saveload::file::{OsRandom, Random};
        let span = hi - lo + 1;
        let draw = || {
            let mut b = [0u8; 8];
            OsRandom.fill(&mut b);
            usize::try_from(u64::from_le_bytes(b) % span as u64).unwrap_or(0)
        };
        (lo + draw(), lo + draw())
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
                        title: format!("{}, the card", card.title),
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
                            .map(|i| format!("{}, card string {i} of {n}", card.title))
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
                        title: format!("{}, key {}", card.title, tile.mark),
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
                                format!("{}, key {}, string {j} of {m}", card.title, tile.mark)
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
                let title = format!("{}, root {n}'s label plate", card.title);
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

/// T-KE-24 for the kit `kit` when it is complete: every row of its group but the label plate's
/// is ticked in `engraved`, so is every Part 1 row whose `owner` it is, and there is at least one
/// such row (E6-4 item 4).
pub fn kit_complete_line(
    kit: usize,
    groups: &[EngraveGroup],
    seeds: &[SeedRow],
    engraved: &BTreeSet<(usize, String)>,
) -> Option<String> {
    let group = groups.iter().find(|g| g.kit == Some(kit))?;
    let rows: Vec<&EngraveRow> = group.rows.iter().filter(|r| !r.label).collect();
    let owned: Vec<&SeedRow> = seeds.iter().filter(|r| r.owner == Some(kit)).collect();
    let done = !(rows.is_empty() && owned.is_empty())
        && rows.iter().all(|r| {
            r.strings
                .iter()
                .all(|s| engraved.contains(&(r.kit, s.clone())))
        })
        && owned.iter().all(|r| r.ticked);
    done.then(|| fill(texts::KIT_COMPLETE, &[("<kit title>", &group.title)]))
}

/// Whether every row of `groups` but the label plate's is ticked (step 6 is done, C9-4 item 4).
pub fn rows_done(groups: &[EngraveGroup], ticked: &BTreeSet<(usize, String)>) -> bool {
    groups
        .iter()
        .flat_map(|g| &g.rows)
        .filter(|r| !r.label && !r.md1)
        .all(|r| {
            r.strings
                .iter()
                .all(|s| ticked.contains(&(r.kit, s.clone())))
        })
}

/// Step 7 is done (C9-5 item 5): every Part 2 tick ticked, Part 3 done and the exchange
/// complete (Build my own; true for a preset).
pub fn closing_is_done(ticks: bool, spots: bool, exchange: bool) -> bool {
    ticks && spots && exchange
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

/// The rows of step 7's Part 2 (C9-5 item 3): each line that follows mr's `closing checklist:`
/// line and starts with `  - `, without that prefix, in order, less each signer-screen line. The
/// flag says that at least one such line was left out (T-CE-52 shows once).
pub fn closing_rows(stdout: &[String]) -> (Vec<String>, bool) {
    let Some(at) = stdout
        .iter()
        .position(|l| l == super::texts::CHECKLIST_LINE)
    else {
        return (Vec::new(), false);
    };
    let mut rows = Vec::new();
    let mut left_out = false;
    for line in &stdout[at + 1..] {
        let Some(item) = line.strip_prefix("  - ") else {
            if line.starts_with(' ') {
                continue;
            }
            break;
        };
        if item.starts_with("before the first deposit to ")
            && item.contains("'s policy on a signer and check its first ")
        {
            left_out = true;
        } else {
            rows.push(item.to_owned());
        }
    }
    (rows, left_out)
}

/// mr's role table (spec §4): the lines from its first `role table (` line through the
/// `from now on, in the stored numbering` line that ends it, verbatim; none when either is
/// missing, the end line included. The closing step (step 7, or step 8 for Build my own) shows
/// it beside the card-check row, which reads it (FOLLOWUP rw-mrgui-card-check-row); step 5's
/// kit cards hold only the lines from the first `kit ` line on.
pub fn role_table(stdout: &[String]) -> Vec<String> {
    let Some(first) = stdout.iter().position(|l| l.starts_with("role table (")) else {
        return Vec::new();
    };
    let Some(len) = stdout[first..]
        .iter()
        .position(|l| l.starts_with("from now on, in the stored numbering"))
    else {
        return Vec::new();
    };
    stdout[first..=first + len].to_vec()
}

/// Whether `line`, a Part 2 row, is mr's card check (errata E101; spec §6 *Unengraved sets*).
pub fn is_card_check(line: &str) -> bool {
    line.starts_with(mr_codec::guard::CARD_CHECK_HEAD)
}

/// The note beside the Part 2 row `line`: T-CE-53 for mr's card check when it holds the re-mint
/// check (`mr verify MR1_CARD … --digest KIT_DIGEST`, which needs MR1_CARD typed from the steel
/// and KIT_DIGEST from the kit sheet, so it runs on the offline computer with the other rows);
/// empty for any other row and for a `--root` run's card check, which is never a re-mint.
pub fn card_check_note(line: &str) -> &'static str {
    if is_card_check(line) && line.contains("`mr verify ") {
        texts::CARD_CHECK_NOTE
    } else {
        ""
    }
}

/// Keep the original verification command, set id and role checks intact.
pub(super) fn paper_checklist_line(line: &str) -> String {
    line.replace(
        "this set is unrecoverable until this card is engraved and ",
        "Check the card from your paper kit. Confirm that ",
    )
    .replace("before engraving:", "before distributing the kits:")
    .replace("engrave nothing, record nothing", "stop preparing the kits")
}

/// A typed text as the checks read it: spaces removed, lower-cased.
pub fn normalise(typed: &str) -> String {
    typed
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The 1-based position of the first character of `s`'s data part: the one after its last `1`.
pub fn data_start(s: &str) -> usize {
    let chars: Vec<char> = s.chars().collect();
    chars.iter().rposition(|c| *c == '1').map_or(1, |i| i + 2)
}

/// The characters of the range of 4 starting at 1-based `start` of `s`.
pub fn range_chars(s: &str, start: usize) -> String {
    s.chars().skip(start.saturating_sub(1)).take(4).collect()
}

/// Whether `typed` is the characters of the range of 4 starting at `start` of `s` (spaces
/// removed, lower-cased).
pub fn range_matches(s: &str, start: usize, typed: &str) -> bool {
    let want = range_chars(s, start).to_lowercase();
    want.chars().count() == 4 && normalise(typed) == want
}

/// How many characters of `typed` (spaces removed, lower-cased) differ from `plate`
/// (compared character by character); a length difference counts as differing characters.
pub fn whole_diff(plate: &str, typed: &str) -> usize {
    let a: Vec<char> = plate.to_lowercase().chars().collect();
    let b: Vec<char> = normalise(typed).chars().collect();
    let paired = a.iter().zip(&b).filter(|(x, y)| x != y).count();
    paired + a.len().abs_diff(b.len())
}

/// The state of one range of a spot-check block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeState {
    /// Nothing typed that counts yet.
    Open,
    /// The typed characters match (T-CE-11).
    Matched,
    /// One mismatch: T-CE-12.
    Differs,
    /// A second mismatch: T-CE-13 and the whole-plate field.
    DiffersTwice,
}

/// What the whole-plate field's last judged entry gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WholeState {
    /// Not judged yet.
    Open,
    /// 0 differing: the block shows T-CE-11.
    Matched,
    /// 2 or more differing characters (T-CE-16, N = the count); the block stays.
    Differs(usize),
}

/// One row's spot-check block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpotBlock {
    /// The two ranges as 1-based inclusive `(first, last)` positions.
    pub ranges: Vec<(usize, usize)>,
    /// What each range's field holds.
    pub typed: Vec<String>,
    /// Each range's mismatch count, 0 to 2.
    pub misses: Vec<u8>,
    /// Each range's state.
    pub state: Vec<RangeState>,
    /// What the whole-plate field holds.
    pub whole_typed: String,
    /// The whole-plate field's state.
    pub whole: WholeState,
    /// The block shows T-CE-11 (every range or the whole plate matched).
    pub matched: bool,
}

impl SpotBlock {
    /// A fresh block over `ranges`.
    pub fn new(ranges: Vec<(usize, usize)>) -> Self {
        let n = ranges.len();
        SpotBlock {
            ranges,
            typed: vec![String::new(); n],
            misses: vec![0; n],
            state: vec![RangeState::Open; n],
            whole_typed: String::new(),
            whole: WholeState::Open,
            matched: false,
        }
    }

    /// Whether the whole-plate field shows (a range has missed twice).
    pub fn whole_shown(&self) -> bool {
        self.state.contains(&RangeState::DiffersTwice)
    }
}

/// The two ranges of a row's string, picked by `picker` inside the data part (C9-5 item 4):
/// 4 characters each, not overlapping. A string whose data part cannot hold two gets one.
pub fn pick_ranges(s: &str, picker: &dyn RangePicker) -> Vec<(usize, usize)> {
    let n = s.chars().count();
    let lo = data_start(s);
    if n < 3 || lo + 3 > n {
        return Vec::new();
    }
    let hi = n - 3;
    if hi < lo + 4 {
        return vec![(lo, lo + 3)];
    }
    let (a, mut b) = picker.pick(lo, hi);
    let a = a.clamp(lo, hi);
    b = b.clamp(lo, hi);
    if a.abs_diff(b) < 4 {
        b = if a + 4 <= hi { a + 4 } else { a - 4 };
    }
    vec![(a, a + 3), (b, b + 3)]
}

/// The step record of a Create-made finished setup (C9-20 item 6, item record kind 0x000D):
/// what steps 6 to 9 keep, as UTF-8 JSON. An item with no such record has nothing of steps 6
/// to 9 done and is not live; a record that does not parse is read as live with nothing done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepRecord {
    /// The ticked rows of step 6, `[kit, string]`.
    pub engraved: Vec<(usize, String)>,
    /// The ticked lines of step 7's Part 2.
    pub closing: Vec<String>,
    /// Each row's spot-check block.
    pub spot: Vec<(usize, String, SpotBlock)>,
    /// The refuge step 8 and step 9 serve.
    pub k: u32,
    /// The epoch e (step 8), once computed.
    pub e: Option<u64>,
    /// The tip e was computed at: height and median time.
    pub tip: Option<(u64, u64)>,
    /// Each seat's registration, in seat order: `registered`, `refused` or none.
    pub seats: Vec<Option<String>>,
    /// Step 9's tick.
    pub first_address: bool,
    /// The setup is live.
    pub live: bool,
    /// Each of steps 6 to 9 done (C9-3 item 2) when the record was written, in step order.
    pub done: [bool; 4],
    /// The rows a step 7 spot-check found misengraved and not ticked again, `[kit, string]`.
    pub misengraved: Vec<(usize, String)>,
    /// The ticked rows of step 6's Part 1 (E6-9): `[kit, name]`, the phone wallet seed's
    /// plate `[null, "hot <C>"]`.
    pub seeds: Vec<(Option<usize>, String)>,
    /// The md1 switch (E6-9).
    pub md1: bool,
    /// The Part 4 choice (E6-9).
    pub end: Option<EndChoice>,
    /// Step 5's card-check tick (C9-3 item 7, C9-20 item 6).
    pub card_checked: bool,
}

impl StepRecord {
    /// The record's bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let spot: Vec<serde_json::Value> = self
            .spot
            .iter()
            .map(|(kit, string, b)| {
                serde_json::json!({
                    "kit": kit,
                    "string": string,
                    "ranges": b.ranges.iter().map(|(a, z)| [a, z]).collect::<Vec<_>>(),
                    "misses": b.misses,
                    "matched": b.matched,
                })
            })
            .collect();
        let v = serde_json::json!({
            "v": 1,
            "engraved": self.engraved.iter().map(|(k, s)| serde_json::json!([k, s])).collect::<Vec<_>>(),
            "closing": self.closing,
            "spot": spot,
            "k": self.k,
            "e": self.e,
            "tip": self.tip.map(|(h, t)| [h, t]),
            "seats": self.seats,
            "first_address": self.first_address,
            "live": self.live,
            "done": self.done,
            "misengraved": self.misengraved.iter().map(|(k, s)| serde_json::json!([k, s])).collect::<Vec<_>>(),
            "seeds": self.seeds.iter().map(|(k, s)| serde_json::json!([k, s])).collect::<Vec<_>>(),
            "md1": self.md1,
            "end": self.end.map(EndChoice::word),
            "card_checked": self.card_checked,
        });
        serde_json::to_vec(&v).unwrap_or_default()
    }

    /// Read a record's bytes; `None` when they do not parse as C9-20 item 6 says.
    pub fn from_bytes(bytes: &[u8]) -> Option<StepRecord> {
        let v: serde_json::Value = serde_json::from_slice(bytes).ok()?;
        if v.get("v")?.as_u64()? != 1 {
            return None;
        }
        let rows = |key: &str| {
            v.get(key)?
                .as_array()?
                .iter()
                .map(|p| {
                    let p = p.as_array()?;
                    Some((
                        usize::try_from(p.first()?.as_u64()?).ok()?,
                        p.get(1)?.as_str()?.to_owned(),
                    ))
                })
                .collect::<Option<Vec<_>>>()
        };
        let engraved = rows("engraved")?;
        let misengraved = rows("misengraved")?;
        let done = v
            .get("done")?
            .as_array()?
            .iter()
            .map(serde_json::Value::as_bool)
            .collect::<Option<Vec<_>>>()?;
        let done: [bool; 4] = done.try_into().ok()?;
        let closing = v
            .get("closing")?
            .as_array()?
            .iter()
            .map(|s| s.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()?;
        let spot = v
            .get("spot")?
            .as_array()?
            .iter()
            .map(|b| {
                let ranges = b
                    .get("ranges")?
                    .as_array()?
                    .iter()
                    .map(|r| {
                        let r = r.as_array()?;
                        Some((
                            usize::try_from(r.first()?.as_u64()?).ok()?,
                            usize::try_from(r.get(1)?.as_u64()?).ok()?,
                        ))
                    })
                    .collect::<Option<Vec<_>>>()?;
                let misses = b
                    .get("misses")?
                    .as_array()?
                    .iter()
                    .map(|m| u8::try_from(m.as_u64()?).ok().filter(|m| *m <= 2))
                    .collect::<Option<Vec<_>>>()?;
                if misses.len() != ranges.len() {
                    return None;
                }
                let mut block = SpotBlock::new(ranges);
                for (i, m) in misses.iter().enumerate() {
                    block.misses[i] = *m;
                    block.state[i] = match m {
                        0 => RangeState::Open,
                        1 => RangeState::Differs,
                        _ => RangeState::DiffersTwice,
                    };
                }
                block.matched = b.get("matched")?.as_bool()?;
                if block.matched {
                    block.state = vec![RangeState::Matched; block.ranges.len()];
                }
                Some((
                    usize::try_from(b.get("kit")?.as_u64()?).ok()?,
                    b.get("string")?.as_str()?.to_owned(),
                    block,
                ))
            })
            .collect::<Option<Vec<_>>>()?;
        let tip = match v.get("tip")? {
            serde_json::Value::Null => None,
            t => {
                let t = t.as_array()?;
                Some((t.first()?.as_u64()?, t.get(1)?.as_u64()?))
            }
        };
        // E6-9: a record written before this spec's build has none of these three keys.
        let seeds = match v.get("seeds") {
            None => Vec::new(),
            Some(x) => x
                .as_array()?
                .iter()
                .map(|p| {
                    let p = p.as_array()?;
                    let kit = match p.first()? {
                        serde_json::Value::Null => None,
                        k => Some(usize::try_from(k.as_u64()?).ok()?),
                    };
                    Some((kit, p.get(1)?.as_str()?.to_owned()))
                })
                .collect::<Option<Vec<_>>>()?,
        };
        let md1 = match v.get("md1") {
            None => false,
            Some(x) => x.as_bool()?,
        };
        let end = match v.get("end") {
            None | Some(serde_json::Value::Null) => None,
            Some(x) => Some(EndChoice::from_word(x.as_str()?)?),
        };
        // C9-20 item 6: a record written before the step 5 card check has no "card_checked";
        // it reads as checked once engraving had begun (a step 6 tick), which the closing step's
        // row repeats, and as not checked otherwise.
        let card_checked = match v.get("card_checked") {
            None => !engraved.is_empty() || !seeds.is_empty(),
            Some(x) => x.as_bool()?,
        };
        let seats = v
            .get("seats")?
            .as_array()?
            .iter()
            .map(|s| match s {
                serde_json::Value::Null => Some(None),
                s => s
                    .as_str()
                    .filter(|s| *s == "registered" || *s == "refused")
                    .map(|s| Some(s.to_owned())),
            })
            .collect::<Option<Vec<_>>>()?;
        Some(StepRecord {
            engraved,
            closing,
            spot,
            k: u32::try_from(v.get("k")?.as_u64()?).ok()?,
            e: match v.get("e")? {
                serde_json::Value::Null => None,
                e => Some(e.as_u64()?),
            },
            tip,
            seats,
            first_address: v.get("first_address")?.as_bool()?,
            live: v.get("live")?.as_bool()?,
            done,
            misengraved,
            seeds,
            md1,
            end,
            card_checked,
        })
    }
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
    /// T-KE-12 after a save of this payload's plan.
    pub saved: Option<String>,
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

/// The md1 switch as Part 3 shows it (E6-4 item 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Md1Switch {
    /// On.
    pub on: bool,
    /// May be pressed.
    pub enabled: bool,
    /// T-KE-26 while it may not.
    pub reason: Option<String>,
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

/// The Part 4 choice (E6-4 item 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndChoice {
    /// T-KE-27.
    Wiped,
    /// T-KE-30.
    Failed,
}

impl EndChoice {
    /// The record's word for the choice (E6-9).
    pub fn word(self) -> &'static str {
        match self {
            EndChoice::Wiped => "wiped",
            EndChoice::Failed => "failed",
        }
    }

    /// The choice the record's `word` names.
    pub fn from_word(word: &str) -> Option<EndChoice> {
        match word {
            "wiped" => Some(EndChoice::Wiped),
            "failed" => Some(EndChoice::Failed),
            _ => None,
        }
    }

    /// The radio's text (T-KE-27, T-KE-30).
    pub fn text(self) -> &'static str {
        match self {
            EndChoice::Wiped => texts::END_WIPED,
            EndChoice::Failed => texts::END_FAILED,
        }
    }
}

/// The state step 6 and step 7 keep for one Minted card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Late {
    /// The ticked rows of step 6: (kit, string).
    pub engraved: BTreeSet<(usize, String)>,
    /// The ticked lines of step 7's Part 2.
    pub closing: BTreeSet<String>,
    /// Step 5's card-check tick (C9-3 item 7).
    pub card_checked: bool,
    /// Each row's spot-check block, chosen when step 7 first opens.
    pub spot: BTreeMap<(usize, String), SpotBlock>,
    /// Rows whose whole-plate check found one differing character (T-CE-15) until they are
    /// ticked again at step 6.
    pub misengraved: BTreeSet<(usize, String)>,
    /// The ticked rows of step 6's Part 1 (E6-9): (kit, name).
    pub seeds: BTreeSet<(Option<usize>, String)>,
    /// The md1 switch (E6-3 item 4).
    pub md1: bool,
    /// The Part 4 choice (E6-4 item 5).
    pub end: Option<EndChoice>,
    /// The refuge steps 8 and 9 serve.
    pub k: u32,
    /// The epoch e, once step 8 has computed it.
    pub e: Option<u64>,
    /// The tip e was computed at.
    pub tip: Option<(u64, u64)>,
    /// Each seat's registration (`registered` or `refused`), in seat order; empty until step 8.
    pub seats: Vec<Option<String>>,
    /// Step 9's tick.
    pub first_address: bool,
    /// The setup is live.
    pub live: bool,
    /// Where each payload's plan was saved last and the digest it held (not saved): the line
    /// T-KE-12 shows while that digest is still the payload's.
    pub plan_saved: BTreeMap<usize, (std::path::PathBuf, String)>,
    /// The item was opened from a save, not minted in this session (C9-6 item 3b); not saved.
    pub opened: bool,
    /// The offline-copy tick (T-CE-47); not saved.
    pub offline_ticked: bool,
    /// The typed tip fields (T-CE-45, T-CE-46), digits only; not saved.
    pub tip_text: (String, String),
    /// A typed tip older than the kept one (T-CE-49); not saved.
    pub tip_refused: bool,
    /// What mr answered to e's request when it gave no epoch (not saved).
    pub answer: Option<String>,
    /// What mr answered to a typed tip when it gave no epoch (not saved).
    pub typed_answer: Option<String>,
    /// Where the registration file was saved last (not saved).
    pub saved_to: Option<String>,
    /// What the last first-address job gave (step 9); not saved.
    pub first: Option<super::first_address::FirstShown>,
}

// ---- the model's side: steps 6 and 7 ------------------------------------------------------

use super::CreateModel;
use crate::wizard::texts::fill;
use std::sync::Arc;

/// One row of step 7's Part 2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosingRow {
    /// Medium-specific text shown to the holder. The original line remains the saved tick key.
    pub display: String,
    /// mr's line, verbatim, without its `  - ` prefix.
    pub line: String,
    /// Ticked.
    pub ticked: bool,
    /// The tick's accessible name: "<the line>, <T-CE-07>".
    pub tick_name: String,
    /// mr's role table, shown beside the card-check row ([`role_table`]); empty on every other
    /// row.
    pub role_table: Vec<String>,
    /// [`card_check_note`] of the line.
    pub note: &'static str,
}

/// One range of a spot-check block as the screen shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpotRangeView {
    /// The first position of the range, 1-based from the string's first character.
    pub first: usize,
    /// The last position of the range.
    pub last: usize,
    /// The field's label (T-CE-10).
    pub label: String,
    /// What the field holds.
    pub typed: String,
    /// Its state.
    pub state: RangeState,
}

/// One row's spot-check block as the screen shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpotRowView {
    /// The row's kit.
    pub kit: usize,
    /// The row's string.
    pub string: String,
    /// The row's title.
    pub title: String,
    /// The ranges' fields.
    pub ranges: Vec<SpotRangeView>,
    /// The whole-plate field's label (T-CE-14), shown after a second mismatch.
    pub whole_label: Option<String>,
    /// What the whole-plate field holds.
    pub whole_typed: String,
    /// The whole-plate field's state.
    pub whole: WholeState,
    /// The block shows T-CE-11.
    pub matched: bool,
    /// The row was found misengraved (T-CE-15, with the plate title filled).
    pub misengraved: Option<String>,
}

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

    /// The md1 switch; `None` when mr printed no md1 card. It is disabled with T-KE-26 while a
    /// row of Part 3 but the label plate's is ticked (E6-4 item 4).
    pub fn md1_switch(&self) -> Option<Md1Switch> {
        let m = self.minted.as_ref()?;
        if md1_strings(&m.stdout).is_empty() {
            return None;
        }
        let locked = m.late.engraved.iter().any(|(_, s)| s != LABEL_STRING);
        Some(Md1Switch {
            on: m.late.md1,
            enabled: !locked,
            reason: locked.then(|| texts::MD1_LOCKED.to_owned()),
        })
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
                let saved = m
                    .late
                    .plan_saved
                    .get(&x)
                    .filter(|(_, d)| *d == digest)
                    .map(|(p, _)| fill(texts::PLAN_SAVED, &[("<path>", &p.display().to_string())]));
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
                    saved,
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

    /// The save dialog's starting path for payload `x`'s plan: its file name in `home`.
    pub fn plan_dialog_path(&self, home: &std::path::Path, x: usize) -> Option<std::path::PathBuf> {
        let view = self.payloads().into_iter().find(|p| p.x == x)?;
        Some(home.join(view.file_name))
    }

    /// "Save" (and, with `replace`, the replace question's "Replace") in payload `x`'s dialog.
    /// A refused plan (T-KE-31) writes nothing.
    pub fn save_plan(
        &mut self,
        x: usize,
        path: &std::path::Path,
        replace: bool,
    ) -> super::SaveResult {
        let text = match self.payload_plan(x) {
            None => return super::SaveResult::NothingToSave,
            Some(Err(refusal)) => return super::SaveResult::Failed(refusal),
            Some(Ok(text)) => text,
        };
        if !replace && path.exists() {
            return super::SaveResult::AskReplace;
        }
        match crate::saveload::file::write_private(path, text.as_bytes()) {
            Ok(()) => {
                let digest = self
                    .payloads()
                    .into_iter()
                    .find(|p| p.x == x)
                    .map(|p| p.digest)
                    .unwrap_or_default();
                if let Some(m) = self.minted.as_mut() {
                    m.late.plan_saved.insert(x, (path.to_path_buf(), digest));
                }
                super::SaveResult::Saved
            }
            Err(e) => super::SaveResult::Failed(super::save_failed(
                &path.display().to_string(),
                &e.to_string(),
            )),
        }
    }

    /// T-KE-23: the resume line of Part 3, while at least one counted row is ticked and at
    /// least one is not, naming the first counted row not ticked in engraving order.
    pub fn resume_line(&self) -> Option<String> {
        let Some(Ok(groups)) = self.engrave_list() else {
            return None;
        };
        let counted: Vec<&EngraveRow> = groups
            .iter()
            .flat_map(|g| &g.rows)
            .filter(|r| !r.label && !r.md1)
            .collect();
        let ticked: Vec<bool> = counted.iter().map(|r| self.row_ticked(r)).collect();
        if !ticked.iter().any(|t| *t) {
            return None;
        }
        let next = counted.iter().zip(&ticked).find(|(_, t)| !**t)?.0;
        // No payload (T-KE-37): no resume line.
        if next.payload == 0 {
            return None;
        }
        Some(fill(
            if next.payload_count > 1 {
                texts::RESUME_Y
            } else {
                texts::RESUME
            },
            &[
                ("<x>", &next.payload.to_string()),
                ("<k>", &next.card_no.to_string()),
                ("<N>", &next.of.to_string()),
                ("<the row's title>", &next.title),
            ],
        ))
    }

    /// T-KE-24 for the kit `kit` when it is complete (E6-4 item 4).
    pub fn kit_complete(&self, kit: usize) -> Option<String> {
        let m = self.minted.as_ref()?;
        let Some(Ok(groups)) = self.engrave_list() else {
            return None;
        };
        kit_complete_line(kit, &groups, &self.seed_rows(), &m.late.engraved)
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
        let mut rows = seed_rows(
            &m.stdout,
            &step5.cards,
            &self.kit_titles(),
            &sitting_made,
            phone.as_deref(),
        );
        for r in &mut rows {
            r.ticked = m.late.seeds.contains(&(r.kit, r.name.clone()));
        }
        rows
    }

    /// Tick or untick the Part 1 row `kit`, `name`; a row this list does not hold is ignored.
    /// Part 1's ticks change nothing else (E6-7 item 4).
    pub fn set_seed_ticked(&mut self, kit: Option<usize>, name: &str, on: bool) {
        if !self
            .seed_rows()
            .iter()
            .any(|r| r.kit == kit && r.name == name)
        {
            return;
        }
        let Some(m) = self.minted.as_mut() else {
            return;
        };
        let key = (kit, name.to_owned());
        if on {
            m.late.seeds.insert(key);
        } else {
            m.late.seeds.remove(&key);
        }
    }

    /// The Part 4 choice.
    pub fn end_choice(&self) -> Option<EndChoice> {
        self.minted.as_ref().and_then(|m| m.late.end)
    }

    /// Choose Part 4's ending.
    pub fn set_end_choice(&mut self, c: EndChoice) {
        if let Some(m) = self.minted.as_mut() {
            m.late.end = Some(c);
        }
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
        if m.late.md1 == on
            || md1_strings(&m.stdout).is_empty()
            || m.late.engraved.iter().any(|(_, s)| s != LABEL_STRING)
        {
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
                self.sitting.closing.note =
                    Some(format!("Could not update the kit inventory ({e})."));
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

    /// Give step 7 another range picker (tests: a fixed one).
    pub fn set_range_picker(&mut self, picker: Arc<dyn RangePicker>) {
        self.range_picker = picker;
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
        let Some(m) = self.minted.as_ref() else {
            return Vec::new();
        };
        // E6-8 item 1: the md1 card has blocks only when it is ticked.
        self.all_string_rows()
            .into_iter()
            .filter(|r| !r.md1 || m.late.engraved.contains(&(r.kit, r.string.clone())))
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

    /// Tick or untick every string of the card row (`kit`, `string` its first string) of
    /// step 6's list (E6-3 item 5, E6-14 item 7).
    pub fn set_card_engraved(&mut self, kit: usize, string: &str, on: bool) {
        let Some(Ok(groups)) = self.engrave_list() else {
            return;
        };
        let Some(row) = groups
            .iter()
            .flat_map(|g| &g.rows)
            .find(|r| r.kit == kit && r.string == string)
        else {
            return;
        };
        let changed = row.strings.iter().any(|s| self.engraved(kit, s) != on);
        let counted = !row.label && !row.md1;
        for s in &row.strings {
            self.set_engraved(kit, s, on);
        }
        // E6-7 item 3: ticking or unticking a counted row of Part 3 clears the Part 4 choice.
        if changed
            && counted
            && let Some(m) = self.minted.as_mut()
        {
            m.late.end = None;
        }
    }

    /// Whether every string of the card `row` is ticked.
    pub fn row_ticked(&self, row: &EngraveRow) -> bool {
        row.strings.iter().all(|s| self.engraved(row.kit, s))
    }

    /// Whether the row (`kit`, `string`) is ticked "Engraved".
    pub fn engraved(&self, kit: usize, string: &str) -> bool {
        self.minted
            .as_ref()
            .is_some_and(|m| m.late.engraved.contains(&(kit, string.to_owned())))
    }

    /// Tick or untick the row (`kit`, `string`) of step 6. A row this list does not hold is
    /// ignored. Ticking a row again ends its "misengraved" mark.
    pub fn set_engraved(&mut self, kit: usize, string: &str, on: bool) {
        if !self
            .all_string_rows()
            .iter()
            .any(|r| r.kit == kit && r.string == string)
        {
            return;
        }
        let key = (kit, string.to_owned());
        let picker = Arc::clone(&self.range_picker);
        let Some(m) = self.minted.as_mut() else {
            return;
        };
        if on {
            m.late.engraved.insert(key.clone());
            m.late.misengraved.remove(&key);
        } else {
            m.late.engraved.remove(&key);
            // An unticked plate may be engraved again: its spot-check starts again (C9-4 item 4).
            if m.late.spot.contains_key(&key) {
                m.late
                    .spot
                    .insert(key, SpotBlock::new(pick_ranges(string, &*picker)));
            }
        }
    }

    /// Step 6 is done: its list is built, every counted row of Parts 1 and 3 is ticked and
    /// Part 4 has a choice (E6-4 item 7).
    pub(super) fn engrave_done(&self) -> bool {
        if self.has_copy_checks() {
            return self.backups_complete();
        }
        let Some(m) = self.minted.as_ref() else {
            return false;
        };
        match self.engrave_list() {
            Some(Ok(groups)) => {
                rows_done(&groups, &m.late.engraved)
                    && self.seed_rows().iter().all(|r| r.ticked)
                    && m.late.end.is_some()
            }
            _ => false,
        }
    }

    /// Step 7's Part 2 rows (C9-5 item 3) and whether T-CE-52 shows.
    pub fn closing_checklist(&self) -> (Vec<ClosingRow>, bool) {
        let Some(m) = self.minted.as_ref() else {
            return (Vec::new(), false);
        };
        let (mut lines, left_out) = closing_rows(&m.stdout);
        if self.backups_complete() {
            lines.retain(|l| !l.starts_with("`verify --keys` is part of minting for every card"));
        }
        let paper = self.paper_backups();
        let rows = lines
            .into_iter()
            .map(|line| {
                let display = if paper {
                    paper_checklist_line(&line)
                } else {
                    line.clone()
                };
                ClosingRow {
                    ticked: m.late.closing.contains(&line),
                    tick_name: format!("{display}, {}", texts::CLOSING_DONE),
                    display,
                    role_table: if is_card_check(&line) {
                        role_table(&m.stdout)
                    } else {
                        Vec::new()
                    },
                    note: if paper && is_card_check(&line) {
                        super::texts::PAPER_CARD_CHECK_NOTE
                    } else {
                        card_check_note(&line)
                    },
                    line,
                }
            })
            .collect();
        (rows, left_out)
    }

    /// Tick or untick a line of step 7's Part 2.
    pub fn set_closing_tick(&mut self, line: &str, on: bool) {
        if !self.closing_checklist().0.iter().any(|r| r.line == line) {
            return;
        }
        let Some(m) = self.minted.as_mut() else {
            return;
        };
        if on {
            m.late.closing.insert(line.to_owned());
        } else {
            m.late.closing.remove(line);
        }
    }

    /// The spot-check ranges are chosen when step 7 first opens for the card.
    pub(super) fn ensure_spot(&mut self) {
        let rows: Vec<EngraveRow> = self
            .engrave_rows()
            .into_iter()
            .filter(|r| !r.label)
            .collect();
        let picker = Arc::clone(&self.range_picker);
        let Some(m) = self.minted.as_mut() else {
            return;
        };
        for r in rows {
            let key = (r.kit, r.string.clone());
            m.late
                .spot
                .entry(key)
                .or_insert_with(|| SpotBlock::new(pick_ranges(&r.string, &*picker)));
        }
    }

    /// Step 7's Part 3 blocks, one per row of step 6's list but the label plate's.
    pub fn spot_rows(&self) -> Vec<SpotRowView> {
        if self.has_copy_checks() {
            return Vec::new();
        }
        let Some(m) = self.minted.as_ref() else {
            return Vec::new();
        };
        self.engrave_rows()
            .into_iter()
            .filter(|r| !r.label)
            .filter_map(|r| {
                let key = (r.kit, r.string.clone());
                let b = m.late.spot.get(&key)?;
                let ranges = b
                    .ranges
                    .iter()
                    .enumerate()
                    .map(|(i, (a, z))| SpotRangeView {
                        first: *a,
                        last: *z,
                        label: fill(
                            texts::SPOT_FIELD,
                            &[
                                ("<plate title>", &r.title),
                                ("<A>", &a.to_string()),
                                ("<B>", &z.to_string()),
                            ],
                        ),
                        typed: b.typed[i].clone(),
                        state: b.state[i],
                    })
                    .collect();
                Some(SpotRowView {
                    kit: r.kit,
                    string: r.string.clone(),
                    ranges,
                    whole_label: b
                        .whole_shown()
                        .then(|| fill(texts::SPOT_WHOLE_FIELD, &[("<plate title>", &r.title)])),
                    whole_typed: b.whole_typed.clone(),
                    whole: b.whole,
                    matched: b.matched,
                    misengraved: m
                        .late
                        .misengraved
                        .contains(&key)
                        .then(|| fill(texts::SPOT_ONE_CHAR, &[("<plate title>", &r.title)])),
                    title: r.title,
                })
            })
            .collect()
    }

    /// Type into range `i` of the row (`kit`, `string`)'s block. A text of exactly 4
    /// characters (spaces removed) that differs counts as a mismatch, the second one showing
    /// the whole-plate field; a match is final.
    pub fn set_spot_range_text(&mut self, kit: usize, string: &str, i: usize, typed: &str) {
        let key = (kit, string.to_owned());
        let Some(b) = self.minted.as_mut().and_then(|m| m.late.spot.get_mut(&key)) else {
            return;
        };
        let Some(&(start, _)) = b.ranges.get(i) else {
            return;
        };
        b.typed[i] = typed.to_owned();
        if b.state[i] == RangeState::Matched {
            return;
        }
        if range_matches(string, start, typed) {
            b.state[i] = RangeState::Matched;
        } else if normalise(typed).chars().count() == 4 {
            b.misses[i] = (b.misses[i] + 1).min(2);
            b.state[i] = if b.misses[i] >= 2 {
                RangeState::DiffersTwice
            } else {
                RangeState::Differs
            };
        }
        b.matched =
            b.state.iter().all(|s| *s == RangeState::Matched) || b.whole == WholeState::Matched;
    }

    /// Type into the whole-plate field of the row (`kit`, `string`)'s block, once a range has
    /// missed twice. A text at least as long as the plate (spaces removed) is judged: 0
    /// differing characters matches; exactly 1 clears the row's step 6 tick, marks it
    /// misengraved and resets its block with new ranges; 2 or more keep the block.
    pub fn set_spot_whole_text(&mut self, kit: usize, string: &str, typed: &str) {
        let key = (kit, string.to_owned());
        let picker = Arc::clone(&self.range_picker);
        // The card that holds the string (E6-8 item 3), and whether it is a counted row.
        let (card, counted) = match self.engrave_list() {
            Some(Ok(groups)) => groups
                .iter()
                .flat_map(|g| &g.rows)
                .find(|r| r.kit == kit && r.strings.iter().any(|s| s == string))
                .map_or_else(
                    || (vec![string.to_owned()], true),
                    |r| (r.strings.clone(), !r.label && !r.md1),
                ),
            _ => (vec![string.to_owned()], true),
        };
        let Some(m) = self.minted.as_mut() else {
            return;
        };
        let Some(b) = m.late.spot.get_mut(&key) else {
            return;
        };
        if !b.whole_shown() {
            return;
        }
        b.whole_typed = typed.to_owned();
        if normalise(typed).chars().count() < string.chars().count() {
            return;
        }
        match whole_diff(string, typed) {
            0 => {
                b.whole = WholeState::Matched;
                b.matched = true;
            }
            1 => {
                // Exactly one differing character clears the tick of the card that holds the
                // string, and the Part 4 choice with it; every block of the card's strings
                // starts again with new ranges and empty fields.
                m.late.misengraved.insert(key);
                for s in &card {
                    let k = (kit, s.clone());
                    m.late.engraved.remove(&k);
                    m.late
                        .spot
                        .insert(k, SpotBlock::new(pick_ranges(s, &*picker)));
                }
                if counted {
                    m.late.end = None;
                }
            }
            n => b.whole = WholeState::Differs(n),
        }
    }

    /// Step 7 is done (C9-5 item 5): every Part 2 tick, every Part 3 block matched and, for
    /// Build my own, the exchange complete.
    pub(super) fn closing_done(&self) -> bool {
        if self.minted.is_none() {
            return false;
        }
        let (rows, _) = self.closing_checklist();
        let spots = self.spot_rows();
        let rows_list = self.engrave_rows().into_iter().filter(|r| !r.label).count();
        closing_is_done(
            rows.iter().all(|r| r.ticked),
            self.backups_complete()
                || (spots.len() == rows_list && spots.iter().all(|s| s.matched)),
            self.entry != super::Entry::BuildMyOwn || self.exchange_complete(),
        )
    }

    /// The step record of this Minted card (C9-20 item 6); `None` with no card.
    pub fn step_record(&self) -> Option<StepRecord> {
        let m = self.minted.as_ref()?;
        let l = &m.late;
        Some(StepRecord {
            engraved: l.engraved.iter().cloned().collect(),
            closing: l.closing.iter().cloned().collect(),
            spot: l
                .spot
                .iter()
                .map(|((kit, s), b)| (*kit, s.clone(), b.clone()))
                .collect(),
            k: l.k,
            e: l.e,
            tip: l.tip,
            seats: l.seats.clone(),
            first_address: l.first_address,
            live: l.live,
            done: [0u8, 1, 2, 3].map(|i| self.step_done(self.first_late() + i)),
            misengraved: l.misengraved.iter().cloned().collect(),
            seeds: l.seeds.iter().cloned().collect(),
            md1: l.md1,
            end: l.end,
            card_checked: l.card_checked,
        })
    }

    /// Whether a spot-check found a misengraved plate not ticked again (steps 6 and 7 need
    /// attention).
    pub(super) fn misengraved(&self) -> bool {
        self.minted
            .as_ref()
            .is_some_and(|m| !m.late.misengraved.is_empty())
    }
}
