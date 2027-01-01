//! The list's rows and the made names (SPEC_gui_save_load_v0 SL-9).

use super::file::Clock;
use super::format::{
    Body, Item, KIND_BACKUP_STATUS, KIND_CARD_DIGEST, KIND_CARD_TEXT, KIND_CREATE_DRAFT,
    KIND_KIT_NOTES, KIND_MINT_REPLAY, KIND_MINT_REPLAY_SET_END, KIND_NAME, KIND_WALK_INPUT,
    KIND_WALK_RECORD, KIND_WALLET_STATE, Record,
};
use super::texts::KIND_MINTED_UNENGRAVED;
use crate::create::a10::KitsStatus;
use crate::create::walk::{WalkInput, WalkRecord};
use crate::create::{CreateModel, MintReplay};
use crate::restore::RestoreModel;

/// The item kind of a Create draft (D-5).
pub(super) const ITEM_KIND_CREATE: u8 = 1;
/// The item kind of a Restore draft (D-5).
pub(super) const ITEM_KIND_RESTORE: u8 = 2;
/// The item kind of a finished setup (D-5).
pub(super) const ITEM_KIND_SETUP: u8 = 3;

/// One row of the list (SL-9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemRow {
    /// The item's id.
    pub id: [u8; 16],
    /// Its name.
    pub name: String,
    /// "Create draft", "Restore draft", "Finished setup" or "Minted Refugium, can continue".
    pub kind: &'static str,
    /// A draft's `"Step <n>: <title>"`.
    pub step: Option<String>,
    /// "Last saved YYYY-MM-DD HH:MM", local time.
    pub last_saved: String,
    /// The row has Delete.
    pub deletable: bool,
}

/// `YYYY-MM-DD HH:MM` of Unix second `at` in the computer's local time: `at`
/// plus the offset in force at `at` itself, so a summer date reads its own
/// offset. A time beyond the calendar reads as the epoch.
fn local_time(clock: &dyn Clock, at: u64) -> String {
    let shifted = i64::try_from(at)
        .unwrap_or(i64::MAX)
        .saturating_add(i64::from(clock.utc_offset_secs(at)));
    chrono::DateTime::from_timestamp(shifted, 0)
        .unwrap_or_default()
        // not words: a chrono format; `local_date` cuts its first 10 bytes.
        .format("%Y-%m-%d %H:%M")
        .to_string()
}

/// `YYYY-MM-DD` of Unix second `at` in the computer's local time.
pub(super) fn local_date(clock: &dyn Clock, at: u64) -> String {
    local_time(clock, at)[..10].to_owned()
}

/// The date a made name ends with, when `name` ends with ", started " and a
/// date `YYYY-MM-DD`.
pub(super) fn started_of(name: &str) -> Option<&str> {
    let (_, date) = name.rsplit_once(", started ")?;
    let b = date.as_bytes();
    let shaped = b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        });
    shaped.then_some(date)
}

/// The text of `item`'s name record, when it has one.
fn name_record(item: &Item) -> Option<String> {
    item.records
        .iter()
        .find(|r| r.kind == KIND_NAME)
        .map(|r| String::from_utf8_lossy(&r.data).into_owned())
}

/// The draft record of a Create draft `item` that loads, with the model it loads into.
fn loaded_draft(item: &Item) -> Option<(Vec<u8>, CreateModel)> {
    if item.kind != ITEM_KIND_CREATE {
        return None;
    }
    let data = &item
        .records
        .iter()
        .find(|r| r.kind == KIND_CREATE_DRAFT)?
        .data;
    let mut model = CreateModel::new();
    model.from_draft(data).then(|| (data.clone(), model))
}

/// The name of a Create draft `item`: its name record as the file holds it,
/// else one made from its draft and the local date of its saved-at.
fn shown_name(item: &Item, draft: &[u8], clock: &dyn Clock) -> String {
    name_record(item)
        .unwrap_or_else(|| create_name(&create_entry(draft), &local_date(clock, item.saved_at)))
}

/// The name record to write for Create draft `item` (None: a new item) when it
/// is saved holding `draft`, `now` being the save's instant: the entry follows
/// the draft, the date stays the one the name already ends with (SL-9, D-16);
/// a name that does not end with such a date is written back as it is.
pub(super) fn name_to_write(
    item: Option<&Item>,
    draft: &[u8],
    clock: &dyn Clock,
    now: u64,
) -> Vec<u8> {
    let entry = create_entry(draft);
    let Some(item) = item else {
        return create_name(&entry, &local_date(clock, now)).into_bytes();
    };
    match item.records.iter().find(|r| r.kind == KIND_NAME) {
        None => create_name(&entry, &local_date(clock, item.saved_at)).into_bytes(),
        Some(r) => match std::str::from_utf8(&r.data).ok().and_then(started_of) {
            Some(date) => create_name(&entry, date).into_bytes(),
            None => r.data.clone(),
        },
    }
}

