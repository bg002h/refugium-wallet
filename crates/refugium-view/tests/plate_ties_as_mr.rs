//! Each kind of plate set through mr's own `verify` and through Restore: where mr refuses, Restore
//! stops; where mr says that the plates name no wallet, or that one names only another wallet,
//! Restore warns.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod tie_support;
mod watch_support;

use mr_codec::api::{self, KeyRequest, Network, ScriptedIo, VerifyRequest};
use refugium_view::create::RailStatus;
use refugium_view::restore::{RealApi, Step5State};
use refugium_words::restore::{KEY_PLATES_NAME_NO_WALLET, key_plate_of_another_wallet};
use tie_support::{key, make, stack, ties_on};
use watch_support::{check_at, connected, model};

/// What one side says of a set.
#[derive(Debug, PartialEq, Eq)]
enum Word {
    Refused,
    NoWallet,
    /// A plate names this wallet, and these name only others.
    Stray(Vec<usize>),
    Nothing,
}

/// mr's word, from the text of its `verify`.
fn of_mr(card: &[String], keys: &[String], checks: &[String]) -> (Word, String) {
    let mut r = VerifyRequest::default();
    r.card = card.to_vec();
    r.keys = KeyRequest {
        keys: keys.to_vec(),
        ..Default::default()
    };
    r.seat_checks.seat_check = checks
        .iter()
        .map(|c| mr_codec::seatcheck::parse(c).unwrap())
        .collect();
    let mut io = ScriptedIo::new("");
    let o = stack(|| api::verify(r, Network::Signet, &mut io));
    let all = format!("code {}\n{}\n{}", o.code(), o.stdout(), o.stderr().as_str());
    let word = if o.code() != 0 {
        Word::Refused
    } else if all.contains(" name no wallet: ") {
        Word::NoWallet
    } else if all.contains(" names another wallet (") {
        // Its warning on each such plate, by the plate's number.
        let named = |l: &str| {
            let (k, _) = l
                .split_once("key plate ")?
                .1
                .split_once(" names another wallet (")?;
            Some(k.parse().unwrap())
        };
        Word::Stray(o.stderr().as_str().lines().filter_map(named).collect())
    } else {
        Word::Nothing
    };
    (word, all)
}

/// Restore's word on the same set: step 5, and whether it can be watched.
fn of_restore(card: &[String], keys: &[String], checks: &[String]) -> (Word, String) {
    let (mut node, sc) = connected();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let checks: Vec<&str> = checks.iter().map(String::as_str).collect();
    let mut m = model(&card.join("\n"), &keys, &checks);
    stack(|| check_at(&mut m, &mut node, &sc, &RealApi, 324_700));
    let s = m.step5(&node);
    let watch = m.watch_gate(&node).enabled;
    let all = format!(
        "{:?} watch {watch}\n{:?}\n{:?}\n{:?}",
        s.state, s.text, s.lead, s.strays
    );
    let strays: Vec<usize> = (1..=keys.len())
        .filter(|k| {
            let line = key_plate_of_another_wallet(*k);
            let n = s.strays.iter().filter(|l| **l == line).count();
            assert!(n < 2, "once per plate: {all}");
            n == 1
        })
        .collect();
    assert_eq!(strays.len(), s.strays.len(), "{all}");
    let word = if matches!(s.state, Step5State::VerifyRefused(_)) {
        assert!(!watch && strays.is_empty(), "{all}");
        Word::Refused
    } else {
        assert!(watch, "{all}");
        if s.text
            .is_some_and(|t| t.starts_with(KEY_PLATES_NAME_NO_WALLET))
        {
            assert!(s.state.amber(), "{all}");
            Word::NoWallet
        } else if !strays.is_empty() {
            // Nothing says that all is checked, and no step of the key plates has a mark.
            assert!(s.state.amber(), "{all}");
            let text = s.text.unwrap();
            assert!(text.contains("not every key plate"), "{all}");
            for step in [3, 5] {
                assert_eq!(m.rail_status(&node, step), RailStatus::None, "{all}");
            }
            Word::Stray(strays)
        } else {
            Word::Nothing
        }
    };
    (word, all)
}

#[test]
fn short_path_plates_restore_as_the_long_ones() {
    let a = stack(|| {
        let keys = (0u8..3).map(|i| key(u32::from(i), i)).collect();
        make(Ok("wsh(sortedmulti(2,@0,@1,@2))"), keys, false).unwrap()
    });
    let short = |plate: &str| {
        let strings = plate.split_once('=').map_or(plate, |(_, p)| p);
        let strings: Vec<&str> = strings.split_whitespace().collect();
        let mut card = mk_codec::decode(&strings).unwrap();
        card.short_path = true;
        let out = mk_codec::encode(&card).unwrap().join(" ");
        match plate.split_once('=') {
            Some((seat, _)) => format!("{seat}={out}"),
            None => out,
        }
    };
    let long = a.plates.clone();
    let cut: Vec<String> = long.iter().map(|p| short(p)).collect();
    for (l, s) in long.iter().zip(&cut) {
        assert!(s.len() < l.len(), "{s}");
    }
    let mixed = vec![long[0].clone(), cut[1].clone(), long[2].clone()];
    for checks in [&a.checks[..], &[]] {
        let (mr, mr_text) = of_mr(&a.card, &long, checks);
        let (rw, rw_text) = of_restore(&a.card, &long, checks);
        assert_eq!(mr, Word::Nothing, "{mr_text}");
        assert_eq!(rw, Word::Nothing, "{rw_text}");
        for keys in [&cut, &mixed] {
            let what = format!("{} seat checks: {keys:?}", checks.len());
            let (word, text) = of_mr(&a.card, keys, checks);
            assert_eq!((&word, &text), (&mr, &mr_text), "{what}");
            let (word, text) = of_restore(&a.card, keys, checks);
            assert_eq!((&word, &text), (&rw, &rw_text), "{what}");
        }
    }
}

