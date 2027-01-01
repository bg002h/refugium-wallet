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

use mr_codec::sitting::kit_files::{Passphrase, check_code};
use refugium_node::node::Tip;
use refugium_view::kits::cover::InBox;
use refugium_view::kits::moves::Move;
use refugium_view::kits::page::{
    NoPage, Page, Press, box_page, kit_of, make_page, page_of, unwritten,
};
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
    let plates = mr_codec::api::record_plates(
        card.clone(),
        keys,
        mr_codec::Network::Signet,
        mr_codec::api::PlateUse::Cut,
    )
    .expect("plates");
    let mut v = vec![
        record(CARD_TEXT, card.join("\n")),
        record(CARD_DIGEST, digest),
        record(NETWORK, "signet"),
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
const CV_21_HEAD: &str = "The policy of ";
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
    assert!(text(&hal).contains("choose Send"), "{}", text(&hal));
    for p in [&bob, &fay, &hal] {
        // No page asks for typed commands; mr's own notes are their own part.
        assert!(!p.html.contains(CV_22_HEAD), "{}", p.file);
        assert!(!p.html.contains("sequence&quot;:65535"), "{}", p.file);
        assert!(!p.html.contains("import.json"), "{}", p.file);
    }
    let head = "The policy of Estate 3of5 for a signing device, for money of epoch 0 (Refugium Wallet shows it as ";
    let end = "). Refugium Wallet saves the same policy as a file, so that nobody has to type it. Money that came in after that day can be in a later epoch: Refugium Wallet has the policy for that too. This is it in print:</p>";
    let at = hal.html.split(head).nth(1).expect("CV-21");
    assert!(
        at.split("<pre>")
            .next()
            .unwrap()
            .contains(end.trim_start_matches(')')),
        "{at}"
    );
    for (p, wallets) in [(&fay, 3), (&hal, 1)] {
        assert_eq!(count(&p.html, CV_21_HEAD), wallets, "{}", p.file);
        assert_eq!(count(&p.html, TEMPLATE), wallets, "{}", p.file);
    }
    assert_eq!(count(&bob.html, CV_21_HEAD), 0);
    assert_eq!(count(&bob.html, TEMPLATE), 0);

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

/// What stands in quotes on a page is on a screen, letter for letter: the program's own words, and
/// the words of Bitcoin Core's window (31.1), which are not ours.
#[test]
fn kits_page_quotes_the_screens() {
    use refugium_view::restore::policy::{POLICY_HEADING, POLICY_SAVE};
    use refugium_view::send;
    const START: &str = include_str!("../../mr-gui-ui/ui/start.slint");
    const OPEN: &str = "Open a Refugium from its plates";
    assert!(START.contains(&format!("\"{OPEN}\"")));
    let wait = refugium_view::dashboard::format::wait_text(65_535);
    let choice = send::an_heir_whose_money_must_rest(&wait);
    let ours = [
        OPEN,
        send::EVERYTHING_LABEL,
        send::EVERYTHING_RESTED_LABEL,
        send::WHO_WILL_SIGN,
        send::FEE_LABEL,
        send::BUILD_LABEL,
        send::SAVE_LABEL,
        POLICY_HEADING,
        &choice,
    ];
    let outside = ["Load PSBT from file…", "Broadcast Tx"];
    let records = real_family();
    let model = model_of(&records);
    let quoted = |name: &str| -> BTreeSet<String> {
        let p = page(&records, &model, name, 331_300);
        let mut all = BTreeSet::new();
        for part in &p.cover {
            assert_eq!(part.matches('"').count() % 2, 0, "{part}");
            // The notes behind the page have a heading of mr's that TO SPEND names.
            if !part.starts_with("TO SPEND.") {
                all.extend(part.split('"').skip(1).step_by(2).map(str::to_owned));
            }
        }
        for q in &all {
            assert!(
                ours.contains(&q.as_str()) || outside.contains(&q.as_str()),
                "{name}: \"{q}\" is on no screen"
            );
        }
        all
    };
    let set = |v: &[&str]| -> BTreeSet<String> { v.iter().map(|q| (*q).to_owned()).collect() };
    assert_eq!(
        quoted("bob"),
        set(&[
            OPEN,
            send::BUILD_LABEL,
            send::SAVE_LABEL,
            POLICY_HEADING,
            outside[0],
            outside[1]
        ])
    );
    let both = [
        OPEN,
        send::FEE_LABEL,
        send::BUILD_LABEL,
        send::SAVE_LABEL,
        POLICY_HEADING,
        outside[0],
        outside[1],
    ];
    let mut fay = set(&both);
    fay.insert(send::EVERYTHING_LABEL.to_owned());
    assert_eq!(quoted("fay"), fay);
    let mut hal = set(&both);
    hal.extend(set(&[
        send::WHO_WILL_SIGN,
        &choice,
        send::EVERYTHING_RESTED_LABEL,
    ]));
    assert_eq!(quoted("hal"), hal);
    let extras = [
        "An heir whose money must rest 52,560 blocks (328 to 402 days) and whose date must have come, alone",
        "An heir whose money must rest about 356 days, alone",
        "An heir whose money must rest 26,280 blocks (164 to 201 days), alone",
        "An heir whose money must rest 65,535 blocks (409 to 501 days) and whose date must have come, alone",
        "An heir whose money must rest about 355 days and whose date must have come, alone",
        "Several keys together, once the money has rested 52,560 blocks (328 to 402 days)",
        "Several keys together, once the money has rested 52,560 blocks (328 to 402 days) and their date has come",
    ];
    for r in [variant!("v4"), variant!("v6")] {
        let m = model_of(&r);
        for person in m.people() {
            for para in page(&r, &m, &person.name, 331300).cover {
                if !para.starts_with("TO SPEND.") {
                    for label in para.split('"').skip(1).step_by(2) {
                        assert!(
                            ours.contains(&label)
                                || outside.contains(&label)
                                || extras.contains(&label),
                            "{label}"
                        );
                    }
                }
            }
        }
    }
    // "save the policy as a file": the card's button.
    assert_eq!(POLICY_SAVE, "Save as a file…");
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
        let died = p.cover.iter().position(|s| s.starts_with(DIED)).unwrap();
        assert!(spend < died && died < date);
        assert_eq!(count(&text(&p), DIED), 1);
        assert_eq!(count(&text(&p), CHECK), 1);
        let no = made(&records, &model, "Bob", &synced(331_300), true);
        assert!(matches!(no, Err(NoPage::NoAddress(_))), "{no:?}");
    }
}

