//! Restore the three practice holders from their own distributed copies.
use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::hashes::{Hash, HashEngine, hmac, sha512};
use bitcoin::secp256k1::Secp256k1;
use mk_codec::string_layer::{StringLayerHeader, decode_string};
use mr_codec::card::Card;
use mr_codec::seeds::{Seed, SeedLanguage};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use zeroize::Zeroizing;

pub(super) struct Holders {
    pub alice_b: Xpriv,
    pub alice_b_words: Zeroizing<String>,
    pub alice_d: Option<Xpriv>,
    pub bob_c: Xpriv,
    pub carol_d: Xpriv,
}

fn seed(entropy: &[u8]) -> Seed {
    Seed::from_entropy(SeedLanguage::English, entropy, "").unwrap()
}

fn master(seed: &Seed) -> Xpriv {
    Xpriv::new_master(bitcoin::NetworkKind::Test, seed.seed_bytes()).unwrap()
}

fn plate(file: &Path) -> Seed {
    let text = Zeroizing::new(std::fs::read_to_string(file).unwrap());
    let entropy = mr_codec::root::words_entropy(text.trim()).expect("valid practice plate");
    seed(&entropy)
}

fn key(parent: Xpriv, path: &str) -> Xpriv {
    parent
        .derive_priv(&Secp256k1::new(), &path.parse::<DerivationPath>().unwrap())
        .unwrap()
}

// Independent BIP85 and Refugium test-network window, using only the parent's plate.
fn child_entropy(parent: Xpriv, words: u32, index: u32) -> Vec<u8> {
    let child = key(parent, &format!("m/83696968'/39'/0'/{words}'/{index}'"));
    let mut h = hmac::HmacEngine::<sha512::Hash>::new(b"bip-entropy-from-k");
    h.input(&child.private_key.secret_bytes());
    hmac::Hmac::<sha512::Hash>::from_engine(h).to_byte_array()[..(words * 4 / 3) as usize].to_vec()
}

fn grown(root: Xpriv, letter: u8) -> Seed {
    let start = 270_028 + 4096;
    let entropy = (start..start + 4096)
        .map(|i| child_entropy(root, 24, i))
        .find(|e| e[0] >> 4 == letter)
        .expect("letter in test-network root window");
    seed(&entropy)
}

fn account_keys(seed: &Seed) -> Vec<String> {
    let k = master(seed);
    let secp = Secp256k1::new();
    [86, 84, 49, 44]
        .into_iter()
        .map(|purpose| {
            let account = Xpub::from_priv(&secp, &key(k, &format!("m/{purpose}'/1'/0'")));
            format!("[{}/{purpose}h/1h/0h]{account}", k.fingerprint(&secp))
        })
        .collect()
}

fn phone_from_parent(parent: &Seed, card: &Card) -> Vec<String> {
    let history = mr_codec::history::HistoryCard::from_card(card, &[]).unwrap();
    let recipe = history
        .child
        .expect("phone child recipe on the backed-up card");
    assert_eq!(parent.letter(), recipe.parent);
    let child = seed(&child_entropy(
        master(parent),
        recipe.child.length.words(),
        recipe.child.index.into(),
    ));
    assert_eq!(child.letter(), recipe.child.child_letter);
    account_keys(&child)
}

