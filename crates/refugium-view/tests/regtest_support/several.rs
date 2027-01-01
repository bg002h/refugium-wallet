//! The picker, the actual mint, both public chains and a spend on a private regtest.
//! Use SKP_CASE=N (zero based) to reproduce one wallet, SKP_SPENDS=500 for the long run.
//! Only cards::seed's public test vectors ever sign here.
use super::{Regtest, Rng, Tip, cards, core_address, script};
use bitcoin::{
    Amount, OutPoint, PublicKey, Sequence, Transaction, TxIn, TxOut, absolute,
    secp256k1::{Message, Secp256k1},
    sighash::{EcdsaSighashType, SighashCache},
    transaction,
};
use miniscript::{Descriptor, DescriptorPublicKey};
use mr_codec::api::{self, CreateRequest, ExportRequest, KeyRequest, Network, ScriptedIo};
use refugium_view::create::{
    CreateModel, Level, Role,
    menu::{
        Band,
        path::{Field, NbMode, PathKind, Unit, date_text},
    },
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, str::FromStr};

#[derive(Debug)]
struct Case {
    seats: usize,
    threshold: usize,
    sequence: u32,
    lock: u32,
    template: String,
    desc: [String; 2],
}

fn cases(n: usize, mut run: impl FnMut(usize)) {
    let only = std::env::var("SKP_CASE")
        .ok()
        .map(|s| s.parse::<usize>().unwrap());
    let range = if let Some(i) = only { i..i + 1 } else { 0..n };
    for i in range {
        eprintln!("SKP_CASE={i}");
        run(i);
    }
}

