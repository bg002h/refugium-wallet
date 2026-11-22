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

use c69::{bmo_minted, extras_minted, preset_minted};
use refugium_view::create::late::{
    EndChoice, EngraveRow, PlateSource, SeedRow, engrave_groups, kit_complete_line, seed_rows,
};
use refugium_view::create::{CreateModel, RailStatus};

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

/// Tick every counted row of Parts 1 and 3 of `m` (the helper tick_all of E6-15 does this and
/// chooses T-KE-27; here the choice is the caller's).
fn tick_counted(m: &mut CreateModel) {
    for r in card_rows(m) {
        m.set_card_engraved(r.kit, &r.string, true);
    }
    for r in m.seed_rows() {
        m.set_seed_ticked(r.kit, &r.name, true);
    }
}

/// The kit lines of a Build my own card: the Creator Alice's kit and the heir Bob's, as mr
/// prints a kit's header and its `ms1 plates`, `root plates` and `mk1 plates` lines.
fn bmo_lines(creator_ms1: &str, heir_ms1: &str, roots: Option<&str>) -> Vec<String> {
    let mut v = vec![
        "kit creator (creator):".to_owned(),
        format!("  ms1 plates: {creator_ms1}"),
    ];
    if let Some(r) = roots {
        v.push(format!(
            "  root plates: {r} (kept apart from the card and from these notes)"
        ));
    }
    v.extend([
        "  mk1 plates: seat @1".to_owned(),
        "kit heir1 (heir):".to_owned(),
        format!("  ms1 plates: {heir_ms1}"),
        "  mk1 plates: seat @0".to_owned(),
    ]);
    v
}

fn titles_of(row: &SeedRow) -> (&str, &str) {
    (row.title.as_str(), row.hint.as_str())
}

#[test]
fn c6e_seed_rows_bmo() {
    let m = bmo_minted();
    let cards = m.step5().unwrap().cards;
    let titles = vec![
        ("creator".to_owned(), "Alice".to_owned()),
        ("heir1".to_owned(), "Bob".to_owned()),
    ];
    assert_eq!(cards[0].title, "Alice's kit");
    assert_eq!(cards[1].title, "Bob's kit");
    // A drawn seed B and root 1 in Alice's kit, a record seed D in Bob's kit.
    let lines = bmo_lines("seed B", "seed D", Some("root 1"));
    let rows = seed_rows(&lines, &cards, &titles, &|l: &str| l == "B", None);
    let got: Vec<(&str, &str)> = rows.iter().map(titles_of).collect();
    assert_eq!(
        got,
        [
            ("Seed B plate, Alice's kit", "engraved in the seed sitting"),
            ("Seed D plate, Bob's kit", "engraved by Bob"),
            ("Root 1 plate, Alice's kit", "engraved in the seed sitting"),
        ]
    );
    let names: Vec<(Option<usize>, &str)> = rows.iter().map(|r| (r.kit, r.name.as_str())).collect();
    assert_eq!(
        names,
        [
            (Some(0), "seed B"),
            (Some(1), "seed D"),
            (Some(0), "root 1")
        ]
    );
    assert_eq!(rows[0].tick_name, "Seed B plate, Alice's kit, Engraved");
    // Order: seeds by letter A to P (two kits naming one letter: kit order), roots by number.
    let lines = bmo_lines("seed D, seed A", "seed D", Some("root 2, root 1"));
    let rows = seed_rows(&lines, &cards, &titles, &|_: &str| false, None);
    let got: Vec<&str> = rows.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(
        got,
        [
            "Seed A plate, Alice's kit",
            "Seed D plate, Alice's kit",
            "Seed D plate, Bob's kit",
            "Root 1 plate, Alice's kit",
            "Root 2 plate, Alice's kit",
        ]
    );
}

#[test]
fn c6ep_hint_no_holder() {
    // T-KE-07: a plain "Kit" card (a kit with no row title) has the holder "its holder".
    let plain = refugium_view::create::kits::KitCard {
        token: "heir1".to_owned(),
        title: "Kit".to_owned(),
        plain: true,
        role: "heir".to_owned(),
        ..Default::default()
    };
    let m = bmo_minted();
    let mut cards = m.step5().unwrap().cards;
    cards[1] = plain;
    let titles = vec![("creator".to_owned(), "Alice".to_owned())];
    let lines = bmo_lines("seed B", "seed D", None);
    let rows = seed_rows(&lines, &cards, &titles, &|l: &str| l == "B", None);
    let d = rows.iter().find(|r| r.name == "seed D").expect("seed D");
    assert_eq!(d.title, "Seed D plate, Kit");
    assert_eq!(d.hint, "engraved by its holder");
}

