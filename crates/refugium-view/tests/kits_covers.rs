//! The covers (spec 8.3 and 8.4) and the box's page (8.6) on the published test family. Each
//! `goldens/kits/*.create.txt` is the public standard output of one `mr create` of the public test
//! seeds, signet: the family's card and the variants a row names.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}
use std::collections::{BTreeMap, BTreeSet};

use refugium_node::node::Tip;
use refugium_view::kits::cover::InBox;
use refugium_view::kits::moves::Move;
use refugium_view::kits::page::{NoPage, Page, Press, box_page, make_page, unwritten};
use refugium_view::kits::people::Names;
use refugium_view::kits::{KitsModel, NodeView};
use refugium_view::saveload::format::Record;
use support::kits::*;

const CREATE: &str = include_str!("goldens/kits/family_create.txt");

fn with_notes(mut records: Vec<Record>, output: &str) -> Vec<Record> {
    records.push(record(KIT_NOTES, output));
    records
}

fn real_family() -> Vec<Record> {
    with_notes(setup(), CREATE)
}

/// The records of one `mr create`'s standard output: card, digest, plates, check numbers, notes.
fn minted(output: &str) -> Vec<Record> {
    let card: Vec<String> = output
        .lines()
        .skip_while(|l| !(*l == "card:" || l.starts_with("card (") && l.ends_with("chunks):")))
        .skip(1)
        .take_while(|l| l.trim_start().starts_with("mr1"))
        .map(|l| l.trim().to_owned())
        .collect();
    let digest = output
        .lines()
        .find_map(|l| l.strip_prefix("card digest: "))
        .expect("a digest");
    let keys: Vec<String> = output
        .lines()
        .find_map(|l| l.split_once("): --keys \""))
        .map(|(_, rest)| {
            rest.trim_end_matches('"')
                .split("\" \"")
                .map(str::to_owned)
                .collect()
        })
        .expect("key records");
    let mut checks: Vec<String> = Vec::new();
    for part in output.split("--seat-check ").skip(1) {
        let value: String = part.chars().take_while(|c| !"` )".contains(*c)).collect();
        if value.contains(":@") && value.contains("=sc:") && !checks.contains(&value) {
            checks.push(value);
        }
    }
    let plates = mr_codec::api::record_plates(card.clone(), keys, mr_codec::Network::Signet)
        .expect("plates");
    let mut v = vec![
        record(CARD_TEXT, card.join("\n")),
        record(CARD_DIGEST, digest),
    ];
    v.extend(plates.into_iter().map(|p| record(PLATE, p)));
    v.extend(checks.into_iter().map(|c| record(SEAT_CHECK, c)));
    with_notes(v, output)
}

macro_rules! variant {
    ($file:literal) => {
        minted(include_str!(concat!("goldens/kits/", $file, ".create.txt")))
    };
}

fn synced(blocks: u64) -> NodeView {
    NodeView {
        state: "Synced".to_owned(),
        tip: Some(Tip {
            blocks,
            mediantime: 1_797_805_524 + (blocks - 331_300) * 600,
        }),
        coins: None,
    }
}

fn square(s: &str) -> Option<String> {
    Some(format!("<svg data-q=\"{}\"></svg>", s.len()))
}

fn made(
    records: &[Record],
    model: &KitsModel,
    name: &str,
    node: &NodeView,
    release: bool,
) -> Result<Page, NoPage> {
    let press = Press {
        node,
        address: None,
        release,
    };
    make_page(records, model, who(model, name), &press, &square)
}

fn page(records: &[Record], model: &KitsModel, name: &str, blocks: u64) -> Page {
    made(records, model, name, &synced(blocks), false)
        .unwrap_or_else(|e| panic!("{name} at {blocks}: {e:?}"))
}

fn text(page: &Page) -> String {
    let mut t = page.cover.join("\n");
    t.push('\n');
    t
}

fn count(text: &str, part: &str) -> usize {
    text.matches(part).count()
}

/// The paragraph that starts with `head`.
fn para<'a>(page: &'a Page, head: &str) -> &'a str {
    page.cover
        .iter()
        .find(|p| p.starts_with(head))
        .unwrap_or_else(|| panic!("no {head}: {:#?}", page.cover))
}

