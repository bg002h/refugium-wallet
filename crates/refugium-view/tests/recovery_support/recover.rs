//! Private Core regtest for the actual holder coalitions and both output branches.
use crate::regtest_support::Regtest;
use crate::{gui, holders};
use bitcoin::bip32::{DerivationPath, Fingerprint, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;
use serde_json::{Value, json};
use std::path::PathBuf;

fn rpc(r: &Regtest, args: &[&str]) -> Value {
    serde_json::from_str(&r.cli(args)).unwrap()
}

fn key(parent: Xpriv, path: &str) -> Xpriv {
    parent
        .derive_priv(&Secp256k1::new(), &path.parse::<DerivationPath>().unwrap())
        .unwrap()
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
    assert_eq!(result.as_array().unwrap().len(), descs.len());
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

fn psbt(r: &Regtest, watch: &str, coin: &Coin, sequence: u32, outputs: &Value) -> String {
    let input = json!([{"txid":coin.txid,"vout":coin.vout,"sequence":sequence}]);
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

struct Coin {
    txid: String,
    vout: u64,
    sats: u64,
}

fn confirmed(r: &Regtest, w: &str, txid: &str, address: &str, sats: u64) -> Coin {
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
    Coin {
        txid: txid.to_owned(),
        vout: matches[0]["vout"].as_u64().unwrap(),
        sats,
    }
}

struct Actors {
    wallets: [String; 3],
    // Bit sets of distinct signing seats controlled by Alice, Bob, and Carol.
    seats: [u8; 3],
}

impl Actors {
    fn new(r: &Regtest, ds: &[String], h: &holders::Holders) -> Self {
        let mut alice = vec![(0, h.alice_b)];
        let mut seats = [0b001, 0b010, 0b100];
        if let Some(d) = h.alice_d {
            alice.push((2, d));
            seats[0] |= 0b100;
        }
        Self {
            wallets: [
                signer(r, ds, "alice", &alice),
                signer(r, ds, "bob", &[(1, h.bob_c)]),
                signer(r, ds, "carol", &[(2, h.carol_d)]),
            ],
            seats,
        }
    }

    fn count_seats(&self, mask: usize) -> u32 {
        self.seats
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .fold(0u8, |union, (_, seats)| union | seats)
            .count_ones()
    }
}

fn confirmations(r: &Regtest, coin: &Coin) -> u64 {
    rpc(r, &["gettxout", &coin.txid, &coin.vout.to_string()])["confirmations"]
        .as_u64()
        .unwrap()
}

/// Return the selected mature spend after verifying every coalition. Each call starts at
/// this outpoint's own confirmation height H; change has a new relative-lock clock.
fn exercise_policy(
    r: &Regtest,
    watch: &str,
    coin: &Coin,
    payee: &str,
    actors: &Actors,
    selected: usize,
) -> String {
    assert_eq!(confirmations(r, coin), 1);
    let amount = bitcoin::Amount::from_sat(coin.sats.checked_sub(1000).unwrap())
        .to_string_in(bitcoin::Denomination::Bitcoin);
    let outputs = json!([{(payee):amount}]);
    let immediate = psbt(r, watch, coin, 0xffff_fffd, &outputs);
    let five = psbt(r, watch, coin, 5, &outputs);
    let six = psbt(r, watch, coin, 6, &outputs);
    r.mine(4);
    assert_eq!(confirmations(r, coin), 5);
    let mut mature = Vec::new();
    for mask in 0..8 {
        let seats = actors.count_seats(mask);
        // Sequence five is already transaction-final for candidate H+5. Only the
        // script can still exclude a two-seat spender on this probe.
        for (psbt, name) in [(&immediate, "any-time"), (&five, "age five")] {
            let tx = signed(r, psbt, &actors.wallets, mask);
            assert_eq!(
                tx.is_some(),
                seats == 3,
                "{name}: holder mask {mask:03b}, {seats} seats"
            );
            if let Some(hex) = tx {
                assert_eq!(verdict(r, &hex)["allowed"], true, "{name}: {mask:03b}");
            }
        }
        let tx = signed(r, &six, &actors.wallets, mask);
        assert_eq!(
            tx.is_some(),
            seats >= 2,
            "age six: holder mask {mask:03b}, {seats} seats"
        );
        if let Some(hex) = tx {
            assert_eq!(
                verdict(r, &hex)["reject-reason"],
                "non-BIP68-final",
                "premature H+6 spend, {mask:03b}"
            );
            mature.push((mask, hex));
        }
    }
    r.mine(1);
    assert_eq!(confirmations(r, coin), 6);
    for (mask, hex) in &mature {
        assert_eq!(
            verdict(r, hex)["allowed"],
            true,
            "first eligible block, holder mask {mask:03b}"
        );
    }
    mature
        .into_iter()
        .find(|(mask, _)| *mask == selected)
        .unwrap()
        .1
}

pub(super) fn run(rooted: bool) {
    let layout = if rooted { "root" } else { "independent" };
    let dir = PathBuf::from(std::env::var_os("RW_DRILL_DIR").unwrap()).join(layout);
    let issued: Value =
        serde_json::from_slice(&std::fs::read(dir.join("issued.json")).unwrap()).unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let r = Regtest::start_using(|| tempfile::tempdir_in(scratch.path()).unwrap().keep())
        .expect("Bitcoin Core required");
    assert_eq!(rpc(&r, &["getblockchaininfo"])["chain"], "regtest");
    assert_eq!(rpc(&r, &["getnetworkinfo"])["networkactive"], false);
    r.cli(&["createwallet", "funder"]);
    let funder = "-rpcwallet=funder";
    let payee = r.cli(&[funder, "getnewaddress"]);
    r.cli(&["generatetoaddress", "101", &payee]);
    let receive = issued[0][0].as_str().unwrap();
    let funding = r.cli(&[funder, "sendtoaddress", receive, "0.001"]);
    r.mine(1);

    let h = holders::load(&dir, rooted);
    assert_eq!(h.alice_d.is_some(), rooted);
    let payment = gui::restore_and_pay(&r, &dir, h.alice_b, &h.alice_b_words, &issued, &payee);
    let ds = &payment.descriptors;
    assert_eq!(ds.len(), 2);
    for (d, receipt) in ds.iter().zip(issued.as_array().unwrap()) {
        assert_eq!(rpc(&r, &["deriveaddresses", d, "[0,1]"]), *receipt);
    }
    let watch = &payment.watch;
    let original = confirmed(&r, watch, &funding, receive, 100000);
    let actors = Actors::new(&r, ds, &h);
    let decoded = rpc(&r, &["decodepsbt", &payment.psbt]);
    let inputs = decoded["tx"]["vin"].as_array().unwrap();
    assert_eq!(inputs.len(), 1);
    assert_eq!(inputs[0]["txid"], original.txid);
    assert_eq!(inputs[0]["vout"], original.vout);
    assert_eq!(decoded["tx"]["vout"].as_array().unwrap().len(), 2);
    assert_eq!(Some(payment.change_address.as_str()), issued[1][0].as_str());
    exercise_policy(&r, watch, &original, &payee, &actors, 0b110);
    let gui_tx =
        signed(&r, &payment.psbt, &actors.wallets, 0b111).expect("sign the reviewed GUI PSBT");
    let spent = r.cli(&["sendrawtransaction", &gui_tx]);
    r.mine(1);
    confirmed(&r, funder, &spent, &payee, 40000);
    let change = confirmed(
        &r,
        watch,
        &spent,
        &payment.change_address,
        payment.change_sats,
    );
    let who = if rooted { 0b001 } else { 0b110 };
    let spend_change = exercise_policy(&r, watch, &change, &payee, &actors, who);
    let txid = r.cli(&["sendrawtransaction", &spend_change]);
    r.mine(1);
    confirmed(&r, funder, &txid, &payee, change.sats - 1000);
}
