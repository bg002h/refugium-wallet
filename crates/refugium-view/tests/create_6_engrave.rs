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

use c69::{
    bmo_minted as bmo_unchecked, extras_minted as extras_unchecked,
    preset_minted as preset_unchecked,
};

/// The fixtures Minted with step 5's card check ticked (C9-3 item 7): this file's rows are about
/// step 6 and later, which the card check opens.
fn checked(mut m: CreateModel) -> CreateModel {
    m.set_card_checked(true);
    m
}

fn preset_minted() -> CreateModel {
    checked(preset_unchecked())
}

fn bmo_minted() -> CreateModel {
    checked(bmo_unchecked())
}

fn extras_minted() -> CreateModel {
    checked(extras_unchecked())
}
use refugium_view::create::late::{
    EndChoice, EngraveRow, PlateSource, SeedRow, engrave_groups, kit_complete_line, payload_digest,
    plan_text, seed_rows,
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

/// Tick every counted row of Parts 1 and 3 of `m` (the helper tick_all of E6-15 does this and
/// chooses T-KE-27; here the choice is the caller's).
fn tick_counted(m: &mut CreateModel) {
    for r in card_rows(m).into_iter().filter(|r| !r.md1) {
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
        "@0=mk1qpzg69pqqsq mk1qpzg69ppsnz".to_owned(),
        "@1=mk1qpykrepqqspj".to_owned(),
    ]);
    for (creator_ms1, heir_ms1, hot_kit, other_kit) in [
        ("seed B, hot child 24/5 of seed B", "none", 0, 1),
        ("seed B", "seed D, hot child 24/5 of seed D", 1, 0),
    ] {
        let lines = hot_lines(creator_ms1, heir_ms1);
        let cards = read(&lines, &ctx).cards;
        // The kit keeps its tiles: the card and the key (and its seed).
        assert!(cards.iter().all(|c| !c.plain), "{creator_ms1}: read plain");
        let groups = engrave_groups(&src, &cards, &plates, &[], false).unwrap();
        let titles: Vec<&str> = groups[0].rows.iter().map(|r| r.title.as_str()).collect();
        assert_eq!(titles, ["Alice's kit, the card", "Alice's kit, key B"]);
        // The kit's card and key rows are in the plan.
        let all: Vec<&EngraveRow> = groups.iter().flat_map(|g| &g.rows).collect();
        let plan = plan_text("0310ff03286dd846", 1, 1, &all).unwrap();
        assert!(plan.contains("\ncard 1 mr1\n"), "{plan}");
        assert!(
            plan.contains("\ncard 2 mk1\nrecord mk1qpzg69pqqsq\nrecord mk1qpzg69ppsnz\n"),
            "{plan}"
        );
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
    assert!(engrave_groups(&src, &cards, &plates, &[], false).is_err());
}

#[test]
fn c6ep_payload_counts() {
    let m = preset_minted();
    let p = m.payloads();
    assert_eq!(p.len(), 1);
    assert_eq!((p[0].x, p[0].y, p[0].cards, p[0].records), (1, 1, 4, 6));
    assert_eq!(p[0].counts, "4 cards, 6 records.");
}

/// The unsealed systemwide vectors of mnemonic-engrave at aa1bc2db
/// (`crates/me-cli/testdata/sysw_vectors.json`): the records and the digest of S-A, S-I, S-J,
/// copied from that file.
const S_I: &str = "md1fv9wjpqpqpm6jzzqqvqpdqnf4ztqq4gy99tzyzyzdv7xh9vpdwu3t7dhhesk2tl3";
const S_J: [&str; 8] = [
    "md1fv9wjpqpqpm6jzzqqvqpdqnf4ztqq4gy99tzyzyzdv7xh9vpdwu3t7dhhesk2tl3",
    "md1fv9wjpqg0yq82l0czvx85ae43vtfd26hsmngjecmqy44k2pgttqh74qwxlawq374",
    "md1fv9wjpqsp2026hh65xpvugtfhd9792zxgunymm0a82pdju6442q0jskj9gzfaqmz",
    "md1fe4dazspq3m67zzqqvzrs3pstucnf4ztqz4pk6ujgjycfn6zhs79nmzdp9frd6dzth6asfu2za4mwgfkg6",
    "md1yqpqqxqq8xtwhw4xwn4qh",
    "mk1qpzg69pqqsq3zg3ngj4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3kx98j76m4mjlwphf",
    "mk1qpzg69ppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg837pmkf3dpug2mmjtfel6x",
    "mk1qpykrepqqspjtpuhfqjc096gykrewjy6dgjcqpcy3zepaggqseet8ky6z2jxm56yh04m5mqslrmueekdmecm0js2h978k03jfvkwz2rxj8r8",
];

#[test]
fn c6e_payload_digest() {
    use mr_codec::sitting::sealed::{format_hash, public_data_hash};
    // Part 2 shows the digest of the plan's records.
    let m = preset_minted();
    let records: Vec<String> = card_rows(&m)
        .iter()
        .flat_map(|r| r.strings.clone())
        .collect();
    let refs: Vec<&str> = records.iter().map(String::as_str).collect();
    let want = format_hash(&public_data_hash(&refs, false));
    let p = m.payloads();
    assert_eq!(p[0].digest, want);
    assert_eq!(want.split(' ').count(), 8, "8 groups");
    assert!(want.split(' ').all(|g| g.len() == 4));
    assert_eq!(payload_digest(&records), want);
    // The unsealed systemwide vectors S-A, S-I and S-J.
    assert_eq!(
        payload_digest(&["text:48656c6c6f2c20576f726c6421".to_owned()]),
        "4071 0d02 20ed 3195 a4ad 0ba2 7c07 e1c4"
    );
    assert_eq!(
        payload_digest(&[S_I.to_owned()]),
        "753c 5936 da81 af0f 5df0 a732 4eb4 c83a"
    );
    let sj: Vec<String> = S_J.iter().map(|s| (*s).to_owned()).collect();
    assert_eq!(
        payload_digest(&sj),
        "2132 5069 9096 0fc4 897c 09c9 65d1 791a"
    );
}

/// The k-th distinct public string of 96 characters: `mk1` and bech32 characters only.
fn s96(prefix: &str, k: usize) -> String {
    const CHARSET: &[u8] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";
    let mut tail = String::new();
    let mut n = k;
    for _ in 0..4 {
        tail.push(char::from(CHARSET[n % 32]));
        n /= 32;
    }
    format!("{prefix}{tail}{}", "q".repeat(96 - prefix.len() - 4))
}

/// A plate source with `n` distinct mk1 strings of 96 characters for each seat.
fn many_plates(n: usize, seat1: usize) -> Plates {
    let seat = |j: usize, n: usize| {
        let strings: Vec<String> = (0..n).map(|i| s96("mk1", j * 1000 + i)).collect();
        format!("@{j}={}", strings.join(" "))
    };
    Plates(vec![seat(0, n), seat(1, seat1)])
}

#[test]
fn c6ep_resume_line_y_gt1() {
    use std::sync::Arc;
    let mut m = preset_minted();
    m.set_plate_source(Arc::new(many_plates(150, 150)));
    let rows = card_rows(&m);
    for r in &rows[..2] {
        m.set_card_engraved(r.kit, &r.string, true);
    }
    assert_eq!(
        m.resume_line().as_deref(),
        Some(
            "Next: kit payload 2, card 1 of 2, Ben's kit, the card. On the SeedHammer, with kit payload 2 loaded, start at card 1."
        )
    );
}

/// Step 7 opened on `m` with every counted row ticked and T-KE-27 chosen.
fn open_step7(m: &mut CreateModel) {
    tick_counted(m);
    m.set_end_choice(EndChoice::Wiped);
    assert!(m.open_step(m.first_late_step() + 1), "step 7 opens");
}

#[test]
fn c6e_spot_blocks_per_string() {
    // One block per string of each Part 3 card, in engraving order; an extra mk1 card's titled
    // "Extra mk1 plate for seat @0, string 1 of <m>".
    let mut m = extras_minted();
    let cards = card_rows(&m);
    open_step7(&mut m);
    let blocks = m.spot_rows();
    let want: Vec<(usize, String)> = cards
        .iter()
        .flat_map(|r| r.strings.iter().map(|s| (r.kit, s.clone())))
        .collect();
    let got: Vec<(usize, String)> = blocks.iter().map(|v| (v.kit, v.string.clone())).collect();
    assert_eq!(got, want);
    for (i, seat) in [0usize, 1].iter().enumerate() {
        let extra = cards
            .iter()
            .find(|r| r.title == format!("Extra mk1 plate for seat @{seat}"))
            .unwrap();
        let n = extra.strings.len();
        for (j, s) in extra.strings.iter().enumerate() {
            let v = blocks.iter().find(|v| &v.string == s).unwrap();
            assert_eq!(
                v.title,
                format!("Extra mk1 plate for seat @{seat}, string {} of {n}", j + 1),
                "extra {i}"
            );
        }
    }
    // The md1 card unticked has none.
    let mut m = preset_minted();
    m.set_md1(true);
    open_step7(&mut m);
    let md1 = card_rows(&m).pop().unwrap();
    assert!(md1.md1);
    let blocks = m.spot_rows();
    assert_eq!(blocks.len(), 6);
    assert!(blocks.iter().all(|v| !md1.strings.contains(&v.string)));
}

#[test]
fn c6ep_md1_string_title() {
    // The md1 card ticked has a block per string, titled T-KE-33.
    let mut m = preset_minted();
    m.set_md1(true);
    tick_counted(&mut m);
    let md1 = card_rows(&m).pop().unwrap();
    m.set_card_engraved(md1.kit, &md1.string, true);
    m.set_end_choice(EndChoice::Wiped);
    assert!(m.open_step(m.first_late_step() + 1));
    let n = md1.strings.len();
    for (i, s) in md1.strings.iter().enumerate() {
        let v = m.spot_rows().into_iter().find(|v| &v.string == s).unwrap();
        assert_eq!(
            v.title,
            format!("The (0, 0) md1 card, string {} of {n}", i + 1)
        );
    }
}

#[test]
fn c6e_plan_saved_line_stale() {
    // T-KE-12 shows only while the saved plan's digest still equals the payload's.
    let dir = std::env::temp_dir().join(format!("c6e-stale-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("plan.txt");
    let mut m = preset_minted();
    assert_eq!(
        m.save_plan(1, &path, false),
        refugium_view::create::SaveResult::Saved
    );
    assert!(m.payloads()[0].saved.is_some(), "T-KE-12 after the save");
    m.set_md1(true);
    assert!(m.md1_on());
    assert!(
        m.payloads()[0].saved.is_none(),
        "the md1 card changed the records: the saved plan is stale"
    );
    m.set_md1(false);
    assert!(m.payloads()[0].saved.is_some(), "same digest again");
    let _ = std::fs::remove_dir_all(&dir);
}

// restored imports (RW-1 port)
use refugium_view::create::late::CutCard;
use refugium_view::create::late::cut_payloads;

// ---- restored from 12e93ea5 (RW-1 port) ----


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
    assert_eq!(m.rail()[6].status, RailStatus::None);
    // One Part 1 row unticked: step 6 not done and step 7 locked.
    m.set_seed_ticked(seeds[0].kit, &seeds[0].name, true);
    assert!(m.seed_rows()[0].ticked && !m.seed_rows()[1].ticked);
    assert_ne!(m.rail()[6].status, RailStatus::Done);
    assert!(!m.open_step(8), "step 7 is locked");
    // Ticking it makes step 6 done.
    m.set_seed_ticked(seeds[1].kit, &seeds[1].name, true);
    assert_eq!(m.rail()[6].status, RailStatus::Done);
    assert!(m.open_step(8));
    // No Part 4 choice: not done.
    let mut m2 = preset_minted();
    tick_counted(&mut m2);
    assert_eq!(m2.end_choice(), None);
    assert_ne!(m2.rail()[6].status, RailStatus::Done, "no Part 4 choice");
    m2.set_end_choice(EndChoice::Failed);
    assert_eq!(m2.rail()[6].status, RailStatus::Done);
}


#[test]
fn c6e_untick_clears_end() {
    let mut m = preset_minted();
    tick_counted(&mut m);
    m.set_end_choice(EndChoice::Wiped);
    assert_eq!(m.rail()[6].status, RailStatus::Done);
    // A Part 3 row unticked: no Part 4 choice, step 6 not done.
    let rows = card_rows(&m);
    m.set_card_engraved(rows[3].kit, &rows[3].string, false);
    assert_eq!(m.end_choice(), None);
    assert_ne!(m.rail()[6].status, RailStatus::Done);
    // T-KE-27 chosen with card 4 unticked, then card 4 ticked: no Part 4 choice.
    m.set_end_choice(EndChoice::Wiped);
    assert_eq!(m.end_choice(), Some(EndChoice::Wiped));
    m.set_card_engraved(rows[3].kit, &rows[3].string, true);
    assert_eq!(m.end_choice(), None);
    assert_ne!(m.rail()[6].status, RailStatus::Done);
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
    assert_ne!(m2.rail()[6].status, RailStatus::Done);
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
fn c6e_plan_refuses_non_public() {
    use refugium_view::create::SaveResult;
    use std::sync::Arc;
    let dir = std::env::temp_dir().join(format!("c6e-refuse-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("plan.txt");
    // A seat plate string that starts ms1 (seat @1 is Ann's key P).
    let mut m = preset_minted();
    m.set_plate_source(Arc::new(Plates(vec![
        "@0=mk1qpzg69pqqsq".to_owned(),
        "@1=ms1qpzg69pqqsq".to_owned(),
    ])));
    let want = "Refugium Wallet wrote no plan: a string of Ann's kit, key P is not a public mr1, mk1 or md1 string.";
    let p = m.payloads();
    assert_eq!(p[0].refusal.as_deref(), Some(want));
    assert_eq!(p[0].digest, "");
    assert_eq!(m.payload_plan(1), Some(Err(want.to_owned())));
    assert_eq!(
        m.save_plan(1, &path, false),
        SaveResult::Failed(want.to_owned())
    );
    assert!(!path.exists(), "no file is written");
    // The same for an upper-case mk1 string (seat @0 is Ben's key B).
    let mut m = preset_minted();
    m.set_plate_source(Arc::new(Plates(vec![
        "@0=MK1QPZG69PQQSQ".to_owned(),
        "@1=mk1qpzg69pqqsq".to_owned(),
    ])));
    let want = "Refugium Wallet wrote no plan: a string of Ben's kit, key B is not a public mr1, mk1 or md1 string.";
    assert_eq!(m.payloads()[0].refusal.as_deref(), Some(want));
    assert_eq!(
        m.save_plan(1, &path, false),
        SaveResult::Failed(want.to_owned())
    );
    assert!(!path.exists());
    // A public plan is written.
    let mut m = preset_minted();
    assert_eq!(m.save_plan(1, &path, false), SaveResult::Saved);
    assert!(path.exists());
    #[cfg(unix)]
    mode600(&path);
    assert_eq!(m.save_plan(1, &path, false), SaveResult::AskReplace);
    let _ = std::fs::remove_dir_all(&dir);
}


fn cut_card(kit: usize, kind: &'static str, n: usize, len: usize, tail: bool) -> CutCard {
    CutCard {
        kit,
        kind,
        strings: (0..n)
            .map(|i| format!("{kind}{}", "q".repeat(len - 3 - 4)) + &format!("{i:04}"))
            .collect(),
        tail,
    }
}


/// The records of the cards `idx` of `cards` and the section's bytes (the records joined by LF).
fn size(cards: &[CutCard], idx: &[usize]) -> (usize, usize) {
    let strings: Vec<&String> = idx.iter().flat_map(|i| &cards[*i].strings).collect();
    let bytes = strings.iter().map(|s| s.len()).sum::<usize>() + strings.len().saturating_sub(1);
    (strings.len(), bytes)
}


#[test]
fn c6e_payload_split() {
    // Six kits, each an mr1 card of 1 string and an mk1 card of 49 strings of 96 characters:
    // payload 1 holds kits 1 to 5 (cards 1 to 10, 250 records), payload 2 kit 6.
    let mut cards = Vec::new();
    for kit in 0..6 {
        cards.push(cut_card(kit, "mr1", 1, 96, false));
        cards.push(cut_card(kit, "mk1", 49, 96, false));
    }
    let cut = cut_payloads(&cards).unwrap();
    assert_eq!(cut, [(0..10).collect::<Vec<_>>(), vec![10, 11]]);
    assert_eq!(size(&cards, &cut[0]).0, 250);
    // Seventeen kits, each one mr1 card of 10 strings of 200 characters: payload 1 holds kits 1
    // to 16 (32,159 bytes), payload 2 kit 17.
    let cards: Vec<CutCard> = (0..17)
        .map(|k| cut_card(k, "mr1", 10, 200, false))
        .collect();
    let cut = cut_payloads(&cards).unwrap();
    assert_eq!(cut, [(0..16).collect::<Vec<_>>(), vec![16]]);
    assert_eq!(size(&cards, &cut[0]), (160, 32_159));
    // Two kits, each an mr1 card of 1 string and an mk1 card of 99 strings, and an extra mk1
    // card of 100 strings: payload 1 holds kit 1 (100 records), payload 2 kit 2 and the extra
    // card (200 records).
    let cards = vec![
        cut_card(0, "mr1", 1, 96, false),
        cut_card(0, "mk1", 99, 96, false),
        cut_card(1, "mr1", 1, 96, false),
        cut_card(1, "mk1", 99, 96, false),
        cut_card(2, "mk1", 100, 96, true),
    ];
    let cut = cut_payloads(&cards).unwrap();
    assert_eq!(cut, [vec![0, 1], vec![2, 3, 4]]);
    assert_eq!(
        (size(&cards, &cut[0]).0, size(&cards, &cut[1]).0),
        (100, 200)
    );
    // No card is split and every payload starts with an mr1 card.
    for p in &cut {
        assert_eq!(cards[p[0]].kind, "mr1");
    }
    // One kit alone breaks the limit: 256 records.
    let cards = vec![
        cut_card(0, "mr1", 1, 96, false),
        cut_card(0, "mk1", 255, 96, false),
    ];
    assert_eq!(cut_payloads(&cards), Err(0));
    // The bytes limit alone: 32,734 is the most, 255 records or fewer.
    let cards = vec![cut_card(0, "mr1", 163, 200, false)];
    assert_eq!(size(&cards, &[0]), (163, 163 * 200 + 162));
    assert_eq!(cut_payloads(&cards), Err(0), "32,762 bytes");
    // Owner-heir with a plate source of 150 mk1 strings of 96 characters for each seat: payload
    // 1 holds Ann's kit (151 records), payload 2 Ben's kit as its cards 1 and 2 of 2.
    let mut m = preset_minted();
    m.set_plate_source(std::sync::Arc::new(many_plates(150, 150)));
    let p = m.payloads();
    assert_eq!(p.len(), 2);
    assert_eq!(p[0].counts, "Kit payload 1 of 2: 2 cards, 151 records.");
    assert_eq!(p[1].counts, "Kit payload 2 of 2: 2 cards, 151 records.");
    assert!(p[0].file_name.ends_with("-1.txt") && p[1].file_name.ends_with("-2.txt"));
    assert_ne!(p[0].digest, p[1].digest);
    let rows = card_rows(&m);
    assert!(
        rows[2]
            .handshake
            .starts_with("Kit payload 2, card 1 of 2: mr1"),
        "{}",
        rows[2].handshake
    );
    assert!(
        rows[3]
            .handshake
            .starts_with("Kit payload 2, card 2 of 2: mk1"),
        "{}",
        rows[3].handshake
    );
    assert!(
        rows[0]
            .handshake
            .starts_with("Kit payload 1, card 1 of 2: mr1"),
        "{}",
        rows[0].handshake
    );
    let plan2 = m.payload_plan(2).unwrap().unwrap();
    assert!(
        plan2.contains("\npayload 2 of 2\n") && plan2.contains("\nrecords 151\n"),
        "{plan2}"
    );
    assert!(plan2.contains("\ncard 1 mr1\n") && plan2.contains("\ncard 2 mk1\n"));
    assert!(!plan2.contains("card 3"));
    // One kit of an mr1 card of 1 string and an mk1 card of 255 strings: no plan, T-KE-37, no
    // digest and no handshake line; step 6 is done once every counted row is ticked and
    // T-KE-27 is chosen.
    let mut m = preset_minted();
    m.set_plate_source(std::sync::Arc::new(many_plates(2, 255)));
    assert!(m.payloads().is_empty());
    assert_eq!(
        m.payload_refusal().as_deref(),
        Some(
            "Refugium Wallet writes no kit payload plan: the cards of Ann's kit are more than one kit payload holds (255 records or 32,734 bytes). Engrave them by other means and tick each card here."
        )
    );
    assert_eq!(m.payload_plan(1), None);
    assert!(card_rows(&m).iter().all(|r| r.handshake.is_empty()));
    let rows = card_rows(&m);
    m.set_card_engraved(rows[0].kit, &rows[0].string, true);
    assert_eq!(m.resume_line(), None, "no resume line");
    tick_counted(&mut m);
    assert_ne!(m.rail()[6].status, RailStatus::Done, "no Part 4 choice yet");
    m.set_end_choice(EndChoice::Wiped);
    assert_eq!(m.rail()[6].status, RailStatus::Done);
}


#[test]
fn c6e_md1_switch() {
    let mut m = preset_minted();
    let sw = m.md1_switch().expect("mr printed an md1 card");
    assert!(!sw.on && sw.enabled && sw.reason.is_none());
    let plan = m.payload_plan(1).unwrap().unwrap();
    assert!(
        plan.contains("\ncard 4 mk1\n") && !plan.contains("card 5"),
        "{plan}"
    );
    assert_eq!(card_rows(&m).len(), 4);
    // mr's md1 strings: the lines that follow `(0, 0) md1 card:` and start with two spaces.
    let out = m.finish_source().unwrap().stdout;
    let at = out.iter().position(|l| l == "(0, 0) md1 card:").unwrap();
    let md1: Vec<String> = out[at + 1..]
        .iter()
        .map_while(|l| l.strip_prefix("  ").map(str::to_owned))
        .collect();
    assert!(!md1.is_empty());
    m.set_md1(true);
    assert!(m.md1_on() && m.md1_switch().unwrap().on);
    let groups = m.engrave_list().unwrap().unwrap();
    let last = groups.last().unwrap();
    assert_eq!(last.title, "The (0, 0) md1 card");
    assert_eq!(last.rows.len(), 1);
    assert_eq!(last.rows[0].title, "The (0, 0) md1 card");
    assert_eq!(last.rows[0].strings, md1);
    let plan = m.payload_plan(1).unwrap().unwrap();
    let want_tail = format!(
        "card 5 md1\n{}end\n",
        md1.iter()
            .map(|s| format!("record {s}\n"))
            .collect::<String>()
    );
    assert!(plan.ends_with(&want_tail), "{plan}");
    assert!(
        card_rows(&m)[4]
            .handshake
            .starts_with("Card 5 of 5: md1, begins md1")
    );
    // Done does not wait for its tick.
    tick_counted(&mut m);
    m.set_end_choice(EndChoice::Wiped);
    assert_eq!(m.rail()[6].status, RailStatus::Done);
    // Ticking the md1 row changes nothing else (it is not counted).
    let md1_row = card_rows(&m).pop().unwrap();
    m.set_card_engraved(md1_row.kit, &md1_row.string, true);
    assert_eq!(m.end_choice(), Some(EndChoice::Wiped));
    assert_eq!(m.rail()[6].status, RailStatus::Done);
    // With a Part 3 row ticked the switch is disabled with T-KE-26, and pressing it changes nothing.
    let sw = m.md1_switch().unwrap();
    assert!(!sw.enabled);
    assert_eq!(
        sw.reason.as_deref(),
        Some("Untick every public card first: the card numbers on the steel would change.")
    );
    m.set_md1(false);
    assert!(
        m.md1_on(),
        "pressing the disabled switch leaves it as it was"
    );
    let mut m = preset_minted();
    let rows = card_rows(&m);
    m.set_card_engraved(rows[0].kit, &rows[0].string, true);
    assert!(!m.md1_switch().unwrap().enabled);
    m.set_md1(true);
    assert!(!m.md1_on(), "pressing the disabled switch leaves it off");
}


#[cfg(unix)]
fn mode600(p: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(
        std::fs::metadata(p).unwrap().permissions().mode() & 0o777,
        0o600,
        "{}",
        p.display()
    );
}