fn other_locks() {
    let records = variant!("v4");
    let bob = page(&records, &model_of(&records), "Bob", 331300);
    assert_eq!(text(&bob), include_str!("goldens/kits/cover_v4_bob.txt"));
}

#[test]
fn kits_two_kinds_of_date() {
    let records = variant!("v7");
    let model = model_of(&records);
    let node = synced(331300);
    let mut said = String::new();
    for name in ["Fay", "Hal"] {
        let lines = unwritten(&records, &model, who(&model, name), &node);
        assert!(!lines.is_empty());
        assert_eq!(
            made(&records, &model, name, &node, false).err(),
            Some(NoPage::Unwritten(lines.clone()))
        );
        said.push_str(&format!("{name}: {}\n", lines.join(" | ")));
    }
    assert_eq!(said, include_str!("goldens/kits/unwritten_v7.txt"));
}

#[test]
fn kits_taproot_no_together() {
    let r = variant!("v8");
    let m = model_of(&r);
    for name in ["Bob", "Hal"] {
        let p = text(&page(&r, &m, name, 331300));
        assert!(!p.contains("TO SPEND TOGETHER"));
        if name == "Hal" {
            assert!(p.contains("WHEN THE DATE HAS COME") && p.contains("sign a taproot script"));
        }
    }
}

#[test]
fn kits_new_paths_covers() {
    for (card, r, names) in [
        (
            "v4",
            variant!("v4"),
            &["Fay", "Hal", "Eve", "Gus", "Dan"][..],
        ),
        (
            "v6",
            variant!("v6"),
            &["Fay", "Hal", "Gus", "Bob", "Eve"][..],
        ),
        ("v3", variant!("v3"), &["Fay"][..]),
    ] {
        let m = model_of(&r);
        for &name in names {
            let actual = text(&page(&r, &m, name, 331300));
            let file = format!(
                "tests/goldens/kits/cover_{card}_{}.txt",
                name.to_lowercase()
            );
            assert_eq!(actual, std::fs::read_to_string(&file).unwrap(), "{file}");
        }
    }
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
}

fn box_pages() {
    let records = real_family();
    let mut model = model_of(&records);
    all_checked(&mut model, "box_pages_all", &[]);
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
        text(&root).contains("1 root plate, from which SEED F grows."),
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
        let head = format!("7158f72c1db9fe83:@{seat}=sc:");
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
        let mut locks: Vec<u64> = Vec::new();
        for (e, part) in p.html.split(CV_21_HEAD).skip(1).enumerate() {
            let body = part.split("<pre>").nth(1).unwrap();
            let body = body.split("</pre>").next().unwrap();
            assert!(
                part.contains(&format!("money of epoch {} ", e % 2)),
                "{name}"
            );
            let lock = body.rsplit("after(").next().unwrap();
            locks.push(lock.split(')').next().unwrap().parse().unwrap());
            policies.insert(body.to_owned());
        }
        assert_eq!(policies.len(), 2 * wallets, "{name}: one policy per epoch");
        assert!(
            locks.chunks(2).all(|c| c[0] < c[1]),
            "{name}: epoch 0's date lock is the earlier one: {locks:?}"
        );
    }
}

/// Read and accept a check file for one seed, with its answer about a passphrase.
fn read_passphrase(model: &mut KitsModel, dir: &str, letter: char, seat: u8, answer: Passphrase) {
    let request = save_request(model, &scratch(dir));
    let mut file = check_file(model, &request, letter, seat);
    file.passphrase = answer;
    let text_of_file = file.to_text();
    let found = model.read_check(text_of_file.as_bytes()).expect("read");
    let mv = model
        .code_typed(&found, &check_code(text_of_file.as_bytes()))
        .expect("the code agrees");
    do_move(model, mv);
}

fn typed_names(names: &[&str], owner: u8, one_person: &[&str]) -> Names {
    Names {
        by_seat: names
            .iter()
            .enumerate()
            .map(|(s, n)| (u8::try_from(s).unwrap(), (*n).to_owned()))
            .collect(),
        owner,
        one_person: one_person.iter().map(|n| (*n).to_owned()).collect(),
    }
}

const FAMILY_NAMES: [&str; 8] = ["Alice", "Fay", "Bob", "Cara", "Dan", "Eve", "Gus", "Hal"];

/// The family without `mr`'s notes, its names typed.
fn unnoted(names: &Names) -> (Vec<Record>, KitsModel) {
    let bare = setup();
    let model = KitsModel::open(&bare, seams(), Some(names), false).expect("the page opens");
    (bare, model)
}

/// Spec 8.4: who "can still use" a wallet holds no seat of the owner and reaches the keys.
#[test]
fn kits_still_use_needs_the_keys() {
    let records = variant!("joint");
    let model = model_of(&records);
    let fay = page(&records, &model, "Fay", 331_300);
    assert!(
        !text(&fay).contains("can still use Joint"),
        "{}",
        text(&fay)
    );
    assert_eq!(
        para(&fay, DIED),
        "IF ALICE HAS DIED, KEEP EVERY STEEL PLATE AND EVERY PAPER YOU FIND AMONG ALICE'S THINGS. \
         THROW NOTHING AWAY. Bob and Cara can still use Two of three. Talk to them."
    );
}