/// An addendum (`mr verify` asks for its parent card) with its two keys' plates.
const ADDENDUM: &str =
    "mr1prft47vdtdk4rngupqsyggyqpqrrzft027ejqpqggqpsgvzzshsjxce4v2j50ksey54lqj70usz4jz";
const ADDENDUM_KEYS: [(u8, &str, &str, &str); 2] = [
    (
        0,
        "8d8cd58a",
        "m/270028'/1'/0'",
        "tpubDCSyV8fcd1oNEcJw79V5UU7W7FfDM23aWhfGsthryftxeZ2A8eqwpNAAzqSHhNr83JRh68uHnK9tDyz478dHvFyznU8LLcqV7DfAWZAVws1",
    ),
    (
        3,
        "2a3ed0c9",
        "m/270028'/1'/3'",
        "tpubDDph5qffE6cweGfhTzhVbQiUtvgniirkXjEQcF1Yb2iEGnxhR1k4tguXpDxJj5mcC6AUHco8C1G6TGZ99hHoUVvycDGpDG8QJ11Mp8Kgpwu",
    ),
];

#[test]
fn restore_says_of_the_plates_what_verify_says() {
    let (a, b, one) = stack(|| {
        let of = |who: [u32; 3]| {
            let keys = (0u8..3).zip(who).map(|(i, w)| key(w, i)).collect();
            make(Ok("wsh(sortedmulti(2,@0,@1,@2))"), keys, false).unwrap()
        };
        // The last is one person's: three keys of one seed.
        (of([0, 1, 2]), of([10, 11, 12]), of([20, 20, 20]))
    });
    let own = ties_on(&a.plates[0])[0];
    let other = ties_on(&b.plates[0])[0];
    let plate = |i: usize, ties: &[[u8; 4]]| format!("@{i}={}", a.keys[i].plate(ties, false));
    let right = |i: usize| a.plates[i].clone();
    let record = |i: usize| a.keys[i].record();
    let sets = [
        ("right", vec![right(0), right(1), right(2)], Word::Nothing),
        (
            "none names a wallet",
            (0..3).map(|i| plate(i, &[])).collect(),
            Word::NoWallet,
        ),
        (
            "one right, the others name none",
            vec![right(0), plate(1, &[]), plate(2, &[])],
            Word::Nothing,
        ),
        (
            "a key that its owner uses in two wallets, both on its plate",
            vec![right(0), right(1), plate(2, &[own, other])],
            Word::Nothing,
        ),
        (
            "two right, one names only another wallet",
            vec![right(0), right(1), plate(2, &[other])],
            Word::Stray(vec![3]),
        ),
        (
            "one right, one names only another wallet, one names none",
            vec![plate(0, &[other]), plate(1, &[]), right(2)],
            Word::Stray(vec![1]),
        ),
        (
            "one right, two name only other wallets",
            vec![
                plate(0, &[other]),
                right(1),
                plate(2, &[other, [1, 2, 3, 4]]),
            ],
            Word::Stray(vec![1, 3]),
        ),
        (
            "records",
            vec![record(0), record(1), record(2)],
            Word::Nothing,
        ),
        (
            "records and a plate that names none",
            vec![record(0), record(1), plate(2, &[])],
            Word::NoWallet,
        ),
        (
            "another key",
            vec![right(0), right(1), b.plates[2].clone()],
            Word::Refused,
        ),
        (
            "every plate names another wallet",
            (0..3).map(|i| plate(i, &[other])).collect(),
            Word::Refused,
        ),
        (
            "records and a plate of another wallet",
            vec![record(0), record(1), plate(2, &[other])],
            Word::Refused,
        ),
        (
            "two plates of one seat",
            vec![right(0), right(1), right(2), plate(2, &[])],
            Word::Refused,
        ),
    ];
    for (what, keys, want) in &sets {
        for checks in [&a.checks[..], &[]] {
            let what = format!("{what}, {} seat checks", checks.len());
            let (mr, mr_text) = of_mr(&a.card, keys, checks);
            let (rw, rw_text) = of_restore(&a.card, keys, checks);
            assert_eq!(&mr, want, "{what}: {mr_text}");
            assert_eq!(rw, mr, "{what}: {rw_text}\n{mr_text}");
        }
    }
    let (mr, text) = of_mr(&one.card, &one.plates, &one.checks);
    assert_eq!(mr, Word::Nothing, "{text}");
    let (rw, text) = of_restore(&one.card, &one.plates, &one.checks);
    assert_eq!(rw, Word::Nothing, "one person holds every key: {text}");

    // An addendum alone, with plates that were cut for its parent card.
    let card = [ADDENDUM.to_owned()];
    let keys: Vec<String> = ADDENDUM_KEYS
        .iter()
        .map(|(seat, fp, path, xpub)| {
            let k = mk_codec::KeyCard::new(
                vec![other],
                Some(fp.parse().unwrap()),
                path.parse().unwrap(),
                xpub.parse().unwrap(),
            );
            format!("@{seat}={}", mk_codec::encode(&k).unwrap().join(" "))
        })
        .collect();
    let (mr, text) = of_mr(&card, &keys, &[]);
    assert_eq!(mr, Word::Refused, "{text}");
    let (rw, text) = of_restore(&card, &keys, &[]);
    assert_eq!(rw, Word::Refused, "{text}");
}