#[test]
fn c6e_seed_rows_count() {
    let mut m = preset_minted();
    assert_eq!(
        refugium_view::create::END_WIPED,
        "wipe payload written; SeedHammer unplugged and in your custody"
    );
    let seeds = m.seed_rows();
    assert_eq!(
        seeds.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(),
        ["Seed B plate, Ann's kit", "Seed P plate, Ben's kit"]
    );
    for r in card_rows(&m) {
        m.set_card_engraved(r.kit, &r.string, true);
    }
    m.set_end_choice(EndChoice::Wiped);
    assert_eq!(m.end_choice(), Some(EndChoice::Wiped));
    // Every Part 3 row ticked and T-KE-27 chosen, no Part 1 row ticked: not done.
    assert_eq!(m.rail()[5].status, RailStatus::None);
    // One Part 1 row unticked: step 6 not done and step 7 locked.
    m.set_seed_ticked(seeds[0].kit, &seeds[0].name, true);
    assert!(m.seed_rows()[0].ticked && !m.seed_rows()[1].ticked);
    assert_ne!(m.rail()[5].status, RailStatus::Done);
    assert!(!m.open_step(7), "step 7 is locked");
    // Ticking it makes step 6 done.
    m.set_seed_ticked(seeds[1].kit, &seeds[1].name, true);
    assert_eq!(m.rail()[5].status, RailStatus::Done);
    assert!(m.open_step(7));
    // No Part 4 choice: not done.
    let mut m2 = preset_minted();
    tick_counted(&mut m2);
    assert_eq!(m2.end_choice(), None);
    assert_ne!(m2.rail()[5].status, RailStatus::Done, "no Part 4 choice");
    m2.set_end_choice(EndChoice::Failed);
    assert_eq!(m2.rail()[5].status, RailStatus::Done);
}

#[test]
fn c6e_extra_plates_listed() {
    let mut m = extras_minted();
    let groups = m.engrave_list().unwrap().unwrap();
    let extra = groups
        .iter()
        .find(|g| g.title == "Extra mk1 plates")
        .expect("the group T-KE-18");
    let titles: Vec<&str> = extra.rows.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Extra mk1 plate for seat @0", "Extra mk1 plate for seat @1"]
    );
    assert!(
        std::ptr::eq(groups.last().unwrap(), extra),
        "after the last kit"
    );
    // Counted for Done: every other row ticked, the extras not: not done.
    for r in card_rows(&m) {
        if !extra.rows.iter().any(|x| x.title == r.title) {
            m.set_card_engraved(r.kit, &r.string, true);
        }
    }
    for r in m.seed_rows() {
        m.set_seed_ticked(r.kit, &r.name, true);
    }
    m.set_end_choice(EndChoice::Wiped);
    assert_ne!(
        m.rail()[m.first_late_step() as usize - 1].status,
        RailStatus::Done
    );
    for x in &extra.rows {
        m.set_card_engraved(x.kit, &x.string, true);
    }
    m.set_end_choice(EndChoice::Wiped);
    assert_eq!(
        m.rail()[m.first_late_step() as usize - 1].status,
        RailStatus::Done
    );
}

#[test]
fn c6e_untick_clears_end() {
    let mut m = preset_minted();
    tick_counted(&mut m);
    m.set_end_choice(EndChoice::Wiped);
    assert_eq!(m.rail()[5].status, RailStatus::Done);
    // A Part 3 row unticked: no Part 4 choice, step 6 not done.
    let rows = card_rows(&m);
    m.set_card_engraved(rows[3].kit, &rows[3].string, false);
    assert_eq!(m.end_choice(), None);
    assert_ne!(m.rail()[5].status, RailStatus::Done);
    // T-KE-27 chosen with card 4 unticked, then card 4 ticked: no Part 4 choice.
    m.set_end_choice(EndChoice::Wiped);
    assert_eq!(m.end_choice(), Some(EndChoice::Wiped));
    m.set_card_engraved(rows[3].kit, &rows[3].string, true);
    assert_eq!(m.end_choice(), None);
    assert_ne!(m.rail()[5].status, RailStatus::Done);
    // A Part 1 row unticked keeps the choice.
    m.set_end_choice(EndChoice::Wiped);
    let seeds = m.seed_rows();
    m.set_seed_ticked(seeds[0].kit, &seeds[0].name, false);
    assert_eq!(m.end_choice(), Some(EndChoice::Wiped));
    m.set_seed_ticked(seeds[0].kit, &seeds[0].name, true);
    assert_eq!(m.end_choice(), Some(EndChoice::Wiped));
}

