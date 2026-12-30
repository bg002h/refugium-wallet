//! Stored signet wallets of 1 to 5 seats, of public test keys, whose key plates are some in the
//! short and some in the long form, the parent fingerprint on a plate as derived, zero or
//! another. Each address in `fixtures/plate_forms/cases.txt` is the one `mr address`
//! (mr-codec c61d0085) and `md address` (md-codec 41dee2dc) gave for that card and those plates.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod tie_support;
mod watch_support;

use bitcoin::bip32::Xpub;
use bitcoin::secp256k1::Secp256k1;
use miniscript::{Descriptor, DescriptorPublicKey};
use mr_codec::api::{ExportRequest, Io, Network, Outcome, Report, VerifyRequest, WatchDescriptor};
use refugium_view::restore::{RealApi, RestoreApi};
use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::Mutex;
use tie_support::{key, stack};
use watch_support::{check_at, connected, model};

/// The real calls, the export kept as the page was given it.
#[derive(Default)]
struct Rec(Mutex<Vec<WatchDescriptor>>);

impl RestoreApi for Rec {
    fn verify(&self, req: VerifyRequest, network: Network, io: &mut dyn Io) -> Outcome<()> {
        RealApi.verify(req, network, io)
    }
    fn export(
        &self,
        req: ExportRequest,
        network: Network,
        io: &mut dyn Io,
    ) -> Outcome<Vec<WatchDescriptor>> {
        let o = RealApi.export(req, network, io);
        if let Ok((_, d)) = &o.result {
            d.clone_into(&mut self.0.lock().unwrap());
        }
        o
    }
}

#[derive(Default)]
struct Case {
    name: String,
    card: Vec<String>,
    plates: Vec<String>,
    /// (epoch, slot, change, index) to the address.
    addresses: BTreeMap<(String, String, bool, u32), String>,
}

fn cases() -> Vec<Case> {
    let mut all: Vec<Case> = Vec::new();
    for line in include_str!("fixtures/plate_forms/cases.txt").lines() {
        let (word, rest) = line.split_once(' ').unwrap();
        if word == "case" {
            all.push(Case {
                name: rest.to_owned(),
                ..Case::default()
            });
            continue;
        }
        let case = all.last_mut().unwrap();
        match word {
            "card" => case.card.push(rest.to_owned()),
            "plate" => case.plates.push(rest.to_owned()),
            "address" => {
                let w: Vec<&str> = rest.split(' ').collect();
                let at = (
                    w[0].to_owned(),
                    w[1].to_owned(),
                    w[2] == "1",
                    w[3].parse().unwrap(),
                );
                assert!(case.addresses.insert(at, w[4].to_owned()).is_none());
            }
            other => panic!("{other}"),
        }
    }
    all
}

/// Restore's step 5 on these: whether it offers the watch, and the export it holds.
fn restored(card: &[String], plates: &[String]) -> (bool, Vec<WatchDescriptor>) {
    let (mut node, sc) = connected();
    let plates: Vec<&str> = plates.iter().map(String::as_str).collect();
    let mut m = model(&card.join("\n"), &plates, &[]);
    let rec = Rec::default();
    stack(|| check_at(&mut m, &mut node, &sc, &rec, 324_700));
    let watch = m.watch_gate(&node).enabled;
    let export = rec.0.lock().unwrap().clone();
    (watch, export)
}

fn mk1(plate: &str) -> mk_codec::KeyCard {
    let strings: Vec<&str> = plate.split_once('=').unwrap().1.split(' ').collect();
    mk_codec::decode(&strings).unwrap()
}

#[test]
fn stored_wallets_restore_from_short_and_long_plates_to_the_stored_addresses() {
    let cases = cases();
    let (mut short, mut long) = (0, 0);
    for case in &cases {
        let name = &case.name;
        for p in &case.plates {
            if mk1(p).short_path {
                short += 1;
            } else {
                long += 1;
            }
        }
        let (watch, export) = restored(&case.card, &case.plates);
        assert!(watch, "{name}");
        let mut member = None;
        let mut got = BTreeMap::new();
        for d in export.iter().filter(|d| !d.discovery) {
            // A receive descriptor's label, `member (e, s): …`, names its change one too.
            if !d.label.is_empty() {
                let inner = d.label.split_once("member (").unwrap().1;
                let (e, s) = inner.split_once(')').unwrap().0.split_once(", ").unwrap();
                member = Some((e.to_owned(), s.to_owned()));
            }
            let (e, s) = member.clone().unwrap();
            let parsed = Descriptor::<DescriptorPublicKey>::from_str(&d.descriptor).unwrap();
            for (at, _) in case
                .addresses
                .iter()
                .filter(|(at, _)| at.0 == e && at.1 == s && at.2 == d.change)
            {
                let address = parsed
                    .at_derivation_index(at.3)
                    .unwrap()
                    .address(bitcoin::Network::Signet)
                    .unwrap();
                got.insert(at.clone(), address.to_string());
            }
        }
        assert_eq!(got, case.addresses, "{name}");
    }
    assert_eq!(cases.len(), 12);
    assert!(short > 0 && long > 0, "{short} {long}");
}

#[test]
fn a_key_that_differs_from_the_cards_in_one_part_does_not_restore() {
    let secp = Secp256k1::new();
    for (i, case) in cases().iter().enumerate() {
        let seat = case.plates.len() - 1;
        let held = mk1(&case.plates[seat]);
        let other = key(
            2_000_000 + u32::try_from(i).unwrap(),
            u8::try_from(seat).unwrap(),
        )
        .xpub;
        let near = [
            Xpub {
                public_key: other.public_key,
                ..held.xpub
            },
            Xpub {
                chain_code: other.chain_code,
                ..held.xpub
            },
            Xpub {
                public_key: held.xpub.public_key.negate(&secp),
                ..held.xpub
            },
        ];
        for wrong in near {
            let mut card = held.clone();
            card.xpub = wrong;
            let mut plates = case.plates.clone();
            let at = plates[seat].split_once('=').unwrap().0.to_owned();
            plates[seat] = format!("{at}={}", mk_codec::encode(&card).unwrap().join(" "));
            let (watch, _) = restored(&case.card, &plates);
            assert!(!watch, "{} seat {seat}: {wrong}", case.name);
        }
    }
}