/// The owner is not always a woman: a page read after a man's death must not say "HER THINGS".
#[test]
fn kits_pages_call_nobody_she_or_he() {
    let records = variant!("three");
    let mut model = model_of(&records);
    let bob = who(&model, "Bob");
    let pending = model
        .propose(&Move::Brought {
            person: bob,
            seat: 3,
        })
        .expect("brought");
    model.commit(pending, Ok(())).expect("saved");
    let family = real_family();
    let pages = [
        text(&page(&records, &model, "Bob", 331_300)),
        text(&page(&family, &model_of(&family), "Fay", 331_300)),
    ];
    for page in pages {
        for word in page.split(|c: char| !c.is_alphanumeric()) {
            assert!(
                !["she", "her", "hers", "he", "his", "him"].contains(&&*word.to_lowercase()),
                "{word:?} in: {page}"
            );
        }
    }
}

/// CV-08a: once the block or date has come, another's path is said as open now.
#[test]
fn kits_others_can_now() {
    let records = real_family();
    let model = model_of(&records);
    const REST: &str = "Hal can later spend from Estate 3of5 without you: money that has rested \
                        for 65,535 blocks (409 to 501 days).";
    for blocks in [1_260_000, 1_261_000, 2_000_000] {
        let bob = page(&records, &model, "bob", blocks);
        assert_eq!(
            para(&bob, "OTHERS CAN SPEND WITHOUT YOU."),
            format!(
                "OTHERS CAN SPEND WITHOUT YOU. Fay can now spend from Family 2of3 without you. \
                 {REST} Fay can now spend from Estate 3of5 without you."
            ),
            "{blocks}"
        );
        assert!(!text(&bob).contains("expected between"), "{}", text(&bob));
        assert!(!text(&bob).contains("LATER, OTHERS"), "{}", text(&bob));
    }
    let before = page(&records, &model, "bob", 1_259_999);
    assert!(
        para(&before, "LATER, OTHERS").contains("Fay can later spend from Family 2of3"),
        "{}",
        text(&before)
    );

    // A calendar date that has come, beside paths still to come.
    let records = variant!("v4");
    let model = model_of(&records);
    let early = page(&records, &model, "Bob", 331_300);
    assert!(para(&early, "LATER, OTHERS").contains("from 18 May 2033."));
    let after = page(&records, &model, "Bob", 700_000);
    let others = para(&after, "OTHERS CAN SPEND WITHOUT YOU.");
    assert!(
        others.contains("Eve can now spend from Calendar without you."),
        "{others}"
    );
    assert!(others.contains("Hal can later spend from Days without you"));
    assert!(others.contains("Gus and Dan can later spend from Group without you"));
    assert!(!others.contains("18 May 2033"), "{others}");
}

/// Spec 8.4 (CV-20): a page without notes never sends the reader to them.
#[test]
fn kits_no_notes_steps() {
    let (bare, model) = unnoted(&typed_names(&FAMILY_NAMES, 0, &[]));
    for name in FAMILY_NAMES {
        let p = page(&bare, &model, name, 331_300);
        assert!(
            !p.html.contains("in the notes behind this page"),
            "{name}: {}",
            text(&p)
        );
        assert_eq!(
            para(&p, "TO SPEND."),
            "TO SPEND. Use a new or empty device, and no other unless its own seed is backed up: the seed you load replaces the one the device holds. Put plate 1's seed into a signing device. If it can scan a seed code, \
             scan the square code on the plate. If not, it needs words. Get them with the \
             program ms on a computer that never goes online: type ms decode - and press Enter, \
             type the ms1 line of the plate, press Enter, then press Ctrl and D. Type the words \
             it shows into the device. Never type the ms1 line into the device. If you wrote words from a plate on paper, burn that paper when the device has them.",
            "{name}"
        );
    }
}

/// Spec 8.6: the box's page says which of its seeds needs a passphrase.
#[test]
fn kits_box_passphrase() {
    let records = real_family();
    let mut model = model_of(&records);
    let node = synced(331_300);
    all_checked(&mut model, "kits_box_passphrase_all", &[]);
    read_passphrase(&mut model, "kits_box_passphrase", 'E', 1, Passphrase::Typed);
    const SAID: &str = "SEED E also needs a passphrase, which is not on the plate. Without it a \
                        device shows a wrong, empty wallet.";
    let own: BTreeMap<u8, InBox> = (0..8).map(|s| (s, InBox::Own)).collect();
    let boxed = |seat: u8, answer: InBox| {
        let mut a = own.clone();
        a.insert(seat, answer);
        let p = box_page(&records, &model, &a, &node).expect("the box's page");
        para(&p, "WHAT IT CAN DO").to_owned()
    };
    for (seat, answer) in [(0, InBox::Own), (1, InBox::Root)] {
        let can = boxed(seat, answer);
        assert!(can.ends_with(&format!(" {SAID}")), "{can}");
        assert_eq!(count(&can, "passphrase,"), 1, "{can}");
    }
    // A card missing: the box opens nothing by itself, and the seed still needs its passphrase.
    let can = boxed(3, InBox::No { card: false });
    assert!(can.ends_with(&format!(" {SAID}")), "{can}");
    // The seed is not in this box.
    let can = boxed(1, InBox::No { card: true });
    assert!(!can.contains("passphrase"), "{can}");
}

/// Spec 8.1: a square that cannot be drawn refuses the page.
#[test]
fn kits_square_refused() {
    let records = real_family();
    let model = model_of(&records);
    let node = synced(331_300);
    let press = Press {
        node: &node,
        address: None,
        release: false,
    };
    let bob = who(&model, "bob");
    let no_keys = |s: &str| {
        if s.starts_with("@0=") {
            None
        } else {
            square(s)
        }
    };
    let got = make_page(&records, &model, bob, &press, &no_keys);
    let line = page(&records, &model, "bob", 331_300).squares;
    let line = line.iter().find(|s| s.starts_with("@0=")).expect("a key");
    let head: String = line.chars().take(20).collect();
    assert_eq!(
        got.err(),
        Some(NoPage::NoSquare(format!(
            "The square for {head} could not be drawn. The page was not made."
        )))
    );
}