#[test]
fn c6e_step_record_keys() {
    let mut m = preset_minted();
    m.set_md1(true);
    assert!(m.md1_on(), "no Part 3 row is ticked: the switch turns on");
    tick_counted(&mut m);
    m.set_end_choice(EndChoice::Failed);
    let rec = m.step_record().unwrap();
    assert_eq!(
        rec.seeds,
        [
            (Some(0), "seed B".to_owned()),
            (Some(1), "seed P".to_owned())
        ]
    );
    assert!(rec.md1);
    assert_eq!(rec.end, Some(EndChoice::Failed));
    let v: serde_json::Value = serde_json::from_slice(&rec.to_bytes()).unwrap();
    assert_eq!(
        v["seeds"],
        serde_json::json!([[0, "seed B"], [1, "seed P"]])
    );
    assert_eq!(v["md1"], serde_json::json!(true));
    assert_eq!(v["end"], serde_json::json!("failed"));
    // The record reads back.
    let back = refugium_view::create::late::StepRecord::from_bytes(&rec.to_bytes()).unwrap();
    assert_eq!(back, rec);
    // "wiped" is T-KE-27's key; a phone wallet seed's plate is [null, "hot <C>"].
    let mut m = preset_minted();
    m.set_end_choice(EndChoice::Wiped);
    let v: serde_json::Value =
        serde_json::from_slice(&m.step_record().unwrap().to_bytes()).unwrap();
    assert_eq!(v["end"], serde_json::json!("wiped"));
    // A record without the three keys reopens with Part 1 unticked, md1 off, no choice and
    // step 6 not done.
    let mut v: serde_json::Value = serde_json::from_slice(&rec.to_bytes()).unwrap();
    for k in ["seeds", "md1", "end"] {
        v.as_object_mut().unwrap().remove(k);
    }
    let old = serde_json::to_vec(&v).unwrap();
    let mut m2 = preset_minted();
    m2.apply_step_record(Some(&old));
    assert!(m2.seed_rows().iter().all(|r| !r.ticked));
    assert!(!m2.md1_on());
    assert_eq!(m2.end_choice(), None);
    assert_ne!(m2.rail()[5].status, RailStatus::Done);
    // And the record with the keys reopens as saved.
    let mut m3 = preset_minted();
    m3.apply_step_record(Some(&rec.to_bytes()));
    assert!(m3.seed_rows().iter().all(|r| r.ticked));
    assert!(m3.md1_on());
    assert_eq!(m3.end_choice(), Some(EndChoice::Failed));
}

#[test]
fn c6e_handshake_line() {
    let m = preset_minted();
    let got: Vec<String> = card_rows(&m).into_iter().map(|r| r.handshake).collect();
    assert_eq!(
        got,
        [
            "Card 1 of 4: mr1, begins mr1q2qyy, ends 3q0s",
            "Card 2 of 4: mk1, begins mk1qplq0, ends 8pfq",
            "Card 3 of 4: mr1, begins mr1q2qyy, ends 3q0s",
            "Card 4 of 4: mk1, begins mk1qpe88, ends yfdq",
        ]
    );
}

#[test]
fn c6e_resume_line() {
    let mut m = preset_minted();
    assert_eq!(m.resume_line(), None, "nothing ticked: no resume line");
    let rows = card_rows(&m);
    for r in &rows[..2] {
        m.set_card_engraved(r.kit, &r.string, true);
    }
    let want = "Next: card 3 of 4, Ben's kit, the card. On the SeedHammer, start at card 3.";
    assert_eq!(m.resume_line().as_deref(), Some(want));
    // Saved and reopened: the same line.
    let bytes = m.step_record().unwrap().to_bytes();
    let mut again = preset_minted();
    again.apply_step_record(Some(&bytes));
    assert_eq!(again.resume_line().as_deref(), Some(want));
    // Every counted row ticked: no resume line.
    for r in &rows[2..] {
        m.set_card_engraved(r.kit, &r.string, true);
    }
    assert_eq!(m.resume_line(), None);
}

#[test]
fn c6e_kit_complete() {
    let mut m = preset_minted();
    let rows = card_rows(&m);
    let want = "Ann's kit is complete. Keep each kit apart from the others: never store an mk1 plate with its own seed's ms1 plate.";
    for r in rows.iter().filter(|r| r.kit == 0) {
        m.set_card_engraved(r.kit, &r.string, true);
    }
    assert_eq!(m.kit_complete(0), None, "Ann's seed plate is not ticked");
    let seed = m
        .seed_rows()
        .into_iter()
        .find(|r| r.owner == Some(0))
        .unwrap();
    m.set_seed_ticked(seed.kit, &seed.name, true);
    assert_eq!(m.kit_complete(0).as_deref(), Some(want));
    assert_eq!(m.kit_complete(1), None, "under Ann's kit only");
}

