//! The recovery process only receives the files in the handoff. The funder keeps
//! its own address receipt. All private keys here are published practice data.
use crate::regtest_support::{Regtest, Session, first_session_of};
use bitcoin::bip32::{DerivationPath, Fingerprint, Xpriv, Xpub};
use bitcoin::hashes::{Hash, HashEngine, hmac, sha512};
use bitcoin::secp256k1::Secp256k1;
use mr_codec::seeds::{Seed, SeedLanguage};
use refugium_view::restore::{RestoreModel, Step5State};
use serde_json::{Value, json};
use std::path::PathBuf;

fn rpc(r: &Regtest, args: &[&str]) -> Value {
    serde_json::from_str(&r.cli(args)).unwrap()
}

fn master(entropy: &[u8]) -> Xpriv {
    let s = Seed::from_entropy(SeedLanguage::English, entropy, "").unwrap();
    Xpriv::new_master(bitcoin::NetworkKind::Test, &s.seed_bytes()[..]).unwrap()
}

fn plate(v: &Value) -> Xpriv {
    master(&mr_codec::root::words_entropy(v.as_str().unwrap()).unwrap())
}

fn key(parent: Xpriv, path: &str) -> Xpriv {
    parent
        .derive_priv(&Secp256k1::new(), &path.parse::<DerivationPath>().unwrap())
        .unwrap()
}

// Independent implementation of the documented test-chain root window and BIP85.
fn child_entropy(parent: Xpriv, words: u32, index: u32) -> Vec<u8> {
    let child = key(parent, &format!("m/83696968'/39'/0'/{words}'/{index}'"));
    let mut h = hmac::HmacEngine::<sha512::Hash>::new(b"bip-entropy-from-k");
    h.input(&child.private_key.secret_bytes());
    hmac::Hmac::<sha512::Hash>::from_engine(h).to_byte_array()[..(words * 4 / 3) as usize].to_vec()
}

fn grown(root: Xpriv, letter: u8) -> Xpriv {
    let start = 270_028 + 4096;
    let entropy = (start..start + 4096)
        .map(|i| child_entropy(root, 24, i))
        .find(|e| e[0] >> 4 == letter)
        .expect("letter in test-chain window");
    master(&entropy)
}

fn phone(v: &Value, parent: Xpriv) {
    assert_eq!(v["parent"], "B");
    let words = v["words"].as_u64().unwrap().try_into().unwrap();
    let index = v["index"].as_u64().unwrap().try_into().unwrap();
    let regrown = master(&child_entropy(parent, words, index));
    let direct = plate(&v["plate"]);
    let secp = Secp256k1::new();
    assert!(
        direct == regrown,
        "phone seed from its plate differs from the parent-derived seed"
    );
    let keys: Vec<_> = [86, 84, 49, 44]
        .iter()
        .map(|purpose| {
            let xpub = Xpub::from_priv(&secp, &key(direct, &format!("m/{purpose}'/1'/0'")));
            format!("[{}/{purpose}h/1h/0h]{xpub}", direct.fingerprint(&secp))
        })
        .collect();
    assert_eq!(
        json!(keys),
        v["keys"],
        "phone account keys from the actual hand-back"
    );
}

fn signer(r: &Regtest, descs: &[String], name: &str, seats: &[(usize, Xpriv)]) -> String {
    r.cli(&["createwallet", name, "false", "true", "", "false", "true"]);
    let wallet = format!("-rpcwallet={name}");
    let mut imports = Vec::new();
    for desc in descs {
        let mut text = desc.split('#').next().unwrap().to_owned();
        for &(seat, master) in seats {
            let mut k = key(master, &format!("m/270028'/1'/{seat}'"));
            // The card reconstructs the extended key with an empty parent fingerprint.
            k.parent_fingerprint = Fingerprint::default();
            let public = Xpub::from_priv(&Secp256k1::new(), &k).to_string();
            assert!(
                text.contains(&public),
                "holder {name} did not recover seat {seat}"
            );
            text = text.replace(&public, &k.to_string());
        }
        let info = rpc(r, &["getdescriptorinfo", &text]);
        imports.push(json!({"desc":format!("{text}#{}",info["checksum"].as_str().unwrap()),"timestamp":0,"range":[0,1]}));
    }
    let result = rpc(
        r,
        &[&wallet, "importdescriptors", &json!(imports).to_string()],
    );
    assert!(
        result
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["success"] == true),
        "{name}: {result}"
    );
    wallet
}