/// The name record to write for Restore draft `item` (None: a new item) saved at
/// `now`: the date stays the one the name already ends with (D-16); a name that
/// does not end with such a date is written back as it is.
pub(super) fn restore_name_to_write(item: Option<&Item>, clock: &dyn Clock, now: u64) -> Vec<u8> {
    let Some(item) = item else {
        return restore_name(&local_date(clock, now)).into_bytes();
    };
    match item.records.iter().find(|r| r.kind == KIND_NAME) {
        None => restore_name(&local_date(clock, item.saved_at)).into_bytes(),
        Some(r) => match std::str::from_utf8(&r.data).ok().and_then(started_of) {
            Some(date) => restore_name(date).into_bytes(),
            None => r.data.clone(),
        },
    }
}

/// One row, from the item's step `n` (a draft's) and the name shown.
fn row_of(
    item: &Item,
    name: String,
    kind: &'static str,
    step: Option<String>,
    clock: &dyn Clock,
) -> ItemRow {
    ItemRow {
        id: item.id,
        name,
        kind,
        step,
        last_saved: refugium_words::saveload::last_saved_2(local_time(clock, item.saved_at)),
        deletable: item.kind != ITEM_KIND_SETUP,
    }
}

/// A Create draft's row, when it loads.
fn create_row(item: &Item, clock: &dyn Clock) -> Option<ItemRow> {
    let (draft, model) = loaded_draft(item)?;
    let n = model.current_step();
    let rail = model.rail();
    let title = rail.get(usize::from(n).wrapping_sub(1))?.title;
    Some(row_of(
        item,
        shown_name(item, &draft, clock),
        refugium_words::saveload::CREATE_DRAFT,
        Some(refugium_words::saveload::step_2(n, title)),
        clock,
    ))
}

/// A Restore draft's row, when it loads.
fn restore_row(item: &Item, clock: &dyn Clock) -> Option<ItemRow> {
    let mut model = RestoreModel::new();
    if !model.from_draft(&item.records) {
        return None;
    }
    let n = model.current_step();
    let title = crate::restore::texts::STEP_TITLES.get(usize::from(n).wrapping_sub(1))?;
    let name = name_record(item).unwrap_or_else(|| restore_name(&local_date(clock, item.saved_at)));
    Some(row_of(
        item,
        name,
        refugium_words::saveload::RESTORE_DRAFT,
        Some(refugium_words::saveload::step_3(n, title)),
        clock,
    ))
}

/// What a finished setup that can continue keeps of its Mint (FIX_gui_reopen_unengraved D1).
#[derive(Clone, Debug)]
pub(super) struct Continuation {
    /// The Create draft record's bytes.
    pub(super) draft: Vec<u8>,
    /// The Mint replay record.
    pub(super) replay: MintReplay,
    /// The card text record's text: the card's strings, one per line.
    pub(super) card_text: String,
    /// The card digest record's text.
    pub(super) digest: String,
    /// The kit notes record's text.
    pub(super) kit_notes: String,
    /// The Open walk's input and record bytes, when the item holds exactly one of each.
    pub(super) walk: Option<(Vec<u8>, Vec<u8>)>,
    /// The `0x0011` record's bytes, when the item holds exactly one.
    pub(super) backup_status: Option<Vec<u8>>,
    /// The `0x0012` record's bytes, when the item holds exactly one.
    pub(super) wallet_state: Option<Vec<u8>>,
    /// The step Continue opens.
    pub(super) step: u8,
    /// That step's title.
    pub(super) title: &'static str,
}

/// The one record of `kind` in `item`; `None` when it holds none or several.
fn only_record(item: &Item, kind: u16) -> Option<&Record> {
    let mut all = item.records.iter().filter(|r| r.kind == kind);
    let first = all.next()?;
    all.next().is_none().then_some(first)
}

/// The item's Mint replay: exactly one record of the two replay kinds, and it reads.
fn replay_record(item: &Item) -> Option<MintReplay> {
    let mut all = item
        .records
        .iter()
        .filter(|r| [KIND_MINT_REPLAY, KIND_MINT_REPLAY_SET_END].contains(&r.kind));
    let first = all.next()?;
    if all.next().is_some() {
        return None;
    }
    MintReplay::from_bytes(first.kind, &first.data)
}