// The first six forms all have a quorum we can exercise in a few blocks.
// Single-key paths appear alongside a multiple-key path in the address row.
fn case(i: usize, height: u32, now: u32, extra: bool) -> Case {
    let mut rng = Rng(0x53a20270101u64.wrapping_add(i as u64 * 0x9e3779b9));
    let mut m = CreateModel::new();
    m.set_level(Level::Advanced);
    m.set_now(u64::from(now));
    let brian = m.people()[0];
    m.set_person_name(brian, "Brian");
    let r = m.add_refuge(Band::Vault).unwrap();
    m.set_refuge_name(r, "Savings");
    let other = if extra { (i / 6) % 4 } else { 0 };
    let mut people = vec![(brian, rng.pick(2, if other == 3 { 3 } else { 4 }) as u32)];
    let n = rng.pick(1, if other == 1 || other == 2 { 4 } else { 5 });
    for j in 1..n {
        let a = m.add_person();
        m.set_person_name(a, &format!("Co-signer {j}"));
        m.tick_role(a, Role::Cosigner, true);
        people.push((a, rng.pick(1, 4) as u32));
    }
    let mut seats = people.iter().map(|(_, k)| *k as usize).sum::<usize>();
    let form = i % 6;
    let decay = form == 3;
    let kind = if decay {
        PathKind::Decaying
    } else {
        PathKind::Multisig
    };
    m.open_picker(r);
    for &(id, k) in &people {
        m.picker_tick(id, true);
        m.picker_set_keys(id, k);
    }
    m.picker_choose(kind);
    let p = m.picker_add().unwrap();
    let k = rng.pick(2, seats as u64 + 1) as u32;
    m.set_path_keys(p, k);
    assert_eq!(m.path_keys(p), k);
    let mut threshold = k;
    let mut sequence = 0xffff_fffd;
    let mut lock = 0;
    let delay = rng.pick(3, 9) as u32;
    match form {
        0 => {}
        1 | 2 => {
            m.set_wait_on(p, true);
            if form == 1 {
                m.set_field(p, Field::Wait, &delay.to_string());
                sequence = delay;
            } else {
                let days = rng.pick(1, 4) as u32;
                m.set_path_unit(p, Unit::Days);
                m.set_field(p, Field::Wait, &days.to_string());
                sequence = (1 << 22) | (days * 86_400).div_ceil(512);
            }
        }
        3 => {
            threshold = k - 1;
            m.set_path_keys_after(p, threshold);
            m.set_field(p, Field::DecayWait, &delay.to_string());
            sequence = delay;
        }
        4 | 5 => {
            m.set_nb_on(p, true);
            if form == 4 {
                m.set_nb_mode(p, NbMode::Blocks);
                m.set_field(p, Field::NotBefore, &delay.to_string());
                lock = height + delay;
            } else {
                let day = now / 86_400 + 2;
                m.set_nb_mode(p, NbMode::Date);
                m.set_field(p, Field::NotBefore, &date_text(i64::from(day)));
                lock = day * 86_400;
            }
        }
        _ => unreachable!(),
    }
    if other != 0 {
        let (id, kind) = if other == 3 {
            (brian, PathKind::Emergency)
        } else {
            let heir = m.add_person();
            m.set_person_name(heir, "Carl");
            m.tick_role(heir, Role::Heir, true);
            (
                heir,
                if other == 1 {
                    PathKind::PrimaryHeir
                } else {
                    PathKind::SecondaryHeir
                },
            )
        };
        m.open_picker(r);
        m.picker_tick(id, true);
        m.picker_choose(kind);
        m.picker_add().unwrap();
        seats += 1;
    }
    let ids = m.seat_seeds();
    assert_eq!(ids.len(), seats);
    assert_eq!(
        ids.iter()
            .copied()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        seats
    );
    let tip = Tip {
        blocks: height.into(),
        mediantime: now.into(),
    };
    let template = m.template_text(r, tip);
    let keys = KeyRequest {
        keys: (0..seats).map(cards::record).collect(),
        ..Default::default()
    };
    let req = m.mint_request(tip);
    let mut create = CreateRequest::default();
    create.template = Some(template.clone());
    create.preset = Some("none".into());
    create.height = Some(height);
    create.time = Some(now);
    create.keys = keys.clone();
    create.role = req.role.clone();
    create.seat_map = req.seat_map.clone();
    create.accept_deadline = true;
    create.accept_tip = true;
    create.accept_set_end = true;
    // A short 2-to-1 decay in this test intentionally gives each test device an early solo path.
    create.hot_cold_seed = decay && threshold == 1;
    create.no_other_cards_on_these_paths = true;
    for field in template.split("after(").skip(1) {
        let value = field.split(')').next().unwrap().parse::<u32>().unwrap();
        if value < 500_000_000 {
            create.delta_blocks = Some(52_560);
        } else {
            create.delta_seconds = Some(31_536_000);
        }
    }
    let mut io = ScriptedIo::new("");
    let result = api::create(create, Network::Signet, &mut io);
    let Ok((0, Some(card))) = result.result else {
        panic!("mint {template}: {}", result.stderr().as_str())
    };
    let plates = api::record_plates(
        card.strings.clone(),
        keys.keys,
        Network::Signet,
        api::PlateUse::Cut,
    )
    .unwrap();
    let keys = KeyRequest {
        keys: plates,
        ..Default::default()
    };
    let out = api::export(
        ExportRequest {
            card: card.strings,
            keys,
            height: Some(height),
            time: Some(now),
            ..Default::default()
        },
        Network::Signet,
        &mut io,
    );
    let Ok((0, descs)) = out.result else {
        panic!("export {template}: {}", out.stderr().as_str())
    };
    let desc = std::array::from_fn(|j| {
        assert_eq!(descs[j].change, j == 1);
        assert!(descs[j].descriptor.contains(&format!("/{j}/*")));
        descs[j].descriptor.clone()
    });
    Case {
        seats,
        threshold: threshold as usize,
        sequence,
        lock,
        template,
        desc,
    }
}

#[test]
#[ignore = "needs Bitcoin Core"]
fn skp_random_first_address() {
    let Some(r) = Regtest::start("several-first") else {
        return;
    };
    cases(500, |i| {
        let c = case(i, 330_000, 1_794_157_060, true);
        for (j, d) in c.desc.iter().enumerate() {
            let actual = mr_codec::export::addresses(d, [0, 0], Network::Signet).unwrap();
            // Independently expand the picker's seats and index, not mr's descriptor.
            let mut expected = c.template.clone();
            for seat in (0..c.seats).rev() {
                let key = cards::record(seat);
                expected = expected.replace(
                    &format!("@{seat}"),
                    &format!("{}/{j}/*", key.split_once('=').unwrap().1),
                );
            }
            assert_eq!(
                script(&actual[0]),
                core_address(&r, &expected, 0),
                "case {i} chain {j}"
            );
        }
    });
}

