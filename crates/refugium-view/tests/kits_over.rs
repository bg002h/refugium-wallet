//! rw-kits-over-partial-alone and M1 of review-rw-title-over-1222: a path past `mr`'s cap with no
//! k-of form (28 keys in five groups, one of each). The cards are minted here with the linked
//! codec from public test seeds (one per letter, signet); nothing is stored.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
    pub mod mint;
}
use refugium_node::node::Tip;
use refugium_view::kits::page::{Press, kit_of, page_of};
use refugium_view::kits::{KitsModel, NodeView};
use refugium_view::saveload::format::Record;
use support::kits::*;
use support::mint::*;

/// The template of 28 keys: thresh 5 of one key of each of five groups.
fn open_path() -> String {
    let sizes = [4usize, 3, 7, 7, 7];
    let mut next = 0;
    let parts: Vec<String> = sizes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let k: Vec<String> = (next..next + n).map(|k| format!("@{k}")).collect();
            next += n;
            format!("{}multi(1,{})", if i == 0 { "" } else { "a:" }, k.join(","))
        })
        .collect();
    format!("thresh(5,{})", parts.join(","))
}

/// Seats `0..28` of Ann (letter O) where `ann` says so, else Bob (letter F).
fn letters(ann: impl Fn(u8) -> bool) -> Vec<char> {
    (0..28).map(|j| if ann(j) { 'O' } else { 'F' }).collect()
}

const ANN: &str = "ann=creator:O";
const BOB: &str = "bob=cosigner:F";

/// The cover of `name`'s page, one line per paragraph.
fn cover(records: &[Record], name: &str) -> String {
    let model: KitsModel = model_of(records);
    let i = model.person(name).expect("the person");
    let kit = kit_of(records, &model, i).expect("a kit");
    let node = NodeView {
        state: "Synced".to_owned(),
        tip: Some(Tip {
            blocks: 331_300,
            mediantime: 1_797_805_524,
        }),
        coins: None,
    };
    let press = Press {
        node: &node,
        address: None,
        release: false,
    };
    let page = page_of(records, &model, i, &kit, &press, &|s| {
        Some(format!("<svg data-q=\"{}\"></svg>", s.len()))
    })
    .unwrap_or_else(|e| panic!("{name}: {e:?}"));
    page.cover.join("\n")
}

fn on_codec_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

fn wsh_open() -> String {
    format!("wsh({})", open_path())
}

#[test]
fn kits_over_one_key_of_each_group() {
    on_codec_stack(|| {
        let ann = |j: u8| [0, 4, 7, 14, 21].contains(&j);
        let records = minted(&create(wsh_open(), letters(ann), &[ANN, BOB]));
        let text = cover(&records, "ann");
        assert!(!text.contains("You cannot spend alone."), "{text}");
        assert!(!text.contains("enough of"), "{text}");
        assert!(text.contains("Spend from 28 keys alone"), "{text}");
    });
}

#[test]
fn kits_over_holds_every_seat() {
    on_codec_stack(|| {
        // Two seeds, both Ann's: one seed in all 28 seats takes `create` two minutes.
        let records = minted(&create(
            wsh_open(),
            letters(|j| j < 14),
            &["ann=creator:O,F"],
        ));
        let text = cover(&records, "ann");
        assert!(!text.contains("You cannot spend alone."), "{text}");
        assert!(!text.contains("enough of"), "{text}");
        assert!(text.contains("Spend from 28 keys alone"), "{text}");
    });
}

#[test]
fn kits_over_two_groups_short() {
    on_codec_stack(|| {
        // Seats 0 to 13 are Ann's: the first three groups, none of the last two.
        let records = minted(&create(wsh_open(), letters(|j| j < 14), &[ANN, BOB]));
        let text = cover(&records, "ann");
        assert!(text.contains("together with enough of bob"), "{text}");
        assert!(text.contains("You cannot spend alone."), "{text}");
    });
}

#[test]
fn kits_over_still_use() {
    on_codec_stack(|| {
        // The heir has seat @28 alone, after a wait; Ann's five keys open the other path.
        let template = format!("wsh(or_d({},and_v(v:pk(@28),older(4320))))", open_path());
        let ann = |j: u8| [0, 4, 7, 14, 21].contains(&j);
        let mut seats = letters(ann);
        seats.push('H');
        let records = minted(&create(template, seats, &[ANN, BOB, "hal=heir:H"]));
        let text = cover(&records, "hal");
        // Without Hal's seat and Ann's, Bob's 23 keys still open the first path.
        assert!(text.contains("bob can still use"), "{text}");
    });
}