const BEFORE_MOVE: &str = "BEFORE YOU MOVE THE MONEY";
const CV_21_HEAD: &str = "Before your signing device can sign for ";
const CV_22_HEAD: &str = "The steps for Bitcoin Core, for money of epoch ";
const TEMPLATE: &str = "policy template:";
const DIED: &str = "IF ALICE HAS DIED";
const CHECK: &str = "CHECK EVERY WALLET";

#[test]
fn kits_eve_cover() {
    let records = real_family();
    let model = model_of(&records);
    let eve = page(&records, &model, "eve", 331_300);
    let cover = text(&eve);
    assert!(!cover.contains("Family 2of3"), "{cover}");
    assert!(!cover.contains("Solo with heir"), "{cover}");
    assert!(
        cover.contains("This Refugium has one card for all its wallets."),
        "{cover}"
    );
    let squares = eve.squares.join("\n").to_lowercase();
    for chunk in card() {
        assert!(squares.contains(&chunk.to_lowercase()), "{chunk}");
    }
}

#[test]
fn kits_covers_golden() {
    let records = real_family();
    let model = model_of(&records);
    let goldens = [
        ("alice", include_str!("goldens/kits/cover_alice.txt")),
        ("bob", include_str!("goldens/kits/cover_bob.txt")),
        ("cara", include_str!("goldens/kits/cover_cara.txt")),
        ("dan", include_str!("goldens/kits/cover_dan.txt")),
        ("eve", include_str!("goldens/kits/cover_eve.txt")),
        ("fay", include_str!("goldens/kits/cover_fay.txt")),
        ("gus", include_str!("goldens/kits/cover_gus.txt")),
        ("hal", include_str!("goldens/kits/cover_hal.txt")),
    ];
    for (name, golden) in goldens {
        let p = page(&records, &model, name, 331_300);
        assert_eq!(text(&p), golden, "{name}");
        let dated = name == "fay" || name == "hal";
        assert_eq!(count(&text(&p), BEFORE_MOVE), usize::from(dated), "{name}");
    }

    let bob = page(&records, &model, "bob", 331_300);
    let fay = page(&records, &model, "fay", 331_300);
    let hal = page(&records, &model, "hal", 331_300);
    assert!(text(&hal).contains("65,535 blocks"));
    assert!(!text(&hal).contains("choose Send"), "{}", text(&hal));
    assert!(hal.html.contains(CV_22_HEAD));
    assert!(hal.html.contains("&quot;sequence&quot;:65535"));
    assert!(hal.html.contains("import.json"));
    assert!(!hal.html.contains("<import file>"));
    assert!(!fay.html.contains(CV_22_HEAD));
    assert!(!fay.html.contains("&quot;sequence&quot;:65535"));
    for (p, wallets) in [(&fay, 3), (&hal, 1)] {
        assert_eq!(count(&p.html, CV_21_HEAD), wallets, "{}", p.file);
        assert_eq!(count(&p.html, TEMPLATE), wallets, "{}", p.file);
    }
    assert_eq!(count(&bob.html, CV_21_HEAD), 0);
    assert_eq!(count(&bob.html, TEMPLATE), 0);
    assert!(!bob.html.contains(CV_22_HEAD));

    // Without saved notes: the names are typed, and the policies are still there.
    let bare = setup();
    let names = Names {
        by_seat: ["Alice", "Fay", "Bob", "Cara", "Dan", "Eve", "Gus", "Hal"]
            .iter()
            .enumerate()
            .map(|(s, n)| (u8::try_from(s).unwrap(), (*n).to_owned()))
            .collect(),
        owner: 0,
        one_person: BTreeSet::new(),
    };
    let unnoted = KitsModel::open(&bare, seams(), Some(&names), false).expect("the page opens");
    for (name, wallets) in [("Fay", 3), ("Hal", 1)] {
        let p = page(&bare, &unnoted, name, 331_300);
        assert_eq!(count(&p.html, CV_21_HEAD), wallets, "{name}");
        assert_eq!(count(&p.html, TEMPLATE), wallets, "{name}");
        assert!(
            p.cover
                .last()
                .unwrap()
                .starts_with("This Refugium was opened without its notes"),
            "{:#?}",
            p.cover
        );
    }

    // Past epoch 0: the epoch in use and the next, and a coin's epoch.
    for (name, wallets) in [("fay", 3), ("hal", 1)] {
        let p = page(&records, &model, name, 1_250_000);
        assert_eq!(count(&p.html, CV_21_HEAD), 2 * wallets, "{name}");
        assert_eq!(count(&p.html, TEMPLATE), 2 * wallets, "{name}");
    }
    let mut coins = synced(1_250_000);
    coins.coins = Some(vec![BTreeSet::new(), BTreeSet::from([2]), BTreeSet::new()]);
    let p = made(&records, &model, "fay", &coins, false).expect("a page");
    assert_eq!(count(&p.html, CV_21_HEAD), 7, "Family has epoch 2's too");
    assert!(p.html.contains("money of epoch 2 "), "epoch 2's policy");

    // The date of one wallet has come: an unlocked line, the date block still there.
    let mut late = synced(1_261_000);
    late.coins = Some(vec![BTreeSet::from([0]), BTreeSet::new(), BTreeSet::new()]);
    let p = made(&records, &model, "fay", &late, false).expect("a page");
    assert!(
        para(&p, "WHEN YOU CAN SPEND").contains("Spend from Solo with heir alone."),
        "{:#?}",
        p.cover
    );
    assert!(text(&p).contains("WHEN THE DATE HAS COME"));
    assert!(!text(&p).contains("BEFORE THEN"));
    assert!(p.html.contains(CV_21_HEAD));

    heir_and_co_signer();
    other_locks();
    owners_own_wait();
    heir_seed_unlocked();
    box_pages();
}