/// Spec 8.1: with a synced node, a failure is not said as waiting for one.
#[test]
fn kits_page_failure_said() {
    let records = real_family();
    let model = model_of(&records);
    let node = synced(331_300);
    let press = Press {
        node: &node,
        address: None,
        release: false,
    };
    let failed = Some(NoPage::Failed(
        "The page could not be made. Nothing was saved. Close the Refugium, open it again and \
         try once more."
            .to_owned(),
    ));
    let bob = who(&model, "bob");
    assert_eq!(make_page(&[], &model, bob, &press, &square).err(), failed);
    let kit = kit_of(&records, &model, bob).expect("a kit");
    assert_eq!(
        page_of(&[], &model, bob, &kit, &press, &square).err(),
        failed
    );
    let own: BTreeMap<u8, InBox> = (0..8).map(|s| (s, InBox::Own)).collect();
    assert_eq!(box_page(&[], &model, &own, &node).err(), failed);
}

/// Spec 8.4 (CV-20): `mr`'s notes of another card's set are no notes.
#[test]
fn kits_notes_of_this_card() {
    const SET: &str = "7158f72c1db9fe83";
    let other = with_notes(setup(), &CREATE.replace(SET, "0000000000000000"));
    let model = model_of(&other);
    let p = page(&other, &model, "bob", 331_300);
    assert_eq!(
        p.cover.last().unwrap(),
        "This Refugium was opened without its notes, so this page has none behind it. Recover \
         with Refugium Wallet."
    );
    assert!(!p.html.contains("kit Bob (co-signer"), "{}", p.html);
    let own = page(&real_family(), &model_of(&real_family()), "bob", 331_300);
    assert!(own.html.contains("kit Bob (co-signer"), "{}", own.html);
}

const DIED_HEAD: &str = "IF ALICE HAS DIED";

/// Spec 8.3 and 8.4, the owner's own page: no sentence tells the owner to ask herself.
#[test]
fn kits_owner_page() {
    let records = real_family();
    let model = model_of(&records);
    let alice = page(&records, &model, "Alice", 331_300);
    assert_eq!(
        para(&alice, "IF A PLATE"),
        "IF A PLATE IS LOST OR STOLEN. Open the Kits page of Refugium Wallet today and press \
         [This kit is gone]."
    );
    assert!(
        alice.cover.last().unwrap().starts_with("IF A PLATE"),
        "{}",
        text(&alice)
    );
    for line in &alice.cover[1..] {
        assert!(!line.contains("Alice"), "{line}");
    }

    // An owner whose own money is behind a date, and one behind a waiting time.
    for (owner, before) in [(1u8, "BEFORE THEN"), (7, "BEFORE THAT")] {
        let names = typed_names(&FAMILY_NAMES, owner, &[]);
        let (bare, mut model) = unnoted(&names);
        let name = FAMILY_NAMES[usize::from(owner)];
        let p = page(&bare, &model, name, 331_300);
        assert_eq!(
            para(&p, before),
            format!(
                "{before} you can see the money, but your kit cannot move it. If you opened this \
                 bag early, the money has not moved. Hide plate 1 where only you can reach it."
            )
        );
        assert_eq!(
            para(&p, "NO STRANGER"),
            "NO STRANGER CAN MAKE YOUR KIT WORK SOONER. Never give, send, photograph or read out \
             plate 1 to anybody. The same holds for its words. Whoever asks for them, by phone, by letter or at your door, is a thief, even one who says the bank, the police, a court or the makers of this program sent them."
        );
        assert_eq!(
            para(&p, "CHECK EVERY"),
            "CHECK EVERY WALLET, EVEN IF ONE IS EMPTY. If all are empty, you may have made a \
             newer kit. Look for a kit with a later date."
        );
        assert!(!text(&p).contains("HAS DIED"), "{}", text(&p));
        for line in &p.cover[1..] {
            assert!(!line.contains(name), "{line}");
        }
        if owner == 1 {
            assert!(
                para(&p, "WHEN YOU CAN SPEND")
                    .ends_with(" You may have moved a date later. Refugium Wallet shows it."),
                "{}",
                text(&p)
            );
            read_passphrase(&mut model, "kits_owner_page", 'E', 1, Passphrase::Typed);
            let person = who(&model, name);
            do_move(&mut model, Move::Arranged { person });
            let p = page(&bare, &model, name, 331_300);
            assert!(text(&p).contains("also needs a passphrase"), "{}", text(&p));
            assert!(!text(&p).contains("arranged to give"), "{}", text(&p));
        }
    }
    let p = page(&records, &model, "bob", 331_300);
    assert!(
        !para(&p, "IF A PLATE").contains("Kits page"),
        "{}",
        text(&p)
    );
    let p = page(&records, &model, "fay", 331_300);
    assert!(para(&p, DIED_HEAD).contains("KEEP EVERY STEEL PLATE"));
}

/// Spec 8.6: the box without the owner's card does not send the reader to the owner.
#[test]
fn kits_box_owner_card() {
    let records = real_family();
    let mut model = model_of(&records);
    all_checked(&mut model, "kits_box_owner_all", &[]);
    let node = synced(331_300);
    let own: BTreeMap<u8, InBox> = (0..8).map(|s| (s, InBox::Own)).collect();
    let cannot = |seats: &[u8]| {
        let mut a = own.clone();
        for &s in seats {
            a.insert(s, InBox::No { card: false });
        }
        let p = box_page(&records, &model, &a, &node).expect("the box's page");
        para(&p, "WHAT IT CAN DO").to_owned()
    };
    const HEAD: &str = "WHAT IT CAN DO. These plates open no wallet by themselves: the card with \
                        the key of";
    assert_eq!(
        cannot(&[0]),
        format!("{HEAD} Alice is not here. Look for it among Alice's things.")
    );
    assert_eq!(
        cannot(&[0, 3]),
        format!(
            "{HEAD} Cara and Alice is not here. Ask Cara for it. Look for it among Alice's things."
        )
    );
    assert_eq!(
        cannot(&[3]),
        format!("{HEAD} Cara is not here. Ask Cara for it.")
    );
}

