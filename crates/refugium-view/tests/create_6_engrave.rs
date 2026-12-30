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

use c69::{bmo_minted as bmo_unchecked, preset_minted as preset_unchecked};

/// The fixtures Minted with step 5's card check ticked (C9-3 item 7): this file's rows are about
/// step 6 and later, which the card check opens.
fn checked(m: CreateModel) -> CreateModel {
    m
}

fn preset_minted() -> CreateModel {
    checked(preset_unchecked())
}

fn bmo_minted() -> CreateModel {
    checked(bmo_unchecked())
}

use refugium_view::create::CreateModel;
use refugium_view::create::late::{EngraveRow, SeedRow, payload_digest, seed_rows};

/// The card rows of step 6's list, in order.
fn card_rows(m: &CreateModel) -> Vec<EngraveRow> {
    m.engrave_list()
        .expect("a card")
        .expect("the list is built")
        .into_iter()
        .flat_map(|g| g.rows)
        .collect()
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
fn c6ep_payload_counts() {
    let m = preset_minted();
    let p = m.payloads();
    assert_eq!(p.len(), 1);
    assert_eq!((p[0].x, p[0].y, p[0].cards, p[0].records), (1, 1, 4, 6));
    assert_eq!(p[0].counts, "4 cards, 6 records.");
}

/// The unsealed systemwide vectors of mnemonic-engrave at ef553168
/// (`crates/me-cli/testdata/sysw_vectors.json`): the records and the digest of S-A, S-I, S-J,
/// copied from that file.
const S_I: &str = "md1p33ceqsqyq802gggqpsq95zdx5fvqx4zsqqqqqq99tzyzyzdv7xh9v9l9l6g8we7mqk";
const S_J: [&str; 8] = [
    "md1p33ceqsqyq802gggqpsq95zdx5fvqx4zsqqqqqq99tzyzyzdv7xh9v9l9l6g8we7mqk",
    "md1p33ceqsy94ms7gqw47lsycv0fmntzckj6440phx39n3kqfttv5zskkjr2r6y45lcqax",
    "md1p33ceqsgq9fat27l2sc9n3pdxa5hc4ggerjvn0dl5ag9ktn2k4gm4h5tt04rh7yd",
    "md1pukxvpgqyz80tcggqpsgwzyxp0nzdx5fvq25xmtjfzgnpx0g670cqqqqqq9nmzdp9frd6dzgrc4d9ljkmuaul",
    "md1pqqgqpsqw3qj3kpgceney",
    "mk1ppzg69pqpcqes5vwzw4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3kpcs7kp2sgck9u5j",
    "mk1ppzg69ppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg83a0vn07txc3pmnyyd52jd",
    "mk1ppykrepqpcqjtpuhfzdx5fvqquzg3vs75yqgvu4nmzdp9frd6dzth6a6dsg03a7vumxauudheg9tjlrm6mxahd48msp02htmy0zzluem0fj0",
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
        "69d6 6138 56b8 8455 d137 a2f1 9350 fc36"
    );
    let sj: Vec<String> = S_J.iter().map(|s| (*s).to_owned()).collect();
    assert_eq!(
        payload_digest(&sj),
        "1389 2f6f b27c aa1e ba8a d467 e0c4 2ad9"
    );
}

// restored imports (RW-1 port)

// ---- restored from 12e93ea5 (RW-1 port) ----

/// The kit payload plan file, line for line (E6-5 item 2): the Offline kits plan files and the
/// sitting's inventory are built with this text. The model's part of the old screen row.
#[test]
fn c6e_plan_file() {
    use mr_codec::sitting::sealed::{format_hash, public_data_hash};
    let m = preset_minted();
    let set_id = m.finish_source().unwrap().set_id;
    let cards = card_rows(&m);
    assert_eq!(cards.len(), 4);
    let records: Vec<&str> = cards
        .iter()
        .flat_map(|c| c.strings.iter().map(String::as_str))
        .collect();
    let mut want = vec![
        "refugium-kit-payload 1".to_owned(),
        format!("set {}", set_id.to_ascii_lowercase()),
        "payload 1 of 1".to_owned(),
        format!("digest {}", format_hash(&public_data_hash(&records, false))),
        "records 6".to_owned(),
    ];
    for (i, c) in cards.iter().enumerate() {
        want.push(format!("card {} {}", i + 1, c.kind_word));
        want.extend(c.strings.iter().map(|s| format!("record {s}")));
    }
    want.push("end".to_owned());
    let text = m.payload_plan(1).expect("a payload").expect("public cards");
    assert!(text.ends_with("end\n"), "each line ended by one LF");
    assert!(text.is_ascii());
    assert_eq!(text.lines().collect::<Vec<_>>(), want);
}

#[test]
fn c6e_handshake_line() {
    let m = preset_minted();
    let got: Vec<String> = card_rows(&m).into_iter().map(|r| r.handshake).collect();
    assert_eq!(
        got,
        [
            "Card 1 of 4: mr1, begins mr1ppgqs, ends rukv",
            "Card 2 of 4: mk1, begins mk1ppr2d, ends 32fe",
            "Card 3 of 4: mr1, begins mr1ppgqs, ends rukv",
            "Card 4 of 4: mk1, begins mk1pppf4, ends 0axm",
        ]
    );
}