/// A person who is heir in one wallet and co-signer in another, with either role.
fn heir_and_co_signer() {
    for (records, golden) in [
        (
            variant!("v1c"),
            include_str!("goldens/kits/cover_v1c_bob.txt"),
        ),
        (
            variant!("v1h"),
            include_str!("goldens/kits/cover_v1h_bob.txt"),
        ),
    ] {
        let model = model_of(&records);
        let p = page(&records, &model, "Bob", 331_300);
        assert_eq!(text(&p), golden);
        assert!(para(&p, "WHAT YOU CAN DO").contains("Family 2of3"));
        assert!(para(&p, "LATER, OTHERS CAN SPEND").contains("without you"));
        let spend = p
            .cover
            .iter()
            .position(|c| c.starts_with("TO SPEND"))
            .unwrap();
        let date = p
            .cover
            .iter()
            .position(|c| c.starts_with("WHEN THE DATE HAS COME, in Solo with heir."))
            .expect("the date block names the heir's wallet only");
        assert!(spend < date);
        assert_eq!(count(&text(&p), DIED), 1);
        assert_eq!(count(&text(&p), CHECK), 1);
        let no = made(&records, &model, "Bob", &synced(331_300), true);
        assert!(matches!(no, Err(NoPage::NoAddress(_))), "{no:?}");
    }
}

/// Locks the page does not write: KP-54 and no page; a co-signer reads the line as CV-08.
fn other_locks() {
    let records = variant!("v4");
    let model = model_of(&records);
    let node = synced(331_300);
    let mut said = String::new();
    for name in ["Fay", "Hal", "Eve", "Gus", "Dan"] {
        let lines = unwritten(&records, &model, who(&model, name), &node);
        assert!(!lines.is_empty(), "{name}");
        let got = made(&records, &model, name, &node, false);
        assert_eq!(got.err(), Some(NoPage::Unwritten(lines.clone())), "{name}");
        said.push_str(&format!("{name}: {}\n", lines.join(" | ")));
    }
    assert_eq!(said, include_str!("goldens/kits/unwritten_v4.txt"));
    let bob = page(&records, &model, "Bob", 331_300);
    assert_eq!(text(&bob), include_str!("goldens/kits/cover_v4_bob.txt"));
}

/// The owner's second key after a wait, in a wallet she opens alone: her page says nothing of it.
fn owners_own_wait() {
    let records = variant!("v5");
    let model = model_of(&records);
    let alice = page(&records, &model, "Alice", 331_300);
    assert_eq!(
        text(&alice),
        include_str!("goldens/kits/cover_v5_alice.txt")
    );
}