/// Spec 8.3 (TO LOOK): the page holds no wallet birth code and says so.
#[test]
fn kits_birth_code_said() {
    let records = real_family();
    let model = model_of(&records);
    for name in FAMILY_NAMES {
        let p = page(&records, &model, name, 331_300);
        assert!(
            para(&p, "TO LOOK.").ends_with(
                " It asks for a wallet birth code: this page has none, go on without it."
            ),
            "{}",
            text(&p)
        );
    }
}

/// Spec 8.6: one holder and one root plate are said in the singular.
#[test]
fn kits_box_one_of() {
    let names = typed_names(
        &["Alice", "Fay", "Fay", "Fay", "Fay", "Fay", "Fay", "Fay"],
        0,
        &["fay"],
    );
    let (bare, model) = unnoted(&names);
    let node = synced(331_300);
    let mut a: BTreeMap<u8, InBox> = (0..8).map(|s| (s, InBox::Own)).collect();
    a.insert(1, InBox::Root);
    let p = box_page(&bare, &model, &a, &node).expect("the box's page");
    assert_eq!(
        para(&p, "THERE ARE KITS."),
        "THERE ARE KITS. Fay holds or will hold a kit of their own."
    );
    assert!(
        para(&p, "WHAT IS IN THIS BOX.").contains(" 1 root plate, from which SEED E grows."),
        "{}",
        text(&p)
    );
}

/// Spec 8.2: the plates of a line, and sets that are no k of n.
#[test]
fn kits_plate_texts() {
    let names = typed_names(
        &["Alice", "Fay", "Bob", "Bob", "Dan", "Dan", "Gus", "Hal"],
        0,
        &["bob", "dan"],
    );
    let (bare, model) = unnoted(&names);
    let bob = page(&bare, &model, "Bob", 331_300);
    let what = para(&bob, "WHAT YOU CAN DO");
    assert!(what.contains(" (plates 1 and 1b)."), "{what}");
    assert!(
        para(&bob, "TO SPEND.").contains("needs plates 1 and 1b"),
        "{}",
        text(&bob)
    );

    // Cara holds two of the other seats, so the sets that sign with Bob differ in size.
    let names = typed_names(
        &["Alice", "Fay", "Bob", "Cara", "Cara", "Eve", "Gus", "Hal"],
        0,
        &["cara"],
    );
    let (bare, model) = unnoted(&names);
    let bob = page(&bare, &model, "Bob", 331_300);
    let what = para(&bob, "WHAT YOU CAN DO");
    assert!(what.contains(", or with "), "{what}");
}

/// Spec 5.6: a page made before the passphrase was known or arranged is not the page to pack.
#[test]
fn kits_passphrase_empties_the_page() {
    let records = real_family();
    let mut model = model_of(&records);
    let fay = who(&model, "fay");
    let page_day = |m: &KitsModel| m.person_state(fay).and_then(|s| s.page.clone());
    let made_now = |m: &mut KitsModel| do_move(m, Move::PageMade { person: fay });
    let read = |m: &mut KitsModel, dir: &str, answer| read_passphrase(m, dir, 'E', 1, answer);

    made_now(&mut model);
    read(&mut model, "kits_pass_none", Passphrase::None);
    assert!(page_day(&model).is_some(), "no passphrase, as before");
    do_move(&mut model, Move::Arranged { person: fay });
    assert!(page_day(&model).is_some(), "arranged, no passphrase");

    let mut model = model_of(&records);
    made_now(&mut model);
    read(&mut model, "kits_pass_typed", Passphrase::Typed);
    assert_eq!(page_day(&model), None, "a passphrase was learned");
    made_now(&mut model);
    read(&mut model, "kits_pass_again", Passphrase::Typed);
    assert!(page_day(&model).is_some(), "the same answer");
    do_move(&mut model, Move::Arranged { person: fay });
    assert_eq!(page_day(&model), None, "arranged: CV-11 is not on the page");
    made_now(&mut model);
    do_move(&mut model, Move::Arranged { person: fay });
    assert!(page_day(&model).is_some(), "arranged before");
    read(&mut model, "kits_pass_gone", Passphrase::None);
    assert_eq!(page_day(&model), None, "the passphrase is gone");
}

/// CV-03 past mr's cap of signing sets, on a card `mr create` made: 7 of 15 keys.
#[test]
fn kits_many_sets_named() {
    let records = variant!("big");
    let model = model_of(&records);
    let p1 = page(&records, &model, "P1", 331_300);
    assert_eq!(
        para(&p1, "WHAT YOU CAN DO"),
        "WHAT YOU CAN DO. See the money. Get a new receiving address. Spend from Big together \
         with six of Alice, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12, P13 and P14. You \
         cannot spend alone."
    );
    let fay = page(&records, &model, "Fay", 331_300);
    assert!(
        para(&fay, DIED).ends_with(
            "P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12, P13 and P14 can still use Big. \
             Talk to them."
        ),
        "{}",
        text(&fay)
    );
}

/// Every seed of the family with its check file read, no passphrase, but for the seats `but`.
fn all_checked(model: &mut KitsModel, dir: &str, but: &[u8]) {
    for (seat, letter) in (0u8..).zip(['O', 'E', 'F', 'C', 'J', 'L', 'B', 'H']) {
        if !but.contains(&seat) {
            let dir = format!("{dir}_{seat}");
            read_passphrase(model, &dir, letter, seat, Passphrase::None);
        }
    }
}