/// What `item` keeps for Continue, when it is a finished setup that can continue: exactly one
/// Create draft record that loads and exactly one valid Mint replay record, and it opens in
/// Restore as well (D1, D11).
pub(super) fn continuation(item: &Item) -> Option<Continuation> {
    if item.kind != ITEM_KIND_SETUP {
        return None;
    }
    let draft = only_record(item, KIND_CREATE_DRAFT)?.data.clone();
    let replay = replay_record(item)?;
    let mut model = CreateModel::new();
    if !model.from_draft(&draft) {
        return None;
    }
    if !RestoreModel::new().from_setup(&item.records) {
        return None;
    }
    let card_text = String::from_utf8(only_record(item, KIND_CARD_TEXT)?.data.clone()).ok()?;
    let digest = String::from_utf8(only_record(item, KIND_CARD_DIGEST)?.data.clone()).ok()?;
    let kit_notes = String::from_utf8(only_record(item, KIND_KIT_NOTES)?.data.clone()).ok()?;
    let walk = only_record(item, KIND_WALK_INPUT)
        .zip(only_record(item, KIND_WALK_RECORD))
        .map(|(i, r)| (i.data.clone(), r.data.clone()));
    // A walk or a kit status that does not read here (a later release wrote it) is not continued
    // without it: the next save would drop it, and Receive's limits with it. Open in Restore
    // keeps every record as it is.
    if let Some((i, r)) = &walk
        && (WalkInput::from_bytes(i).is_none() || WalkRecord::from_bytes(r).is_none())
    {
        return None;
    }
    if only_record(item, KIND_BACKUP_STATUS)
        .is_some_and(|r| KitsStatus::from_bytes(&r.data).is_none())
    {
        return None;
    }
    // Continue opens the Open step, where the walk resumes (R35).
    let step = u8::try_from(model.rail().len()).ok()?;
    let title = model.rail().get(usize::from(step) - 1)?.title;
    Some(Continuation {
        draft,
        replay,
        card_text,
        digest,
        kit_notes,
        walk,
        backup_status: only_record(item, KIND_BACKUP_STATUS).map(|r| r.data.clone()),
        wallet_state: only_record(item, KIND_WALLET_STATE).map(|r| r.data.clone()),
        step,
        title,
    })
}

/// A finished setup's name as the list shows it.
pub(super) fn setup_display_name(item: &Item) -> String {
    name_record(item).unwrap_or_else(|| refugium_words::saveload::FINISHED_REFUGIUM.to_owned())
}

/// A finished setup's row, when it loads: Open only; a setup that can continue shows
/// its kind word and the step Continue opens.
fn setup_row(item: &Item, clock: &dyn Clock) -> Option<ItemRow> {
    RestoreModel::new()
        .from_setup(&item.records)
        .then_some(())?;
    let name = setup_display_name(item);
    if let Some(c) = continuation(item) {
        let step = refugium_words::saveload::step_4(c.step, c.title);
        return Some(row_of(
            item,
            name,
            KIND_MINTED_UNENGRAVED,
            Some(step),
            clock,
        ));
    }
    Some(row_of(
        item,
        name,
        refugium_words::saveload::FINISHED_REFUGIUM_2,
        None,
        clock,
    ))
}

/// The first network this program offers, other than this window's, that an item of the file is
/// for: the items in file order.
pub(super) fn foreign_network(body: &Body) -> Option<&'static str> {
    foreign_among(body, refugium_node::node::MAINNET)
}

/// [`foreign_network`] for a program that offers Bitcoin's main network or not.
pub fn foreign_among(body: &Body, mainnet: bool) -> Option<&'static str> {
    use refugium_node::node::Network;
    body.items.iter().find_map(|item| {
        let chain = match item.kind {
            ITEM_KIND_CREATE => only_record(item, KIND_CREATE_DRAFT)
                .and_then(|r| serde_json::from_slice::<serde_json::Value>(&r.data).ok())
                .and_then(|v| v.get("network")?.as_str().map(str::to_owned)),
            ITEM_KIND_RESTORE | ITEM_KIND_SETUP => {
                super::format::record_chain(&item.records).map(str::to_owned)
            }
            _ => None,
        }?;
        Network::offered(mainnet)
            .into_iter()
            .find(|n| *n != Network::session() && n.chain() == chain)
            .map(Network::label)
    })
}

/// Whether `body` holds a Create draft saved by an earlier version (SH-0): the
/// Open dialog says RF-G9 and nothing in the file changes.
pub(super) fn old_create_draft(body: &Body) -> bool {
    use crate::create::CreateModel;
    body.items.iter().any(|item| {
        item.kind == ITEM_KIND_CREATE
            && only_record(item, KIND_CREATE_DRAFT)
                .and_then(|r| CreateModel::draft_schema(&r.data))
                .is_some_and(|n| (1..crate::create::DRAFT_SCHEMA).contains(&n))
    })
}

/// Whether item `id` of `body` is a finished setup whose Create draft was saved by an earlier
/// version (SH-0, DS-23): it is not continued; the Open dialog says RF-G9b and
/// offers Open in Restore.
pub(super) fn old_setup(body: &Body, id: [u8; 16]) -> bool {
    use crate::create::CreateModel;
    body.items.iter().any(|item| {
        item.id == id
            && item.kind == ITEM_KIND_SETUP
            && only_record(item, KIND_CREATE_DRAFT)
                .and_then(|r| CreateModel::draft_schema(&r.data))
                .is_some_and(|n| (1..crate::create::DRAFT_SCHEMA).contains(&n))
    })
}

