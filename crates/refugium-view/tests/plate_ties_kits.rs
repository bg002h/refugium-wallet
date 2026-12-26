//! The kits of a Refugium hold one form of each key plate: each names the wallets that the keys
//! make, or none does (spec SPEC_mk1_optional_wallet_tie, sections 4.3 and 5.5).
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support {
    #[allow(dead_code)]
    pub mod family;
    #[allow(dead_code)]
    pub mod kits;
}
#[allow(dead_code)]
mod tie_support;

use refugium_view::kits::people::Names;
use refugium_view::kits::{KitsModel, OpenKits};
use support::kits::*;
use tie_support::{Made, key, make, stack, ties_on};

fn refugium(who: u32) -> Made {
    let keys = (0..3).map(|i| key(who + u32::from(i), i)).collect();
    stack(|| make(Ok("wsh(sortedmulti(2,@0,@1,@2))"), keys, false).unwrap())
}

/// The Kits page on `m`'s card with these key entries.
fn open(m: &Made, keys: &[String]) -> Result<KitsModel, OpenKits> {
    let mut r = vec![
        record(CARD_TEXT, m.card.join("\n")),
        record(CARD_DIGEST, m.digest.clone()),
    ];
    r.extend(keys.iter().map(|k| record(PLATE, k.clone())));
    r.extend(m.checks.iter().map(|c| record(SEAT_CHECK, c.clone())));
    let names = Names {
        by_seat: [(0, "ann"), (1, "ben"), (2, "cara")]
            .map(|(s, n)| (s, n.to_owned()))
            .into(),
        owner: 0,
        one_person: Default::default(),
    };
    KitsModel::open(&r, seams(), Some(&names), false)
}

/// Every key plate of every kit: its seat and its strings.
fn plates(k: &KitsModel) -> Vec<(u8, String)> {
    (0..k.people().len())
        .flat_map(|i| k.cards(i))
        .filter_map(|c| Some((c.seat?, c.strings.join(" "))))
        .collect()
}

#[test]
fn kits_plates_have_one_form() {
    let m = refugium(0);
    let untied: Vec<String> = m.keys.iter().map(|k| k.plate(&[], false)).collect();
    let typed = |i: usize| format!("@{i}={}", untied[i]);
    let tied = |i: usize| m.plates[i].clone();
    let record = |i: usize| m.keys[i].record();
    let name = ties_on(&m.plates[0]);
    assert_eq!(name.len(), 1);
    // One plate that names the wallet, or key records alone: every plate names it.
    for keys in [
        [tied(0), tied(1), tied(2)],
        [tied(0), typed(1), typed(2)],
        [typed(0), record(1), tied(2)],
        [record(0), record(1), record(2)],
    ] {
        let k = open(&m, &keys).unwrap_or_else(|e| panic!("{e:?}: {keys:?}"));
        let got = plates(&k);
        assert_eq!(got.len(), 6, "two in each of three kits");
        for (seat, p) in got {
            assert_eq!(ties_on(&p), name, "seat @{seat} of {keys:?}");
        }
    }
    // Plates, and none names a wallet: no kit says more than they did.
    for keys in [
        [typed(0), typed(1), typed(2)],
        [record(0), record(1), typed(2)],
    ] {
        let k = open(&m, &keys).unwrap_or_else(|e| panic!("{e:?}: {keys:?}"));
        let got = plates(&k);
        assert_eq!(got.len(), 6);
        for (seat, p) in got {
            assert_eq!(p, untied[usize::from(seat)], "{keys:?}");
        }
    }
}

/// No kit is made of plates that are not of one Refugium: a plate made again would name a wallet
/// that nobody has.
#[test]
fn kits_none_of_two_refugiums() {
    let (m, other) = (refugium(0), refugium(10));
    let mut bare = m.clone();
    bare.checks.clear();
    for m in [&m, &bare] {
        let keys = [
            m.plates[0].clone(),
            m.plates[1].clone(),
            other.plates[2].clone(),
        ];
        match open(m, &keys) {
            Err(OpenKits::Missing(list)) => {
                assert!(list.iter().any(|x| x.seat == 2 && x.key), "{list:?}");
            }
            Err(e) => panic!("{e:?}"),
            Ok(k) => panic!("kits of two Refugiums: {:?}", plates(&k)),
        }
    }
}