// Verify the versioned public export for each holder against keys recovered from
// the independently delivered plates. Preserve the product's optionality of a
// seat check in Restore; the *issuer* promised these exact checks in these kits.
fn public_kit(dir: &Path, owner: usize, masters: &[Xpriv; 3]) -> Card {
    let text = std::fs::read_to_string(dir.join("public-kit.txt")).unwrap();
    let roles = ["creator", "cosigner1", "heir1"];
    let mut lines = text.lines().filter(|l| !l.is_empty());
    assert_eq!(lines.next(), Some("# Refugium public kit v1"));
    assert_eq!(
        lines.next(),
        Some(format!("# {}'s kit", roles[owner]).as_str())
    );
    let mut records = BTreeMap::new();
    while let Some(header) = lines.next() {
        let label = header
            .strip_prefix("# ")
            .expect("label above public record");
        let record = lines.next().expect("public record under label");
        assert!(
            records.insert(label, record).is_none(),
            "duplicate label {label}"
        );
    }
    let mr1 = records.remove("Refugium card · part 1 of 1").unwrap();
    let card = mr_codec::chunked::decode_strings(&[mr1], mr_codec::api::Network::Regtest).unwrap();
    assert_eq!(
        records
            .remove("Refugium card digest")
            .expect("missing Refugium card digest in recipient public kit"),
        format!("card digest: {}", card.digest().to_hex())
    );
    let secp = Secp256k1::new();
    let keys: Vec<_> = masters
        .iter()
        .enumerate()
        .map(|(i, k)| {
            Some(Xpub::from_priv(
                &secp,
                &key(*k, &format!("m/270028'/1'/{i}'")),
            ))
        })
        .collect();
    let ties = mr_codec::ties::CardTies::of_card_with(&card, &|i| keys[usize::from(i)]).unwrap();
    let checks =
        mr_codec::render::seat_checks_used(card.set_id().as_bytes(), &keys, &BTreeSet::new())
            .unwrap();
    for (seat, check) in checks.iter().enumerate() {
        let path = format!("m/270028'/1'/{seat}'");
        if seat != owner {
            let prefix = format!("@{seat}=");
            let letter = ['B', 'C', 'D'][seat];
            let mut parts = Vec::new();
            for part in 1..=2 {
                let label = format!("Key {letter} · seat @{seat} · part {part} of 2");
                let line = records.remove(label.as_str()).expect("labelled key plate");
                let mk1 = line.strip_prefix(&prefix).expect("correct seat binding");
                let decoded = decode_string(mk1).unwrap();
                assert_eq!(decoded.corrections_applied, 0, "uncorrupted key plate");
                let (header, _) = StringLayerHeader::from_5bit_symbols(decoded.data()).unwrap();
                let StringLayerHeader::Chunked {
                    total_chunks,
                    chunk_index,
                    ..
                } = header
                else {
                    panic!("expected a chunked key plate");
                };
                assert_eq!((total_chunks, chunk_index + 1), (2, part));
                parts.push(mk1);
            }
            let kc = mk_codec::decode(&parts).expect("complete public key plate");
            let xpub = keys[seat].unwrap();
            assert_eq!(kc.origin_path, path.parse::<DerivationPath>().unwrap());
            assert_eq!(
                kc.origin_fingerprint,
                Some(masters[seat].fingerprint(&secp))
            );
            assert_eq!(kc.xpub, xpub, "full extended public key at seat {seat}");
            let mut named = ties.for_seat(seat as u8);
            named.sort_unstable();
            assert!(!named.is_empty(), "the card names its wallets");
            assert_eq!(kc.wallet_ties, named);
        } else if owner == 2 {
            let line = mr_codec::seatkey::line_text(
                2,
                "letter D",
                &path,
                &keys[seat].unwrap(),
                Some(masters[seat].fingerprint(&secp)),
            );
            assert_eq!(records.remove("Public seat key @2").unwrap(), line);
        }
        if owner == 2 || owner != seat {
            let label = format!("Mint-issued seat check @{seat}");
            assert_eq!(
                records.remove(label.as_str()).unwrap_or_else(|| panic!(
                    "missing mint-issued seat check @{seat} in {}'s public kit",
                    roles[owner]
                )),
                format!("--seat-check {}:@{seat}={check}", card.set_id())
            );
        }
    }
    assert!(
        records.is_empty(),
        "unexpected records in {}'s kit",
        roles[owner]
    );
    card
}

fn check_files(dir: &Path, names: &[&str]) {
    let actual: BTreeSet<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            assert!(
                entry.file_type().unwrap().is_file(),
                "expected a physical copy"
            );
            entry.file_name().into_string().unwrap()
        })
        .collect();
    let expected: BTreeSet<_> = names.iter().copied().collect();
    assert_eq!(
        actual.iter().map(String::as_str).collect::<BTreeSet<_>>(),
        expected,
        "exact physical inventory for {}",
        dir.display(),
    );
}

pub(super) fn load(dir: &Path, rooted: bool) -> Holders {
    let alice_dir = dir.join("alice");
    let alice_plate = if rooted { "root.txt" } else { "B.txt" };
    check_files(&alice_dir, &["public-kit.txt", alice_plate, "phone.txt"]);
    check_files(&dir.join("bob"), &["public-kit.txt", "C.txt"]);
    check_files(&dir.join("carol"), &["public-kit.txt", "D.txt"]);
    let (b, alice_d) = if rooted {
        let root = master(&plate(&alice_dir.join("root.txt")));
        (grown(root, 1), Some(master(&grown(root, 3))))
    } else {
        (plate(&alice_dir.join("B.txt")), None)
    };
    let c = plate(&dir.join("bob/C.txt"));
    let d = plate(&dir.join("carol/D.txt"));
    assert_eq!([b.letter(), c.letter(), d.letter()], [1, 2, 3]);
    let masters = [master(&b), master(&c), master(&d)];
    if let Some(k) = alice_d {
        assert!(
            k == masters[2],
            "Alice's derived D and Carol's issued D must control the same seat"
        );
    }
    let card = public_kit(&alice_dir, 0, &masters);
    for (i, name) in [(1, "bob"), (2, "carol")] {
        assert_eq!(
            public_kit(&dir.join(name), i, &masters).digest(),
            card.digest()
        );
    }

    // Neither recovery route receives the other's inputs or the issuer oracle.
    let child_accounts = account_keys(&plate(&alice_dir.join("phone.txt")));
    let parent_accounts = phone_from_parent(&b, &card);
    let issued: Vec<String> =
        serde_json::from_slice(&std::fs::read(dir.join("phone-accounts.json")).unwrap()).unwrap();
    assert_eq!(child_accounts, issued, "phone plate account identities");
    assert_eq!(
        parent_accounts, issued,
        "parent and paper card account identities"
    );
    Holders {
        alice_b: masters[0],
        alice_b_words: b.words_text(),
        alice_d,
        bob_c: masters[1],
        carol_d: masters[2],
    }
}