/// Spec 8.6: a box page made before a seed's check says that the check is missing.
#[test]
fn kits_box_unchecked_said() {
    let records = real_family();
    let mut model = model_of(&records);
    let node = synced(331_300);
    all_checked(&mut model, "kits_box_unchecked_all", &[1, 2]);
    let own: BTreeMap<u8, InBox> = (0..8).map(|s| (s, InBox::Own)).collect();
    let made = |m: &KitsModel, a: &BTreeMap<u8, InBox>| {
        let p = box_page(&records, m, a, &node).expect("the box's page");
        (para(&p, "WHAT IT CAN DO").to_owned(), p.make_again())
    };
    const ONE: &str = "SEED E had not been checked when this page was made. It may also need a \
                       passphrase, which is not on the plate. Without it a device shows a wrong, \
                       empty wallet.";
    const TWO: &str = "SEED E and SEED F had not been checked when this page was made. Each may \
                       also need a passphrase, which is not on the plate. Without it a device \
                       shows a wrong, empty wallet.";
    const F_NEEDS: &str = "SEED F also needs a passphrase, which is not on the plate. Without it \
                           a device shows a wrong, empty wallet.";

    let (can, again) = made(&model, &own);
    assert!(can.ends_with(&format!(" {TWO}")), "{can}");
    assert_eq!(count(&can, "had not been checked"), 1, "{can}");
    assert_eq!(
        again.as_deref(),
        Some("Make this page again after SEED E and SEED F are checked.")
    );
    // A person's page made before the check is right as it is: reading a check that brings a
    // passphrase empties it (kits_passphrase_empties_the_page).
    let fay = page(&records, &model, "Fay", 331_300);
    assert!(!text(&fay).contains("had not been checked"));
    assert_eq!(fay.make_again(), None);

    // The sentence of a seed known to need one stands first, though its seat is higher.
    read_passphrase(
        &mut model,
        "kits_box_unchecked_f",
        'F',
        2,
        Passphrase::Typed,
    );
    let (can, again) = made(&model, &own);
    assert!(can.ends_with(&format!(" {F_NEEDS} {ONE}")), "{can}");
    assert_eq!(
        again.as_deref(),
        Some("Make this page again after SEED E is checked.")
    );

    // A missing card: the box opens nothing by itself, and the seed is still not checked.
    let mut gone = own.clone();
    gone.insert(3, InBox::No { card: false });
    let (can, _) = made(&model, &gone);
    assert!(can.ends_with(&format!(" {ONE}")), "{can}");

    // The seed is not in this box.
    let mut away = own.clone();
    away.insert(1, InBox::No { card: true });
    let (can, again) = made(&model, &away);
    assert!(!can.contains("had not been checked"), "{can}");
    assert_eq!(again, None);

    read_passphrase(&mut model, "kits_box_unchecked_e", 'E', 1, Passphrase::None);
    let (can, again) = made(&model, &own);
    assert!(!can.contains("had not been checked"), "{can}");
    assert_eq!(again, None);
}

/// Spec 8.3: CV-10 names the plate of the seed that has the passphrase.
#[test]
fn kits_cv10_names_its_plate() {
    let names = typed_names(
        &["Alice", "Fay", "Bob", "Bob", "Dan", "Dan", "Gus", "Hal"],
        0,
        &["bob", "dan"],
    );
    let (bare, mut model) = unnoted(&names);
    read_passphrase(&mut model, "kits_cv10_1b", 'C', 3, Passphrase::Typed);
    let bob = page(&bare, &model, "Bob", 331_300);
    let said = text(&bob);
    assert!(
        said.contains("Plate 1b is not enough. This seed also needs a passphrase"),
        "{said}"
    );
    assert!(!said.contains("Plate 1 is not enough."), "{said}");
}

/// The 7 of 15 card without `mr`'s notes, its sixteen names typed.
fn bare_big(names: &[&str], one_person: &[&str]) -> (Vec<Record>, KitsModel) {
    let mut bare = variant!("big");
    bare.pop();
    let names = typed_names(names, 0, one_person);
    let model = KitsModel::open(&bare, seams(), Some(&names), false).expect("the page opens");
    (bare, model)
}

/// Spec 8.4: past mr's cap, nobody "can still use" a wallet without enough keys left.
#[test]
fn kits_many_sets_need_keys_left() {
    // The owner holds nine of the fifteen seats: six are left, and seven must sign.
    let mut names = vec!["Alice"; 9];
    names.extend(["P9", "P10", "P11", "P12", "P13", "P14", "Fay"]);
    let (bare, model) = bare_big(&names, &["alice"]);
    let fay = page(&bare, &model, "Fay", 331_300);
    assert!(!text(&fay).contains("can still use"), "{}", text(&fay));

    // With eight seats seven are left.
    names[8] = "P8";
    let (bare, model) = bare_big(&names, &["alice"]);
    let fay = page(&bare, &model, "Fay", 331_300);
    assert!(
        text(&fay).contains("P8, P9, P10, P11, P12, P13 and P14 can still use "),
        "{}",
        text(&fay)
    );
}

/// CV-03 past mr's cap, one name holding several of the group's seats: names are not counted
/// as keys.
#[test]
fn kits_many_sets_one_name_twice() {
    let names = [
        "Alice", "P1", "P2", "P2", "P4", "P5", "P6", "P7", "P8", "P9", "P10", "P11", "P12", "P13",
        "P14", "Fay",
    ];
    let (bare, model) = bare_big(&names, &["p2"]);
    let p1 = page(&bare, &model, "P1", 331_300);
    let what = para(&p1, "WHAT YOU CAN DO");
    assert!(
        what.contains(
            " together with enough of Alice, P2, P4, P5, P6, P7, P8, P9, P10, P11, P12, P13 and \
             P14."
        ),
        "{what}"
    );
}

/// Spec 8.6: with one plate in the box, one plate is said.
#[test]
fn kits_box_one_plate() {
    let records = real_family();
    let model = model_of(&records);
    let node = synced(331_300);
    let mut a: BTreeMap<u8, InBox> = (0..8).map(|s| (s, InBox::No { card: true })).collect();
    a.insert(3, InBox::No { card: false });
    let can = |a: &BTreeMap<u8, InBox>| {
        let p = box_page(&records, &model, a, &node).expect("the box's page");
        para(&p, "WHAT IT CAN DO").to_owned()
    };
    for one in [InBox::Own, InBox::Root] {
        a.insert(0, one);
        assert!(
            can(&a).starts_with("WHAT IT CAN DO. This plate opens no wallet by itself: the card "),
            "{}",
            can(&a)
        );
    }
    a.insert(1, InBox::Own);
    assert!(
        can(&a).starts_with("WHAT IT CAN DO. These plates open no wallet by themselves: "),
        "{}",
        can(&a)
    );
}