fn psbt(r: &Regtest, watch: &str, coin: &Value, sequence: u32, outputs: &Value) -> String {
    let input = json!([{"txid":coin["txid"],"vout":coin["vout"],"sequence":sequence}]);
    let raw = r.cli(&["createpsbt", &input.to_string(), &outputs.to_string()]);
    rpc(r, &[watch, "walletprocesspsbt", &raw, "false"])["psbt"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn signed(r: &Regtest, base: &str, wallets: &[String], mask: usize) -> Option<String> {
    let mut p = base.to_owned();
    for (i, w) in wallets.iter().enumerate() {
        if mask & (1 << i) != 0 {
            p = rpc(
                r,
                &[
                    w,
                    "walletprocesspsbt",
                    &p,
                    "true",
                    "DEFAULT",
                    "true",
                    "false",
                ],
            )["psbt"]
                .as_str()
                .unwrap()
                .to_owned();
        }
    }
    let final_tx = rpc(r, &["finalizepsbt", &p]);
    assert_eq!(final_tx["complete"], final_tx["hex"].is_string());
    final_tx["hex"].as_str().map(str::to_owned)
}

fn verdict(r: &Regtest, hex: &str) -> Value {
    rpc(r, &["testmempoolaccept", &json!([hex]).to_string()])[0].clone()
}

fn coin(r: &Regtest, w: &str, txid: &str, address: &str, sats: u64) -> Value {
    let list = rpc(r, &[w, "listunspent", "1"]);
    let matches: Vec<_> = list
        .as_array()
        .unwrap()
        .iter()
        .filter(|u| u["txid"] == txid && u["address"] == address)
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "expected confirmed wallet output at {address}"
    );
    let value: bitcoin::Amount = bitcoin::Amount::from_str_in(
        &matches[0]["amount"].to_string(),
        bitcoin::Denomination::Bitcoin,
    )
    .unwrap();
    assert_eq!(value.to_sat(), sats);
    matches[0].clone()
}

pub(super) fn run(rooted: bool) {
    let layout = if rooted { "root" } else { "independent" };
    let dir = PathBuf::from(std::env::var_os("RW_DRILL_DIR").unwrap()).join(layout);
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
    let json_file = |name: &str| serde_json::from_str::<Value>(&read(name)).unwrap();
    let r = Regtest::start_using(|| tempfile::tempdir_in(&dir).unwrap().keep())
        .expect("Bitcoin Core required");
    assert_eq!(rpc(&r, &["getblockchaininfo"])["chain"], "regtest");
    assert_eq!(rpc(&r, &["getnetworkinfo"])["networkactive"], false);
    let issued = json_file("issued.json");
    r.cli(&["createwallet", "funder"]);
    let payee = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
    r.cli(&["generatetoaddress", "101", &payee]);
    let receive = issued[0][0].as_str().unwrap();
    let funding = r.cli(&["-rpcwallet=funder", "sendtoaddress", receive, "0.001"]);
    r.mine(1);

    let plates = json_file("plates.json");
    let (b, d) = if rooted {
        assert_eq!(plates.as_object().unwrap().len(), 2);
        let root = plate(&plates["root"]);
        (grown(root, 1), grown(root, 3))
    } else {
        (plate(&plates["B"]), plate(&plates["D"]))
    };
    let c = plate(&plates["C"]);
    phone(&json_file("phone.json"), b);
    let mut s = Session::with_model(&r, RestoreModel::new());
    s.m.scan_public_records(&s.node, &read("creator-kit.txt"))
        .unwrap();
    // Creator kit supplies the other seats. Re-derive the creator's own public record.
    let secp = Secp256k1::new();
    let xpub = Xpub::from_priv(&secp, &key(b, "m/270028'/1'/0'"));
    let line = mr_codec::seatkey::line_text(
        0,
        "letter B",
        "m/270028'/1'/0'",
        &xpub,
        Some(b.fingerprint(&secp)),
    );
    s.m.scan_public_records(&s.node, &line).unwrap();
    let s = first_session_of(s, Step5State::NotEveryTied);
    let kept = s.m.kept(&s.node).unwrap();
    let watch = format!("-rpcwallet={}", kept.wallet);
    let ds: Vec<_> = kept
        .descriptors
        .iter()
        .filter(|d| !d.discovery)
        .map(|d| d.descriptor.clone())
        .collect();
    assert_eq!(ds.len(), 2);
    let mut addresses = Vec::new();
    for (idx, d) in ds.iter().enumerate() {
        let branch = rpc(&r, &["deriveaddresses", d, "[0,1]"]);
        assert_eq!(
            branch, issued[idx],
            "Core and issuer disagree on branch {idx}"
        );
        addresses.push(branch);
    }
    let funding_coin = coin(&r, &watch, &funding, receive, 100000);
    let wallets = if rooted {
        vec![
            signer(&r, &ds, "root", &[(0, b), (2, d)]),
            signer(&r, &ds, "bob", &[(1, c)]),
        ]
    } else {
        vec![
            signer(&r, &ds, "alice", &[(0, b)]),
            signer(&r, &ds, "bob", &[(1, c)]),
            signer(&r, &ds, "carol", &[(2, d)]),
        ]
    };
    let change = addresses[1][0].as_str().unwrap();
    let outputs = json!([{(payee.clone()):0.0004},{(change):0.00059}]);
    let now = psbt(&r, &watch, &funding_coin, 0xfffffffd, &outputs);
    let delayed = psbt(&r, &watch, &funding_coin, 6, &outputs);
    r.mine(4); // Funding height H. The next block would be H+5.
    let mut ready = Vec::new();
    for mask in 0..1usize << wallets.len() {
        let seats = if rooted {
            2 * (mask & 1) + ((mask >> 1) & 1)
        } else {
            mask.count_ones() as usize
        };
        let fast = signed(&r, &now, &wallets, mask);
        assert_eq!(
            fast.is_some(),
            seats == 3,
            "{layout} immediate holder mask {mask}"
        );
        if let Some(hex) = fast {
            assert_eq!(verdict(&r, &hex)["allowed"], true);
        }
        let tx = signed(&r, &delayed, &wallets, mask);
        assert_eq!(
            tx.is_some(),
            seats >= 2,
            "{layout} delayed holder mask {mask}"
        );
        if let Some(hex) = tx {
            assert_eq!(
                verdict(&r, &hex)["reject-reason"],
                "non-BIP68-final",
                "early mask {mask}"
            );
            ready.push((mask, hex));
        }
    }
    r.mine(1); // The very same transactions now target H+6.
    for (mask, hex) in &ready {
        assert_eq!(
            verdict(&r, hex)["allowed"],
            true,
            "{layout} mature holder mask {mask}"
        );
    }
    let broadcast = if rooted { 1 } else { 3 };
    let hex = &ready.iter().find(|(mask, _)| *mask == broadcast).unwrap().1;
    let spent = r.cli(&["sendrawtransaction", hex]);
    r.mine(1);
    coin(&r, "-rpcwallet=funder", &spent, &payee, 40000);
    let change_coin = coin(&r, &watch, &spent, change, 59000);
    let next = psbt(
        &r,
        &watch,
        &change_coin,
        0xfffffffd,
        &json!([{(payee.clone()):0.00058}]),
    );
    let hex = signed(&r, &next, &wallets, (1 << wallets.len()) - 1).unwrap();
    let next_id = r.cli(&["sendrawtransaction", &hex]);
    r.mine(1);
    coin(&r, "-rpcwallet=funder", &next_id, &payee, 58000);
}