/// Spend output zero of the receive chain using only the chosen test seats.
/// Miniscript constructs the witness. Bitcoin Core independently judges it.
fn signed(c: &Case, prev: OutPoint, recipient: &bitcoin::Script, count: usize) -> Option<String> {
    let secp = Secp256k1::new();
    let desc = Descriptor::<DescriptorPublicKey>::from_str(&c.desc[0])
        .unwrap()
        .derive_at_index(0)
        .unwrap()
        .derived_descriptor(&secp);
    let sequence = Sequence(c.sequence);
    let lock_time = absolute::LockTime::from_consensus(c.lock);
    let mut tx = Transaction {
        version: transaction::Version::TWO,
        lock_time,
        input: vec![TxIn {
            previous_output: prev,
            sequence,
            ..Default::default()
        }],
        output: vec![TxOut {
            value: Amount::from_sat(998_000),
            script_pubkey: recipient.to_owned(),
        }],
    };
    let digest = SighashCache::new(&tx)
        .p2wsh_signature_hash(
            0,
            &desc.explicit_script().unwrap(),
            Amount::from_sat(1_000_000),
            EcdsaSighashType::All,
        )
        .unwrap();
    let msg = Message::from(digest);
    let mut sigs = BTreeMap::new();
    for seat in 0..count {
        let (_, secret) = cards::descriptor_key(seat);
        let child = bitcoin::bip32::Xpriv::from_str(&secret)
            .unwrap()
            .derive_priv(
                &secp,
                &bitcoin::bip32::DerivationPath::from_str("m/0/0").unwrap(),
            )
            .unwrap();
        let pk = PublicKey::new(child.private_key.public_key(&secp));
        sigs.insert(
            pk,
            bitcoin::ecdsa::Signature::sighash_all(secp.sign_ecdsa(&msg, &child.private_key)),
        );
    }
    desc.satisfy(&mut tx.input[0], (sigs, sequence, lock_time))
        .ok()?;
    Some(bitcoin::consensus::encode::serialize_hex(&tx))
}

fn verdict(r: &Regtest, raw: &str) -> Value {
    let results: Value =
        serde_json::from_str(&r.cli(&["testmempoolaccept", &json!([raw]).to_string()])).unwrap();
    assert!(results[0]["allowed"].is_boolean(), "{results}");
    results[0].clone()
}

fn spend(r: &Regtest, i: usize, recipient: &bitcoin::Script) {
    let chain: Value = serde_json::from_str(&r.cli(&["getblockchaininfo"])).unwrap();
    let height = u32::try_from(chain["blocks"].as_u64().unwrap()).unwrap();
    let time = u32::try_from(chain["mediantime"].as_u64().unwrap()).unwrap();
    let c = case(i, height, time, false);
    let to = mr_codec::export::addresses(&c.desc[0], [0, 0], Network::Regtest)
        .unwrap()
        .remove(0);
    let txid = r.cli(&["-rpcwallet=funder", "sendtoaddress", &to, "0.01000000"]);
    let funding: Value =
        serde_json::from_str(&r.cli(&["getrawtransaction", &txid, "true"])).unwrap();
    let coin = funding["vout"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["scriptPubKey"]["address"] == to)
        .unwrap();
    let prev = OutPoint::new(
        txid.parse().unwrap(),
        u32::try_from(coin["n"].as_u64().unwrap()).unwrap(),
    );
    r.mine(1);
    let full = signed(&c, prev, recipient, c.threshold).expect("the selected seats can sign");
    if !i.is_multiple_of(6) {
        let early = verdict(r, &full);
        assert_eq!(early["allowed"], false, "case {i}, early");
        assert!(
            matches!(
                early["reject-reason"].as_str(),
                Some("non-final" | "non-BIP68-final")
            ),
            "{early}"
        );
        match i % 6 {
            1 | 3 => r.mine(c.sequence - 1),
            2 | 5 => {
                let until = if c.lock == 0 {
                    time + (c.sequence & 0xffff) * 512
                } else {
                    c.lock + 1
                };
                r.cli(&["setmocktime", &until.to_string()]);
                r.mine(11);
            }
            4 => r.mine(c.lock - height - 1),
            _ => unreachable!(),
        }
    }
    let accepted = verdict(r, &full);
    assert_eq!(accepted["allowed"], true, "case {i}, open: {accepted}");
    if let Some(short) = signed(&c, prev, recipient, c.threshold - 1) {
        assert_eq!(verdict(r, &short)["allowed"], false, "case {i}, short");
    }
}

#[test]
#[ignore = "needs Bitcoin Core"]
fn skp_random_spends() {
    let Some(r) = Regtest::start("several-spend") else {
        return;
    };
    r.cli(&["createwallet", "funder"]);
    let funder = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
    let recipient = bitcoin::Address::from_str(&funder)
        .unwrap()
        .require_network(bitcoin::Network::Regtest)
        .unwrap()
        .script_pubkey();
    r.cli(&["generatetoaddress", "101", &funder]);
    let n = std::env::var("SKP_SPENDS").map_or(60, |v| v.parse::<usize>().unwrap());
    assert!(n >= 60);
    cases(n, |i| spend(&r, i, &recipient));
}
