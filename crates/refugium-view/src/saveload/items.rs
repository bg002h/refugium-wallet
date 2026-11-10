//! The list's rows and the made names (SPEC_gui_save_load_v0 SL-9).

use super::file::Clock;
use super::format::{Body, Item, KIND_CREATE_DRAFT, KIND_NAME};
use crate::create::CreateModel;

/// The item kind of a Create draft (D-5).
const ITEM_KIND_CREATE: u8 = 1;

/// One row of the list (SL-9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemRow {
    /// The item's id.
    pub id: [u8; 16],
    /// Its name.
    pub name: String,
    /// "Create draft", "Restore draft" or "Finished setup".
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

/// The rows of `body`'s items this build opens, in file order.
pub fn rows(body: &Body, clock: &dyn Clock) -> Vec<ItemRow> {
    body.items
        .iter()
        .filter_map(|item| {
            let (draft, model) = loaded_draft(item)?;
            let n = model.current_step();
            let rail = model.rail();
            let title = rail.get(usize::from(n).wrapping_sub(1))?.title;
            Some(ItemRow {
                id: item.id,
                name: shown_name(item, &draft, clock),
                kind: "Create draft",
                step: Some(format!("Step {n}: {title}")),
                last_saved: format!("Last saved {}", local_time(clock, item.saved_at)),
                deletable: true,
            })
        })
        .collect()
}

/// A Create draft's name: its entry and the date it was started.
pub fn create_name(entry: &str, started: &str) -> String {
    format!("{entry}, started {started}")
}

/// A Restore draft's name.
pub fn restore_name(started: &str) -> String {
    format!("Restore, started {started}")
}

/// A finished setup's name: the first 8 characters of its set id.
pub fn setup_name(set_id: &str) -> String {
    format!("Setup {}", set_id.chars().take(8).collect::<String>())
}

/// A Create draft's entry, from its saved draft.
pub fn create_entry(draft: &[u8]) -> String {
    let v: serde_json::Value = serde_json::from_slice(draft).unwrap_or_default();
    if v.get("entry").and_then(|e| e.as_str()) == Some("build_my_own") {
        return crate::create::menu::BMO_CARD_TITLE.to_owned();
    }
    v.get("preset")
        .and_then(|p| p.as_str())
        .and_then(|p| {
            crate::create::cards::preset_card(p, crate::dashboard::format::Dating::Unknown)
        })
        .map_or_else(|| "Create draft".to_owned(), |c| c.title)
}