#[test]
fn cover_distinguishes_original_executor_notes_from_the_current_card() {
    let notes = CREATE.replace(
        "kit Hal (heir):",
        "kit Hal (heir):\n    without the card and the mk1 plates, which are with executor Pat",
    );
    let records = with_notes(setup(), &notes);
    let model = model_of(&records);
    let hal = page(&records, &model, "Hal", 331_300);
    assert!(text(&hal).contains("This page includes the card"));
    assert!(!text(&page(&records, &model, "Fay", 331_300)).contains("This page includes the card"));
}

#[test]
fn cover_names_the_node_needed_to_restore() {
    let records = real_family();
    let model = model_of(&records);
    let p = page(&records, &model, "Hal", 331_300);
    assert!(para(&p, "TO LOOK.").contains("unpruned Bitcoin Core"));
}

/// The words made from a plate are the plate's secret: the page says so once beside the plate,
/// says it of the caller who asks only for the words, and of the expert.
#[test]
fn paper_walk_heir_h6_seed_words_not_named() {
    // One seed.
    let records = real_family();
    let model = model_of(&records);
    let fay = page(&records, &model, "fay", 331_300);
    let secret = para(&fay, "PLATE 1 (SEED ");
    assert!(
        secret.contains("Anyone who has it can sign as you. The 12 to 24 words you get from it are the same secret. Never photograph it."),
        "{secret}"
    );
    assert_eq!(
        para(&fay, "NO STRANGER"),
        "NO STRANGER CAN MAKE YOUR KIT WORK SOONER. Never give, send, photograph or read out plate 1 to anybody. The same holds for its words. Whoever asks for them, by phone, by letter or at your door, is a thief, even one who says the bank, the police, a court or the makers of this program sent them. Only Alice, in person, may ever need you to bring plate 1."
    );
    let before = para(&fay, "BEFORE YOU MOVE THE MONEY");
    assert!(
        before.ends_with(
            " Never give the expert plate 1 or the words from it, and never let the expert type them."
        ),
        "{before}"
    );
    // Several seeds.
    let records = variant!("two");
    let model = model_of(&records);
    let bob = page(&records, &model, "Bob", 331_300);
    let secret = para(&bob, "PLATES 1 (SEED ");
    assert!(
        secret.contains("Anyone who has one of them can sign as you. The 12 to 24 words you get from any of them are the same secret as that plate. Never photograph them."),
        "{secret}"
    );
    let before = para(&bob, "BEFORE YOU MOVE THE MONEY");
    assert!(
        before.ends_with(" Never give the expert any of your seed plates or the words from it, and never let the expert type them."),
        "{before}"
    );
}

#[test]
fn kits_every_page_says() {
    for r in [
        real_family(),
        variant!("v1c"),
        variant!("v1h"),
        variant!("v2"),
        variant!("v4"),
        variant!("v6"),
    ] {
        let m = model_of(&r);
        for person in m.people() {
            let p = page(&r, &m, &person.name, 331300);
            let s = text(&p);
            let owner = person.name.eq_ignore_ascii_case("alice");
            assert_eq!(count(&s, "IF YOU CANNOT READ ALL OF A SEED PLATE."), 1);
            assert_eq!(count(&s, DIED), usize::from(!owner), "{}", person.name);
            let joint = p
                .cover
                .iter()
                .any(|para| para.starts_with("TO SPEND TOGETHER"));
            assert_eq!(joint, s.contains("together with "), "{}", person.name);
            assert_eq!(
                s.contains("begin with "),
                s.contains("you need the others that your line names")
            );
            if let Some((_, rest)) = s.split_once("do not begin here: begin with ") {
                for h in rest.split_once(", below.").unwrap().0.split(" or ") {
                    assert!(
                        p.cover
                            .iter()
                            .any(|line| line.starts_with(&format!("{h}."))),
                        "{h}"
                    );
                }
            }
            if owner && s.contains("WHAT YOU CAN DO.") {
                assert!(!s.contains("NO STRANGER"));
            }
        }
    }
}

#[test]
fn lw_kits_kinds() {
    use refugium_view::kits::paths::{Kind::*, kinds};
    let records = variant!("v9");
    let model = model_of(&records);
    let rows = |name: &str| {
        let own = model.people()[who(&model, name)].seats();
        model
            .wallets()
            .iter()
            .flat_map(|w| kinds(&w.paths, &own).into_iter().map(|(_, kind)| kind))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        rows("Alice"),
        [Date, Date, Rest, Rest, DateTogether, Date, Rest]
    );
    assert_eq!(rows("Fay"), [Date, Rest, Date, Date]);
    assert_eq!(rows("Bob"), [DateTogether]);
}
#[test]
fn lw_kits_covers() {
    let records = variant!("v9");
    let model = model_of(&records);
    for name in ["Alice", "Fay", "Bob"] {
        let body = text(&page(&records, &model, name, 331300));
        let path = format!("tests/goldens/kits/cover_v9_{}.txt", name.to_lowercase());
        assert!(body.contains(
            "Never send only a part: others whose time has come can take what you leave behind."
        ));
        assert!(!body.contains("what you leave behind can be locked again"));
        assert_eq!(body, std::fs::read_to_string(path).unwrap());
    }
}

#[path = "support/locked.rs"]
mod locked_fixture;