/// Several seeds: an unlocked line with plate 1 and a date line with plate 1b; two dates, no page.
fn heir_seed_unlocked() {
    for (records, golden) in [
        (
            variant!("v2"),
            include_str!("goldens/kits/cover_v2_fay.txt"),
        ),
        (
            variant!("v2b"),
            include_str!("goldens/kits/cover_v2b_bob.txt"),
        ),
        (
            variant!("two"),
            include_str!("goldens/kits/cover_two_bob.txt"),
        ),
    ] {
        let model = model_of(&records);
        let name = if golden.starts_with("FAY") {
            "Fay"
        } else {
            "Bob"
        };
        let p = page(&records, &model, name, 331_300);
        assert_eq!(text(&p), golden);
        if name == "Bob" {
            // Behind the page: both kit blocks mr's notes give this name.
            for part in ["co-signer", "heir"] {
                assert!(p.html.contains(&format!("kit Bob ({part}):")), "{part}");
            }
        }
        let secret = para(&p, "PLATES 1 (SEED ");
        assert!(secret.contains("1b (SEED "), "{secret}");
        assert!(para(&p, "TO SPEND").contains("1b"));
        for line in &p.cover {
            assert!(!line.contains("Hide plate 1 where"), "{line}");
            assert!(!line.contains("read out plate 1 to"), "{line}");
        }
    }
    let records = variant!("v3");
    let model = model_of(&records);
    let got = made(&records, &model, "Fay", &synced(331_300), false);
    let Err(NoPage::Unwritten(lines)) = got else {
        panic!("{got:?}");
    };
    assert_eq!(
        format!("{}\n", lines.join("\n")),
        include_str!("goldens/kits/unwritten_v3.txt")
    );
}

fn box_pages() {
    let records = real_family();
    let model = model_of(&records);
    let node = synced(331_300);
    let own: BTreeMap<u8, InBox> = (0..8).map(|s| (s, InBox::Own)).collect();
    let boxed = |seat: u8, answer: InBox| {
        let mut a = own.clone();
        a.insert(seat, answer);
        box_page(&records, &model, &a, &node).expect("the box's page")
    };
    let all = box_page(&records, &model, &own, &node).expect("the box's page");
    assert_eq!(text(&all), include_str!("goldens/kits/box_all.txt"));
    for wallet in ["Solo with heir", "Family 2of3", "Estate 3of5"] {
        assert!(
            para(&all, "WHAT IT CAN DO").contains(&format!("Spend from {wallet} alone.")),
            "{wallet}"
        );
    }
    assert!(all.said.is_empty());
    let root = boxed(2, InBox::Root);
    assert!(
        text(&root).contains("1 root plates, from which SEED F grow."),
        "{}",
        text(&root)
    );
    let without = boxed(3, InBox::No { card: false });
    assert_eq!(text(&without), include_str!("goldens/kits/box_no_card.txt"));
    assert!(text(&without).contains("These plates open no wallet by themselves"));
    assert!(text(&without).contains("Cara"));
    assert_eq!(
        without.said,
        [refugium_words::kits::KP_13.replace("<name>", "Cara")]
    );
    let carded = boxed(3, InBox::No { card: true });
    assert_eq!(text(&carded), include_str!("goldens/kits/box_card.txt"));
    assert!(carded.said.is_empty());
    let none = NodeView {
        state: "Not connected".to_owned(),
        tip: None,
        coins: None,
    };
    let got = box_page(&records, &model, &own, &none);
    assert!(matches!(got, Err(NoPage::Waits(_))), "{got:?}");
}

#[test]
fn kits_brought_cover() {
    let records = variant!("three");
    let goldens = [
        (&[3][..], include_str!("goldens/kits/brought_one.txt")),
        (&[3, 4][..], include_str!("goldens/kits/brought_two.txt")),
        (&[2, 3, 4][..], include_str!("goldens/kits/brought_all.txt")),
    ];
    for (seats, golden) in goldens {
        let mut model = model_of(&records);
        let bob = who(&model, "Bob");
        for &seat in seats {
            let pending = model
                .propose(&Move::Brought { person: bob, seat })
                .expect("brought");
            model.commit(pending, Ok(())).expect("saved");
        }
        let p = page(&records, &model, "Bob", 331_300);
        let spend = p
            .cover
            .iter()
            .position(|c| c.starts_with("IF A PLATE IS LOST"))
            .unwrap();
        let last = format!("{}\n", p.cover[spend + 1..].join("\n"));
        assert_eq!(last, golden, "{seats:?}");
        assert!(!last.contains("any of your seed plates"), "{last}");
        assert!(
            !text(&p).contains("arranged to give it to you"),
            "{}",
            text(&p)
        );
    }
}

