//! rw-kits-over-partial-alone and M1 of review-rw-title-over-1222: a path past `mr`'s cap with no
//! k-of form (28 keys in five groups, one of each). The cards are minted here with the linked
//! codec from public test seeds (one per letter, signet); nothing is stored.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}
use bitcoin::bip32::{ChildNumber, DerivationPath, Xpriv, Xpub};
use mr_codec::api::{self, CreateRequest, Network, ScriptedIo};
use refugium_node::node::Tip;
use refugium_view::kits::page::{Press, kit_of, page_of};
use refugium_view::kits::{KitsModel, NodeView};
use refugium_view::saveload::format::Record;
use support::kits::*;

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

/// The output of `mr create` of `template`; `letters` gives each seat's seed, `roles` the people.
fn create(template: String, letters: Vec<char>, roles: &[&str]) -> String {
    let secp = bitcoin::secp256k1::Secp256k1::new();
    let mut req = CreateRequest::default();
    req.template = Some(template);
    req.keys.keys = letters
        .iter()
        .enumerate()
        .map(|(j, l)| {
            let seed = [u8::try_from(*l).unwrap(); 32];
            let m = Xpriv::new_master(bitcoin::Network::Signet, &seed).unwrap();
            let child = |n: u32| ChildNumber::from_hardened_idx(n).unwrap();
            let j32 = u32::try_from(j).unwrap();
            let path = DerivationPath::from(vec![child(270_028), child(1), child(j32)]);
            let x = Xpub::from_priv(&secp, &m.derive_priv(&secp, &path).unwrap());
            format!("@{j}=[{}/270028'/1'/{j}']{x}", m.fingerprint(&secp))
        })
        .collect();
    req.preset = Some("none".into());
    req.height = Some(331_300);
    req.time = Some(1_797_805_524);
    req.accept_deadline = true;
    req.no_other_cards_on_these_paths = true;
    req.same_seed = true;
    req.seat_map = Some(
        letters
            .iter()
            .map(char::to_string)
            .collect::<Vec<_>>()
            .join(","),
    );
    req.role = roles.iter().map(|r| (*r).to_owned()).collect();
    let mut io = ScriptedIo::new("");
    let o = api::create(req, Network::Signet, &mut io);
    let out = o.stdout();
    let err = o.stderr().as_str().to_owned();
    assert!(o.result.is_ok(), "{err}");
    out
}

/// The records of that output: card, digest, plates, check numbers, notes.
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
    let plates =
        mr_codec::api::record_plates(card.clone(), keys, Network::Signet).expect("plates");
    let mut v = vec![
        record(CARD_TEXT, card.join("\n")),
        record(CARD_DIGEST, digest),
    ];
    v.extend(plates.into_iter().map(|p| record(PLATE, p)));
    v.extend(checks.into_iter().map(|c| record(SEAT_CHECK, c)));
    v.push(record(KIT_NOTES, output));
    v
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