/// A plate source that gives the plates it holds.
#[derive(Debug)]
struct Plates(Vec<String>);

impl PlateSource for Plates {
    fn plates(&self, _card: &[String], _keys: &[String]) -> Result<Vec<String>, String> {
        Ok(self.0.clone())
    }
}

fn hot_lines(creator_ms1: &str, heir_ms1: &str) -> Vec<String> {
    [
        "kit creator (creator):".to_owned(),
        format!("  ms1 plates: {creator_ms1}"),
        "  mk1 plates: seat @0".to_owned(),
        "kit heir1 (heir):".to_owned(),
        format!("  ms1 plates: {heir_ms1}"),
        "  mk1 plates: seat @1".to_owned(),
    ]
    .to_vec()
}

#[test]
fn c6e_hot_kit_tiles() {
    use refugium_view::create::kits::{KitContext, read};
    use std::collections::BTreeSet;
    let ctx = KitContext {
        titles: vec![
            ("creator".to_owned(), "Alice".to_owned()),
            ("heir1".to_owned(), "Bob".to_owned()),
        ],
        seat_names: vec!["Alice".to_owned(), "Bob".to_owned()],
        seat_letters: vec![Some('B'), Some('D')],
    };
    let src = bmo_minted().finish_source().unwrap();
    let plates = Plates(vec![
        "@0=mk1aaaaaaaaaa mk1bbbbbbbbbb".to_owned(),
        "@1=mk1cccccccccc".to_owned(),
    ]);
    for (creator_ms1, heir_ms1, hot_kit, other_kit) in [
        ("seed B, hot child 24/5 of seed B", "none", 0, 1),
        ("seed B", "seed D, hot child 24/5 of seed D", 1, 0),
    ] {
        let lines = hot_lines(creator_ms1, heir_ms1);
        let cards = read(&lines, &ctx).cards;
        // The kit keeps its tiles: the card and the key (and its seed).
        assert!(cards.iter().all(|c| !c.plain), "{creator_ms1}: read plain");
        let groups = engrave_groups(&src, &cards, &plates, &[]).unwrap();
        let titles: Vec<&str> = groups[0].rows.iter().map(|r| r.title.as_str()).collect();
        assert_eq!(titles, ["Alice's kit, the card", "Alice's kit, key B"]);
        // Part 1 has the seed plates and the phone wallet seed's plate, once each.
        let seeds = seed_rows(&lines, &cards, &ctx.titles, &|_: &str| false, Some("D"));
        let phone: Vec<&SeedRow> = seeds.iter().filter(|r| r.name == "hot D").collect();
        assert_eq!(phone.len(), 1);
        assert_eq!(phone[0].title, "Phone wallet seed plate (HOT SEED D)");
        assert_eq!(phone[0].kit, None);
        assert_eq!(phone[0].owner, Some(hot_kit));
        assert_eq!(seeds.iter().filter(|r| r.name == "seed B").count(), 1);
        // Every other row of the kit ticked: T-KE-24 waits for the phone wallet seed's plate.
        let ticked_rows = |kit: usize, with_phone: bool| {
            let mut engraved: BTreeSet<(usize, String)> = BTreeSet::new();
            for r in groups.iter().flat_map(|g| &g.rows) {
                for s in &r.strings {
                    engraved.insert((r.kit, s.clone()));
                }
            }
            let mut seeds = seeds.clone();
            for r in &mut seeds {
                r.ticked = r.name != "hot D" || with_phone;
            }
            kit_complete_line(kit, &groups, &seeds, &engraved)
        };
        assert_eq!(ticked_rows(hot_kit, false), None, "waits for the phone row");
        assert!(ticked_rows(hot_kit, true).is_some());
        assert!(
            ticked_rows(other_kit, false).is_some(),
            "the other kit does not wait for the phone row"
        );
    }
    // A kit with no row title for its token reads plain: mr's panel, and step 6 is not done.
    let no_title = KitContext {
        titles: vec![("creator".to_owned(), "Alice".to_owned())],
        ..ctx.clone()
    };
    let lines = hot_lines("seed B", "none");
    let cards = read(&lines, &no_title).cards;
    assert!(cards[1].plain);
    assert!(engrave_groups(&src, &cards, &plates, &[]).is_err());
}

#[test]
fn c6ep_payload_counts() {
    let m = preset_minted();
    let p = m.payloads();
    assert_eq!(p.len(), 1);
    assert_eq!((p[0].x, p[0].y, p[0].cards, p[0].records), (1, 1, 4, 6));
    assert_eq!(p[0].counts, "4 cards, 6 records.");
}
