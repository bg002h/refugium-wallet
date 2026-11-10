//! P3 stub (architect names): the list's rows and the made names (SL-9).
use super::file::Clock;
use super::format::Body;

/// One row of the list (SL-9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemRow {
    /// The item's id.
    pub id: [u8; 16],
    /// Its name.
    pub name: String,
    /// "Create draft", "Restore draft" or "Finished setup".
    pub kind: &'static str,
    /// A draft's "Step <n>: <title>".
    pub step: Option<String>,
    /// "Last saved YYYY-MM-DD HH:MM", local time.
    pub last_saved: String,
    /// The row has Delete.
    pub deletable: bool,
}

/// The rows of `body`'s items this build opens, in file order.
pub fn rows(body: &Body, clock: &dyn Clock) -> Vec<ItemRow> {
    let _ = (body, clock);
    unimplemented!()
}

/// A Create draft's name.
pub fn create_name(entry: &str, started: &str) -> String {
    let _ = (entry, started);
    unimplemented!()
}

/// A Restore draft's name.
pub fn restore_name(started: &str) -> String {
    let _ = started;
    unimplemented!()
}

/// A finished setup's name.
pub fn setup_name(set_id: &str) -> String {
    let _ = set_id;
    unimplemented!()
}

/// A Create draft's entry, from its saved draft (stub: real, to check the title path).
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
