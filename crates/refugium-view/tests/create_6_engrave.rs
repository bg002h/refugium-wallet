//! Create step 6 "Engrave" as the engraving workflow (SPEC_create_6_engrave, S4): the model
//! rows. Each test function carries its TRACE or plan row name (`c6e_` and `c6ep_`).
//! Fixtures are in `support/c69.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/c69.rs"]
mod c69;
#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
#[allow(dead_code)]
mod support;

use c69::preset_minted;
use refugium_view::create::CreateModel;
use refugium_view::create::late::EngraveRow;

/// The card rows of step 6's list, in order.
fn card_rows(m: &CreateModel) -> Vec<EngraveRow> {
    m.engrave_list()
        .expect("a card")
        .expect("the list is built")
        .into_iter()
        .flat_map(|g| g.rows)
        .collect()
}

#[test]
fn c6e_rows_per_card() {
    let mut m = preset_minted();
    let rows = card_rows(&m);
    let titles: Vec<&str> = rows.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Ann's kit, the card",
            "Ann's kit, key P",
            "Ben's kit, the card",
            "Ben's kit, key B",
        ]
    );
    // Key P's two strings are one row; ticking it adds both to "engraved".
    let key_p = &rows[1];
    assert_eq!(
        key_p.strings.iter().map(String::len).collect::<Vec<_>>(),
        [111, 108]
    );
    assert_eq!(key_p.string, key_p.strings[0]);
    assert!(!m.row_ticked(key_p));
    m.set_card_engraved(key_p.kit, &key_p.string, true);
    assert!(m.row_ticked(key_p));
    let saved = m.step_record().unwrap().engraved;
    for s in &key_p.strings {
        assert!(saved.contains(&(key_p.kit, s.clone())), "{s}");
    }
    assert_eq!(saved.len(), 2, "only the card's strings are ticked");
    // One tick each: ticking one row leaves the others unticked.
    for r in rows.iter().filter(|r| r.string != key_p.string) {
        assert!(!m.row_ticked(r), "{}", r.title);
    }
    // No Part 3 title holds the word "plate".
    assert!(rows.iter().all(|r| !r.title.contains("plate")));
    assert_eq!(
        rows[1].tick_name(),
        "Ann's kit, key P, Engraved",
        "the tick's accessible name"
    );
}

#[test]
fn c6e_card_copies() {
    let mut m = preset_minted();
    let rows = card_rows(&m);
    let numbers: Vec<(usize, usize)> = rows.iter().map(|r| (r.card_no, r.of)).collect();
    assert_eq!(numbers, [(1, 4), (2, 4), (3, 4), (4, 4)]);
    let titles: Vec<&str> = rows.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Ann's kit, the card",
            "Ann's kit, key P",
            "Ben's kit, the card",
            "Ben's kit, key B",
        ]
    );
    // The two card copies are cards 1 and 3: the same strings, each its own row and tick.
    assert_eq!(rows[0].strings, rows[2].strings);
    assert_ne!(rows[0].kit, rows[2].kit);
    m.set_card_engraved(rows[0].kit, &rows[0].string, true);
    assert!(m.row_ticked(&rows[0]));
    assert!(!m.row_ticked(&rows[2]), "Ben's copy is its own tick");
    m.set_card_engraved(rows[2].kit, &rows[2].string, true);
    assert!(m.row_ticked(&rows[2]));
    m.set_card_engraved(rows[0].kit, &rows[0].string, false);
    assert!(!m.row_ticked(&rows[0]));
    assert!(m.row_ticked(&rows[2]));
}
