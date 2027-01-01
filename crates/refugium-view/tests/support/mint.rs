//! Cards minted in a test with the linked codec, from public test seeds (one per letter, signet).
use bitcoin::bip32::{ChildNumber, DerivationPath, Xpriv, Xpub};
use mr_codec::api::{self, CreateRequest, Network, ScriptedIo};
use refugium_view::saveload::format::Record;

use super::kits::*;

/// The output of `mr create` of `template`; `letters` gives each seat's seed, `roles` the people.
pub fn create(template: String, letters: Vec<char>, roles: &[&str]) -> String {
    create_at(1_797_805_524, template, letters, roles)
}

/// [`create`] for a card made at `time`: its dates may lie behind the tests' clock.
pub fn create_at(time: u64, template: String, letters: Vec<char>, roles: &[&str]) -> String {
    let mut req = CreateRequest::default();
    req.template = Some(template);
    create_from(req, time, letters, roles)
}

/// [`create`] of a card with several wallets: `shapes` is a `--shapes` file.
#[allow(dead_code)]
pub fn create_shapes(shapes: &std::path::Path, letters: Vec<char>, roles: &[&str]) -> String {
    let mut req = CreateRequest::default();
    req.shapes = Some(shapes.to_owned());
    create_from(req, 1_797_805_524, letters, roles)
}

fn create_from(mut req: CreateRequest, time: u64, letters: Vec<char>, roles: &[&str]) -> String {
    let secp = bitcoin::secp256k1::Secp256k1::new();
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
    // Each kind of after() the template has needs its own delta.
    let locks: Vec<u64> = req
        .template
        .as_deref()
        .unwrap_or_default()
        .split("after(")
        .skip(1)
        .filter_map(|rest| rest.split(')').next()?.parse().ok())
        .collect();
    if locks.iter().any(|&l| l < 500_000_000) {
        req.delta_blocks = Some(52_560);
    }
    if locks.iter().any(|&l| l >= 500_000_000) {
        req.delta_seconds = Some(31_536_000);
    }
    req.height = Some(331_300);
    req.time = u32::try_from(time).ok();
    req.accept_deadline = true;
    req.accept_set_end = true;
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
pub fn minted(output: &str) -> Vec<Record> {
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
        Network::Signet,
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
    v.push(record(KIT_NOTES, output));
    v
}