/// The box's own seeds are asked too: Ann's and Bob's plates open the path, Cara's card is there
/// without her seed.
#[test]
fn kits_over_box_asks_what_it_holds() {
    use refugium_view::kits::cover::InBox;
    on_codec_stack(|| {
        let mut seats = letters(|j| j < 14);
        seats[27] = 'C';
        let records = minted(&create(wsh_open(), seats, &[ANN, BOB, "cara=cosigner:C"]));
        let model = model_of(&records);
        let answers = model
            .people()
            .iter()
            .flat_map(|p| p.seeds.iter().map(move |s| (s.seat(), p.name == "cara")))
            .map(|(seat, cara)| {
                let no = InBox::No { card: true };
                (seat, if cara { no } else { InBox::Own })
            })
            .collect();
        let node = NodeView {
            state: "Synced".to_owned(),
            tip: Some(Tip {
                blocks: 331_300,
                mediantime: 1_797_805_524,
            }),
            coins: None,
        };
        let page = refugium_view::kits::page::box_page(&records, &model, &answers, &node)
            .expect("the box's page");
        let text = page.cover.join("\n");
        assert!(text.contains("Spend from 28 keys alone"), "{text}");
        assert!(!text.contains("enough of"), "{text}");
    });
}

/// With no epoch taking deposits any more and a setup that is not watched, the page has the
/// policy of every epoch of the card: a coin can be in any of them.
#[test]
fn kits_page_every_epoch_past_the_last() {
    on_codec_stack(|| {
        let records = minted(&create(
            "wsh(or_d(pk(@0),or_i(and_v(v:pk(@1),older(4320)),and_v(v:pk(@2),after(1830000000)))))"
                .to_owned(),
            vec!['O', 'H', 'G'],
            &["ann=creator:O", "hal=heir:H", "gus=heir:G"],
        ));
        let model = model_of(&records);
        let i = model.person("hal").expect("hal");
        let kit = kit_of(&records, &model, i).expect("a kit");
        let node = NodeView {
            state: "Synced".to_owned(),
            tip: Some(Tip {
                blocks: 900_000,
                mediantime: 2_140_000_000,
            }),
            coins: None,
        };
        let press = Press {
            node: &node,
            address: None,
            release: false,
        };
        let page = page_of(&records, &model, i, &kit, &press, &|_| {
            Some("<svg></svg>".to_owned())
        })
        .unwrap_or_else(|e| panic!("{e:?}"));
        for e in 0..=10 {
            let head = format!("money of epoch {e} (");
            assert!(page.html.contains(&head), "no policy of epoch {e}");
        }
    });
}

/// A minor of chain b PR1, not about the cap: it is here for `create`, since only a card whose
/// notes hold `kit mk1 plate` recipes reads keys from the notes.
#[test]
fn kits_reads_the_digest_as_restore_does() {
    on_codec_stack(|| {
        let ann = |j: u8| [0, 4, 7, 14, 21].contains(&j);
        let mut records = minted(&create(wsh_open(), letters(ann), &[ANN, BOB]));
        records.retain(|r| r.kind != PLATE);
        let keys = |records: &[Record]| {
            let model = model_of(records);
            let i = model.person("ann").expect("ann");
            kit_of(records, &model, i).expect("a kit").keys.len()
        };
        let plain = keys(&records);
        assert!(plain > 0, "the notes give no key");
        // A digest typed in groups of four is the digest.
        for r in records.iter_mut().filter(|r| r.kind == CARD_DIGEST) {
            let text = String::from_utf8(r.data.clone()).unwrap();
            let grouped: Vec<&str> = (0..4).map(|k| &text[k * 4..k * 4 + 4]).collect();
            r.data = grouped.join(" ").into_bytes();
        }
        assert_eq!(keys(&records), plain);
    });
}

/// Past the cap the counted seats are asked too: Bob's lost kit leaves Ann's lines spending all.
#[test]
fn kits_over_danger_counts_both() {
    on_codec_stack(|| {
        let records = minted(&create(wsh_open(), letters(|j| j < 14), &[ANN, BOB]));
        let model = model_of(&records);
        let mut stored = model.record().clone();
        for p in &mut stored.people {
            p.gone = Some(refugium_view::kits::record::Gone {
                day: "2026-12-21".to_owned(),
                how: refugium_view::kits::record::GoneHow::Lost,
            });
        }
        let mut records = records;
        records.push(record(KITS, stored.to_bytes()));
        let model = model_of(&records);
        let ann = model.person("ann").expect("ann");
        let node = NodeView::default();
        let lines = refugium_view::kits::gone::danger_lines(&records, &model, ann, &node, None)
            .expect("the card is read")
            .join("\n");
        assert!(lines.contains("It can spend everything in"), "{lines}");
    });
}