fn lw_held(model: &KitsModel, coins: &[(usize, u64, u64)]) -> refugium_view::kits::gone::Held {
    use refugium_view::dashboard::grid::{GridCoin, GridRead, GridWallet};
    let ds = locked_fixture::watch();
    let wallets = coins
        .iter()
        .map(|&(k, e, n)| {
            let d = refugium_view::wallet::wallet_descriptor(&ds, k, e).unwrap();
            GridWallet {
                k,
                e,
                s: 0,
                label: d.label.clone(),
                descriptor: d.descriptor.clone(),
                coins: vec![GridCoin {
                    before: None,
                    sats: 100000,
                    confirmations: n,
                    txid: String::new(),
                    vout: 0,
                    time: None,
                }],
            }
        })
        .collect();
    refugium_view::kits::gone::held_of(
        model,
        &GridRead {
            wallets,
            set_id: model.record().set.clone(),
            complete: true,
            ..Default::default()
        },
    )
    .unwrap()
}
fn lw_lost(node: &NodeView, coins: &[(usize, u64, u64)]) -> String {
    let records = variant!("v9");
    let model = model_of(&records);
    let held = lw_held(&model, coins);
    refugium_view::kits::gone::danger_lines(&records, &model, who(&model, "Fay"), node, Some(&held))
        .unwrap()
        .join(" ")
}
#[test]
fn lw_gone() {
    let s = lw_lost(&synced(331300), &[(0, 0, 301), (2, 0, 26280)]);
    assert!(
        s.contains("Nobody, you included, can move this money before block 400,000"),
        "{s}"
    );
    assert!(!s.contains("Refresh the wait"));
    assert!(s.contains("Only those whose way to spend is open now can sign. Open Rest lock"));
}
#[test]
fn lw_gone_more() {
    let s = lw_lost(&synced(331300), &[(2, 0, 301)]);
    assert!(s.contains("More becomes at risk as it rests longer. Nobody, you included, can move this money before block 357,280"),"{s}");
}
#[test]
fn lw_gone_two_epochs() {
    let c = [(0, 1, 500), (0, 0, 301)];
    let s = lw_lost(&synced(331300), &c);
    assert!(s.contains("before block 400,000, estimated between"), "{s}");
    let s = lw_lost(&synced(400000), &c);
    assert!(
        s.contains("Only those whose way to spend is open now can sign. Open Block lock"),
        "{s}"
    );
}
#[test]
fn lw_gone_unconfirmed() {
    let s = lw_lost(&synced(331300), &[(0, 0, 0)]);
    assert!(
        s.contains("Then open Block lock with a node connected"),
        "{s}"
    );
    assert!(!s.contains("No synced node"));
}
#[test]
fn lw_gone_thief_first() {
    let mut node = synced(331300);
    node.tip.as_mut().unwrap().mediantime = 2000073601;
    let s = lw_lost(&node, &[(5, 0, 301)]);
    assert!(
        s.contains("Only those whose way to spend is open now can sign. Open Both kinds"),
        "{s}"
    );
}
#[test]
fn lw_gone_no_node() {
    let mut n = synced(331300);
    n.tip = None;
    for state in ["Not connected", "Syncing"] {
        n.state = state.into();
        let s = lw_lost(&n, &[]);
        assert!(s.contains("At risk now: not known, because no synced node is available. Treat it as everything in Rest lock. Make new wallets without this seed now."),"{s}");
        assert!(
            s.contains(
                "before block 500,000. Make new wallets without this seed now. Then open Block lock"
            ),
            "{s}"
        );
        assert!(s.contains(
            "No synced node is available, so this program cannot see whether that block has come."
        ));
    }
}
#[test]
fn lw_gone_other_has_it() {
    let records = variant!("v9");
    let model = model_of(&records);
    let held = lw_held(&model, &[(0, 0, 301)]);
    let mut node = synced(331300);
    for synced in [true, false] {
        if !synced {
            node.tip = None;
        }
        let text = refugium_view::kits::gone::somebody_else_at(
            &records,
            &model,
            who(&model, "Fay"),
            who(&model, "Bob"),
            &node,
            Some(&held),
        )
        .unwrap();
        assert_eq!(
            text[0].contains(
                "Nobody, you included, can move the money in Block lock before block 400,000"
            ),
            synced,
            "{text:?}"
        );
    }
}

#[test]
fn lw_neutral_kit_title() {
    let output = include_str!("goldens/kits/v9.create.txt")
        .replace("refuge 0 \"Block lock\" (shape", "refuge 0 (shape");
    let records = minted(&output);
    let p = page(&records, &model_of(&records), "Alice", 331300);
    assert!(text(&p).contains("Locked at first, two ways to spend"));
}

#[test]
fn skp_two_copies_with_and_without_notes() {
    let names = typed_names(
        &["Alice", "Fay", "Bob", "Bob", "Dan", "Eve", "Gus", "Hal"],
        0,
        &["bob"],
    );
    let (bare, mut model) = unnoted(&names);
    let bob = who(&model, "Bob");
    let block = format!(
        "kit Bob (co-signer):\n  ms1 plates: seed C, seed F\n    set id {}\n",
        model.record().set
    );
    let noted = with_notes(bare.clone(), &block);
    let here = "This kit holds SEED F and SEED C. Whoever finds it whole finds both.";
    let keep = "Keep seed plates F and C in different places, so that nobody who finds one finds them all.";
    let first = "The following notes describe the original backups. The table above lists the seed plates for this kit.";
    assert_eq!(
        model.people()[bob].role,
        refugium_view::kits::record::Role::CoSigner
    );
    for (records, has_notes) in [(&bare, false), (&noted, true)] {
        let html = page(records, &model, "Bob", 331_300).html;
        assert!(html.contains(&format!("</table>\n<p>{here}</p>\n<figure")));
        if !has_notes {
            assert!(!html.contains(keep));
            assert!(!html.contains(first));
        } else {
            assert_eq!(html.matches(keep).count(), 1);
            assert!(html.contains(&format!(
                "</figure>\n<p>{first}</p>\n<p>{keep}</p>\n<p>These notes are from the program mr."
            )));
            assert!(html.contains(&format!("<pre>{block}</pre>")));
        }
    }
    do_move(
        &mut model,
        Move::Brought {
            person: bob,
            seat: 2,
        },
    );
    let html = page(&noted, &model, "Bob", 331_300).html;
    assert!(!html.contains("This kit holds SEED"));
    assert!(html.contains(keep));
}