/// The rows of `body`'s items this build opens, in file order.
pub fn rows(body: &Body, clock: &dyn Clock) -> Vec<ItemRow> {
    placed_rows(body, clock).map(|(_, row)| row).collect()
}

/// Where in `body` the item of row `index` stands. An id does not say it: two items of one id
/// are two items, and one of them may have no row.
pub(super) fn place_of_row(body: &Body, clock: &dyn Clock, index: usize) -> Option<usize> {
    placed_rows(body, clock).nth(index).map(|(at, _)| at)
}

/// Each row with the place of its item in `body`.
fn placed_rows<'a>(
    body: &'a Body,
    clock: &'a dyn Clock,
) -> impl Iterator<Item = (usize, ItemRow)> + 'a {
    body.items.iter().enumerate().filter_map(|(at, item)| {
        let row = match item.kind {
            ITEM_KIND_CREATE => create_row(item, clock),
            ITEM_KIND_RESTORE => restore_row(item, clock),
            ITEM_KIND_SETUP => setup_row(item, clock),
            _ => None,
        };
        row.map(|row| (at, row))
    })
}

/// A Create draft's name: its entry and the date it was started.
pub fn create_name(entry: &str, started: &str) -> String {
    format!("{entry}, started {started}")
}

/// A Restore draft's name.
pub fn restore_name(started: &str) -> String {
    // not words: `started_of` reads it back from a saved file.
    format!("Restore, started {started}")
}

/// A finished setup's name: the first 8 characters of its set id.
pub fn setup_name(set_id: &str) -> String {
    refugium_words::saveload::refugium_2(set_id.chars().take(8).collect::<String>())
}

/// The records a Minted card makes of Create's work (SL-11), without the name:
/// the card's strings one per line, its digest and the kit notes, then the Create
/// draft as it is and the Mint replay record, all home tier 2; with the card's set
/// id. `None` while Create shows no Minted card.
pub fn setup_records(create: &CreateModel) -> Option<(String, Vec<Record>)> {
    let card = create.minted()?;
    let text = |kind, data: String| Record {
        kind,
        tier: 2,
        data: data.into_bytes(),
    };
    let replay = create.mint_replay()?;
    let mut records = vec![
        text(KIND_CARD_TEXT, card.strings.join("\n")),
        text(KIND_CARD_DIGEST, card.digest.clone()),
        text(KIND_KIT_NOTES, create.save_text()?),
        Record {
            kind: KIND_CREATE_DRAFT,
            tier: 2,
            data: create.to_draft(),
        },
        Record {
            kind: replay.kind(),
            tier: 2,
            data: replay.to_bytes(),
        },
    ];
    if let Some((input, record)) = create.walk_bytes() {
        for (kind, data) in [(KIND_WALK_INPUT, input), (KIND_WALK_RECORD, record)] {
            records.push(Record {
                kind,
                tier: 2,
                data,
            });
        }
    }
    // MOH A8: the records the accepted result wrote (kept across a reopen).
    for (kind, data) in [
        (KIND_BACKUP_STATUS, create.backup_status_record()),
        (KIND_WALLET_STATE, create.wallet_state_record()),
    ] {
        if let Some(data) = data {
            records.push(Record {
                kind,
                tier: 2,
                data: data.to_vec(),
            });
        }
    }
    super::format::tag_network(&mut records, 2);
    Some((card.set_id.clone(), records))
}

/// A Create draft's entry, from its saved draft.
pub fn create_entry(draft: &[u8]) -> String {
    let v: serde_json::Value = serde_json::from_slice(draft).unwrap_or_default();
    if v.get("entry").and_then(|e| e.as_str()) == Some("build_my_own") {
        // A Shape has no entry (SH-1a): the name follows the first refuge when it is a preset's
        // (triage Q-2, provisional), else "Build my own".
        let first = v
            .pointer("/plane/refuges/0/catalog")
            .and_then(|c| c.as_str())
            .and_then(|p| {
                crate::create::cards::preset_card(p, crate::dashboard::format::Dating::Unknown)
            });
        return first.map_or_else(
            || crate::create::menu::BMO_CARD_TITLE.to_owned(),
            |c| c.title,
        );
    }
    v.get("preset")
        .and_then(|p| p.as_str())
        .and_then(|p| {
            crate::create::cards::preset_card(p, crate::dashboard::format::Dating::Unknown)
        })
        .map_or_else(
            || refugium_words::saveload::CREATE_DRAFT_2.to_owned(),
            |c| c.title,
        )
}
