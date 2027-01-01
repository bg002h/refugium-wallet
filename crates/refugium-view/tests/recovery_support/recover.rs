//! Private Core regtest for the actual holder coalitions and both output branches.
use crate::regtest_support::Regtest;
use crate::{gui, holders};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;
use refugium_node::core::{Core, Method};
use refugium_view::send::{amount_string, fee_string};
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
            let k = key(master, &format!("m/270028'/1'/{seat}'"));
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

/// The same one-output payment for each sequence. Ask the recovered local builder for
/// a sweep at 1 sat/vB to measure its size, then choose the rate that leaves exactly
/// the drill's original 1,000 sat fee. Do not edit the PSBT the builder returns.
fn psbt(gui: &gui::GuiPayment, coin: &Coin, sequence: u32, payee: &str) -> String {
    let mut core = gui.core();
    let mut sweep = |rate| {
        let params = json!({
            "inputs": [{"txid":coin.txid, "vout":coin.vout, "sequence":sequence}],
            "outputs": [{(payee):amount_string(coin.sats)}],
            "options": {"fee_rate":fee_string(rate), "subtractFeeFromOutputs":[0]},
        });
        let raw = core
            .call_named(
                Some(&gui.watch),
                Method::WalletCreateFundedPsbt,
                params.as_object().unwrap().clone(),
            )
            .unwrap();
        let result: Value = serde_json::from_str(raw.get()).unwrap();
        let encoded = result["psbt"].as_str().unwrap();
        let p = bitcoin::Psbt::deserialize(&STANDARD.decode(encoded).unwrap()).unwrap();
        let tx = &p.unsigned_tx;
        assert_eq!(tx.input.len(), 1);
        assert_eq!(tx.input[0].previous_output.txid.to_string(), coin.txid);
        assert_eq!(u64::from(tx.input[0].previous_output.vout), coin.vout);
        assert_eq!(tx.input[0].sequence.0, sequence);
        assert_eq!(tx.output.len(), 1);
        assert_eq!(tx.output[0].script_pubkey, regtest_script(payee));
        let fee = p.fee().unwrap().to_sat();
        assert_eq!(tx.output[0].value.to_sat() + fee, coin.sats);
        (encoded.to_owned(), fee)
    };
    let (_, vbytes) = sweep(1_000);
    // The builder rounds the fee up, so truncating the rate loses less than one sat.
    assert!((1..1_000).contains(&vbytes));
    let (psbt, fee) = sweep(1_000_000 / vbytes);
    assert_eq!(fee, 1_000);
    psbt
}

fn regtest_script(address: &str) -> bitcoin::ScriptBuf {
    address
        .parse::<bitcoin::Address<_>>()
        .unwrap()
        .require_network(bitcoin::Network::Regtest)
        .unwrap()
        .script_pubkey()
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

/// Bitcoin Core knows the funder's own outputs. The recovered wallet instead reports
/// its confirmed unspent scripts through the same LocalCore used by Balance.
fn recovered(gui: &gui::GuiPayment, txid: &str, address: &str, sats: u64) -> Coin {
    let raw = gui
        .core()
        .call(Some(&gui.watch), Method::ListUnspent, vec![json!(1)])
        .unwrap();
    let list: Value = serde_json::from_str(raw.get()).unwrap();
    let script = regtest_script(address).to_hex_string();
    confirmed(&list, txid, "scriptPubKey", &script, sats)
}

fn paid_to_funder(r: &Regtest, w: &str, txid: &str, address: &str, sats: u64) {
    let list = rpc(r, &[w, "listunspent", "1"]);
    confirmed(&list, txid, "address", address, sats);
}

fn confirmed(list: &Value, txid: &str, field: &str, wanted: &str, sats: u64) -> Coin {
    let matches: Vec<_> = list
        .as_array()
        .unwrap()
        .iter()
        .filter(|u| u["txid"] == txid && u[field] == wanted)
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "expected confirmed wallet output with {field} {wanted}"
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
    gui: &gui::GuiPayment,
    coin: &Coin,
    payee: &str,
    actors: &Actors,
    selected: usize,
) -> String {
    assert_eq!(confirmations(r, coin), 1);
    let immediate = psbt(gui, coin, 0xffff_fffd, payee);
    let five = psbt(gui, coin, 5, payee);
    let six = psbt(gui, coin, 6, payee);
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
    assert_eq!(rpc(&r, &["listwallets"]), json!(["funder"]));
    let original = recovered(&payment, &funding, receive, 100000);
    let actors = Actors::new(&r, ds, &h);
    let decoded = rpc(&r, &["decodepsbt", &payment.psbt]);
    let inputs = decoded["tx"]["vin"].as_array().unwrap();
    assert_eq!(inputs.len(), 1);
    assert_eq!(inputs[0]["txid"], original.txid);
    assert_eq!(inputs[0]["vout"], original.vout);
    assert_eq!(decoded["tx"]["vout"].as_array().unwrap().len(), 2);
    assert_eq!(Some(payment.change_address.as_str()), issued[1][0].as_str());
    exercise_policy(&r, &payment, &original, &payee, &actors, 0b110);
    let gui_tx =
        signed(&r, &payment.psbt, &actors.wallets, 0b111).expect("sign the reviewed GUI PSBT");
    let spent = r.cli(&["sendrawtransaction", &gui_tx]);
    r.mine(1);
    paid_to_funder(&r, funder, &spent, &payee, 40000);
    let change = recovered(
        &payment,
        &spent,
        &payment.change_address,
        payment.change_sats,
    );
    let who = if rooted { 0b001 } else { 0b110 };
    let spend_change = exercise_policy(&r, &payment, &change, &payee, &actors, who);
    let txid = r.cli(&["sendrawtransaction", &spend_change]);
    r.mine(1);
    paid_to_funder(&r, funder, &txid, &payee, change.sats - 1000);
}