/// Spec 8.3 (CV-10) and 8.4 (CV-11): a seed with a passphrase, before and after "arranged".
#[test]
fn kits_passphrase_cover() {
    use mr_codec::sitting::kit_files::{Passphrase, check_code};
    let records = real_family();
    for (name, letter, seat, heir) in [("bob", 'F', 2u8, false), ("fay", 'E', 1u8, true)] {
        let mut model = model_of(&records);
        let request = save_request(&mut model, &scratch(&format!("kits_passphrase_{name}")));
        let mut file = check_file(&model, &request, letter, seat);
        file.passphrase = Passphrase::Typed;
        let text_of_file = file.to_text();
        let found = model.read_check(text_of_file.as_bytes()).expect("read");
        let mv = model
            .code_typed(&found, &check_code(text_of_file.as_bytes()))
            .expect("the code agrees");
        do_move(&mut model, mv);
        const CV_10: &str = "Plate 1 is not enough. This seed also needs a passphrase, which is not in this kit. Without it your device shows a wrong, empty wallet.";
        const CV_11: &str = "Alice arranged to give it to you separately.";
        let p = page(&records, &model, name, 331_300);
        let at = p
            .cover
            .iter()
            .position(|c| c.starts_with("PLATE 1 (SEED "))
            .unwrap();
        assert_eq!(p.cover[at + 1], CV_10, "{name}: not arranged, no CV-11");
        let person = who(&model, name);
        do_move(&mut model, Move::Arranged { person });
        let p = page(&records, &model, name, 331_300);
        let want = if heir {
            format!("{CV_10} {CV_11}")
        } else {
            CV_10.to_owned()
        };
        assert_eq!(p.cover[at + 1], want, "{name}: arranged");
    }
}

/// Spec 8.1 item 3 and 8.5: every square, and the whole plate table, of Bob's page.
#[test]
fn kits_squares_and_table() {
    let records = real_family();
    let model = model_of(&records);
    let p = page(&records, &model, "bob", 331_300);
    let s = &p.squares;
    let starts = |head: &str| s.iter().filter(|x| x.starts_with(head)).count();
    assert_eq!(starts("card digest: "), 1, "{s:#?}");
    assert_eq!(starts("mr1"), card().len(), "{s:#?}");
    for seat in [0u8, 1, 3, 4, 5, 6, 7] {
        assert_eq!(starts(&format!("@{seat}=mk1")), 1, "{seat}: {s:#?}");
    }
    assert_eq!(starts("@2="), 0, "{s:#?}");
    assert_eq!(starts("seat key: seat @2 (letter F): "), 1, "{s:#?}");
    for seat in 0..8u8 {
        let head = format!("13c4b468c0602615:@{seat}=sc:");
        assert_eq!(starts(&head), 1, "{seat}: {s:#?}");
    }
    assert_eq!(s.len(), 1 + card().len() + 7 + 1 + 8);

    let got: String = p.table.iter().map(|r| r.join(" | ") + "\n").collect();
    assert_eq!(got, include_str!("goldens/kits/table_bob.txt"));
}

/// T-31: each epoch's heading stands over its own policy, not another epoch's.
#[test]
fn kits_policy_per_epoch() {
    let records = real_family();
    let model = model_of(&records);
    for (name, wallets) in [("fay", 3), ("hal", 1)] {
        let p = page(&records, &model, name, 1_250_000);
        let mut policies = BTreeSet::new();
        for (e, part) in p.html.split(CV_21_HEAD).skip(1).enumerate() {
            let body = part.split("<pre>").nth(1).unwrap();
            let body = body.split("</pre>").next().unwrap();
            assert!(
                part.contains(&format!("money of epoch {} ", e % 2)),
                "{name}"
            );
            policies.insert(body.to_owned());
        }
        assert_eq!(policies.len(), 2 * wallets, "{name}: one policy per epoch");
    }
}
