//! Shared fixtures of `send.rs` (plan lane D23, D23-7; UI spec §12.3): a
//! Balance read whose From members have confirmed outputs (one of member
//! (0, 0)'s on its change chain), a Build scripted on the `ScriptedCore`
//! (plan "Test seams"), with Core's amounts as JSON text, and a Build held
//! open on its own thread.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use std::sync::mpsc::Sender;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use base64::Engine;
use mr_codec::api::WatchDescriptor;
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::Node;
use refugium_view::balance::{AddressApi, BalanceModel};
use refugium_view::create::Gate;
use refugium_view::restore::{RestoreModel, Step6State};
use refugium_view::send::{self, BuildDone, SendModel, SendView};
use serde_json::{Value, json};

use crate::balance_support::*;
use crate::watch_support::*;

// ---- texts, verbatim from UI spec §12.3 ---------------------------------------------

pub const NO_FUNDS: &str = "No refuge has confirmed funds yet.";
pub const TAPROOT: &str = "This version cannot build a PSBT for a taproot refuge: Bitcoin Core \
would under-count its size and fee, and mr's library gives no input weight to correct it.";
pub const NO_ANYTIME: &str = "No spending path of these coins spends at any time; this version builds PSBTs for that path only.";
pub const PAY_TO_REFUSED: &str = "Bitcoin Core does not accept this as a signet address.";
pub const FEE_REFUSED: &str =
    "Fee rate: from 1 to 1000 sat/vB, digits with \".\" as the decimal point, at most 3 decimals.";
pub const ISMINE: &str = "This address belongs to this Refugium.";
pub const BUILD_LINE: &str = "Refugium Wallet is building the PSBT.";
pub const BUILDING: &str = "Building…";
pub const SAVE_LABEL: &str = "Save unsigned PSBT…";
pub const CHANGE_MARK: &str = "(Change, ";
pub const FEE_WARNING: &str = "The fee is more than a tenth of the amount.";
pub const SAME_COINS: &str = "A PSBT you build before this one confirms spends the same coins: only one of them can confirm.";
/// The coins-gone line (architect xr-send-stale-review-s1).
pub const COINS_GONE: &str = "Balance's latest read no longer shows every coin this PSBT spends as \
confirmed. If this PSBT was signed and sent, that payment spent them: do not build it again. Otherwise this PSBT, and any copy saved, is refused by Bitcoin Core; build a new one.";

pub fn amount_refused(sum: &str) -> String {
    format!(
        "Amount: digits with \".\" as the decimal point, more than 0, at most {sum} sBTC, with at \
         most 8 decimals."
    )
}

pub fn not_signed(parts: &str) -> String {
    format!(
        "Not signed. This PSBT can be signed only by a path that spends at any time: {parts}. \
         Refugium Wallet cannot sign or broadcast in this version."
    )
}

pub fn saved_to(path: &str) -> String {
    format!("Saved to {path}.")
}

pub fn not_built(message: &str) -> String {
    format!("Bitcoin Core refused: {message}")
}

// ---- the values a Build uses ---------------------------------------------------------

/// A signet (and testnet) address: BIP 173's testnet example.
pub const PAY: &str = "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx";
/// A mainnet address (BIP 173's example).
pub const MAINNET: &str = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";

/// Core's amount text (at most 8 decimals) in satoshis, exactly.
pub fn sats_of(text: &str) -> u64 {
    let (whole, frac) = text.split_once('.').unwrap_or((text, ""));
    assert!(frac.len() <= 8, "{text}");
    whole.parse::<u64>().unwrap() * 100_000_000 + format!("{frac:0<8}").parse::<u64>().unwrap()
}

/// The script of `address` (any network: only the script is compared).
pub fn script_of(address: &str) -> bitcoin::ScriptBuf {
    use std::str::FromStr;
    bitcoin::Address::from_str(address)
        .unwrap_or_else(|e| panic!("{address}: {e}"))
        .assume_checked()
        .script_pubkey()
}

/// The script every fixture coin is locked to (a P2WSH of nothing in particular).
pub fn coin_script() -> bitcoin::ScriptBuf {
    bitcoin::ScriptBuf::new_p2wsh(
        &<bitcoin::WScriptHash as bitcoin::hashes::Hash>::from_byte_array([7u8; 32]),
    )
}

/// A real BIP 174 PSBT (bug hunt fix review r3 F1: the wallet checks the bytes it keeps): its
/// unsigned transaction spends `vin` (txid, vout) and pays `outputs` (address, satoshis); input
/// i carries `witness_utxo` of `inputs[i]` satoshis at [`coin_script`] and, when given,
/// `non_witness_utxo` `prevs[i]`.
pub fn psbt_bytes(
    vin: &[(String, u32)],
    inputs: &[u64],
    outputs: &[(&str, u64)],
    prevs: &[Option<bitcoin::Transaction>],
) -> Vec<u8> {
    use bitcoin::{Amount, OutPoint, Sequence, Transaction, TxIn, TxOut, Txid, Witness};
    use std::str::FromStr;
    let tx = Transaction {
        version: bitcoin::transaction::Version::TWO,
        lock_time: bitcoin::absolute::LockTime::ZERO,
        input: vin
            .iter()
            .map(|(t, v)| TxIn {
                previous_output: OutPoint {
                    txid: Txid::from_str(t).unwrap(),
                    vout: *v,
                },
                script_sig: bitcoin::ScriptBuf::new(),
                sequence: Sequence(0xffff_fffd),
                witness: Witness::new(),
            })
            .collect(),
        output: outputs
            .iter()
            .map(|(a, v)| TxOut {
                value: Amount::from_sat(*v),
                script_pubkey: script_of(a),
            })
            .collect(),
    };
    let mut p = bitcoin::Psbt::from_unsigned_tx(tx).unwrap();
    for (i, input) in p.inputs.iter_mut().enumerate() {
        if let Some(v) = inputs.get(i) {
            input.witness_utxo = Some(TxOut {
                value: Amount::from_sat(*v),
                script_pubkey: coin_script(),
            });
        }
        if let Some(Some(prev)) = prevs.get(i) {
            input.non_witness_utxo = Some(prev.clone());
        }
    }
    p.serialize()
}

/// The fixtures' inputs: input i spends (txid(i + 1), vout i) (see [`script_decode_weight`]).
pub fn fixture_vin(n: usize) -> Vec<(String, u32)> {
    (0..n).map(|i| (txid(i as u64 + 1), i as u32)).collect()
}

/// [`psbt_bytes`] of a fixture Build: [`fixture_vin`], the inputs' and outputs' amounts as
/// Core's text.
pub fn fixture_psbt(outputs: &[(&str, &str)], inputs: &[&str]) -> Vec<u8> {
    let outs: Vec<(&str, u64)> = outputs.iter().map(|(a, v)| (*a, sats_of(v))).collect();
    let ins: Vec<u64> = inputs.iter().map(|v| sats_of(v)).collect();
    psbt_bytes(&fixture_vin(inputs.len()), &ins, &outs, &[])
}

/// The PSBT bytes of [`script_build`] (what [`built`] holds and saves).
pub fn built_psbt() -> Vec<u8> {
    fixture_psbt(
        &[(PAY, "0.00150000"), (&addr(1, 0), "0.00049859")],
        &["0.00150000", "0.00050000"],
    )
}

pub fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// A txid of the fixture's outputs.
pub fn txid(n: u64) -> String {
    format!("{n:064x}")
}

/// One `listunspent` entry with its own txid and vout.
pub fn out(n: u64, vout: u32, amount: &str, confirmations: u64, parents: &[&str]) -> String {
    out_desc(n, vout, amount, confirmations, parents, None)
}

/// [`out`] with the entry's own `desc` (Core's definite descriptor), when given.
pub fn out_desc(
    n: u64,
    vout: u32,
    amount: &str,
    confirmations: u64,
    parents: &[&str],
    desc: Option<&str>,
) -> String {
    let parents: Vec<String> = parents.iter().map(|p| json!(p).to_string()).collect();
    let desc = desc
        .map(|d| format!("\"desc\": {}, ", json!(d)))
        .unwrap_or_default();
    format!(
        "{{\"txid\": \"{}\", \"vout\": {vout}, \"address\": \"tb1qx\", \"amount\": {amount}, \
         \"confirmations\": {confirmations}, \"spendable\": false, \"solvable\": true, {desc}\
         \"scriptPubKey\": \"00200707070707070707070707070707070707070707070707070707070707070707\", \"parent_descs\": [{}], \"safe\": true}}",
        txid(n),
        parents.join(", ")
    )
}

/// The restore set's outputs: member (0, 0) holds 0.00150000 sBTC on its
/// receive chain (3 confirmations) and 0.00050000 sBTC on its change chain
/// (1 confirmation, `parent_descs` holding only the change descriptor),
/// and 0.00010000 unconfirmed; member (0, 1) holds 0.00300000.
pub fn outputs_all() -> Vec<String> {
    vec![
        out(1, 0, "0.00150000", 3, &[&d(0)]),
        out(2, 1, "0.00050000", 1, &[&d(1)]),
        out(3, 0, "0.00010000", 0, &[&d(0)]),
        out(4, 2, "0.00300000", 2, &[&d(2)]),
    ]
}

/// Build's `listunspent` with `minconf` 1: the confirmed ones.
pub fn outputs_confirmed() -> Vec<String> {
    vec![
        out(1, 0, "0.00150000", 3, &[&d(0)]),
        out(2, 1, "0.00050000", 1, &[&d(1)]),
        out(4, 2, "0.00300000", 2, &[&d(2)]),
    ]
}

/// A Balance read of [`outputs_all`].
pub fn script_read_send(sc: &ScriptedCore) {
    script_read(
        sc,
        TIP_HEIGHT,
        &unspent(&outputs_all()),
        &balances("0.00500000", "0.00010000"),
    );
}

/// The restore set at Watching, Balance showing [`outputs_all`]'s amounts
/// (one read), Send not yet touched.
pub fn amounts_send() -> (SendModel, BalanceModel, RestoreModel, Node, ScriptedCore) {
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read_send(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert!(b.balance(&m, &node, Duration::ZERO).sums.is_some());
    (SendModel::new(), b, m, node, sc)
}

/// [`send_ready`] on a Core of this `getnetworkinfo` version.
pub fn send_ready_on(version: u64) -> (SendModel, BalanceModel, RestoreModel, Node, ScriptedCore) {
    let (mut node, sc) = connected_on(version);
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    sc.clear();
    let mut b = BalanceModel::new();
    script_read_send(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    let mut s = SendModel::new();
    fill(&mut s, &b, &m, &node, PAY);
    assert!(s.build_gate(&b, &m, &node).enabled);
    (s, b, m, node, sc)
}

/// [`amounts_send`], with From member (0, 0), Pay to [`PAY`], Amount
/// "0.0015" and Fee rate "1.5": Build enabled.
pub fn send_ready() -> (SendModel, BalanceModel, RestoreModel, Node, ScriptedCore) {
    let (mut s, b, m, node, sc) = amounts_send();
    fill(&mut s, &b, &m, &node, PAY);
    assert!(s.build_gate(&b, &m, &node).enabled);
    (s, b, m, node, sc)
}

/// Choose From member (0, 0) and type the fields.
pub fn fill(s: &mut SendModel, b: &BalanceModel, m: &RestoreModel, node: &Node, pay: &str) {
    assert!(s.choose_from(b, m, node, 0), "From member (0, 0)");
    assert!(!s.edit_pay_to(pay));
    assert!(!s.edit_amount("0.0015"));
    assert!(!s.edit_fee("1.5"));
}

pub fn view(s: &SendModel, b: &BalanceModel, m: &RestoreModel, node: &Node) -> SendView {
    s.view(b, m, node, Duration::ZERO)
}

pub fn wd(label: &str, descriptor: &str, change: bool) -> WatchDescriptor {
    WatchDescriptor {
        label: label.to_owned(),
        descriptor: descriptor.to_owned(),
        change,
        discovery: false,
    }
}

/// A constructed setup of the restore set's set id with these descriptors,
/// checked and watched (an import, E13), Balance showing the amounts of
/// `outputs` (Core's `listunspent` entries).
pub fn watching_set(
    descs: Vec<WatchDescriptor>,
    outputs: &[String],
) -> (SendModel, BalanceModel, RestoreModel, Node, ScriptedCore) {
    watching_set_in(restore_set(), descs, outputs)
}

/// A card with two refuges (shape 0 `wsh(pk(@0))`, shape 1 `wsh(or_i(multi(2,@1,@2),
/// and_v(v:pkh(@3),older(26280))))`, as `mr create` minted it for regtest_send.rs), no plates.
pub const TWO_CARD: &str = "mr1pe7gqsgqy9pzyyzq8kcggqzpzrrz4hl27ejqyqpqqxpzstgy6dgjcqzqtfw9kw3m6hvps\nmr1pe7gqsg9qsqrqnyvzz9xd9ecqqqv65qhe3rr7y5qyzcdvwwja8zphva37wu5uy2e7dm";

/// [`watching_set`] on the restore set `m`.
pub fn watching_set_in(
    mut m: RestoreModel,
    descs: Vec<WatchDescriptor>,
    outputs: &[String],
) -> (SendModel, BalanceModel, RestoreModel, Node, ScriptedCore) {
    let (mut node, sc) = connected();
    let n = descs.len();
    let api = SetApi {
        set_id: SET_ID.to_owned(),
        last_line: "verify: passed".to_owned(),
        descriptors: descs,
    };
    check_other(&mut m, &mut node, &sc, &api);
    listed(&sc);
    items_4_5(&sc, &[]);
    import_all(&sc, n);
    watch(&mut m, &mut node, &sc);
    sc.clear();
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
    let mut b = BalanceModel::new();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(outputs),
        &balances("0.00000000", "0.00000000"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert!(b.balance(&m, &node, Duration::ZERO).sums.is_some());
    (SendModel::new(), b, m, node, sc)
}

// ---- a Build's Core calls ----------------------------------------------------------

pub fn script_tip(sc: &ScriptedCore) {
    sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
}

pub fn script_validate(sc: &ScriptedCore, address: &str, valid: bool) {
    sc.reply(
        Method::ValidateAddress,
        json!({ "isvalid": valid, "address": address }),
    );
}

pub fn script_addressinfo(sc: &ScriptedCore, address: &str, ismine: bool) {
    sc.reply(
        Method::GetAddressInfo,
        json!({ "address": address, "ismine": ismine, "solvable": ismine, "iswatchonly": false }),
    );
}

/// The change address's calls: member (0, 0)'s change chain (descriptor
/// 1) at index 0, 1, …, `i`, the indices before `i` used.
pub fn script_change(sc: &ScriptedCore, i: u32) {
    for n in 0..=i {
        sc.reply(Method::DeriveAddresses, json!([addr(1, n)]));
        sc.reply_text(
            Method::GetReceivedByAddress,
            if n < i { "0.00010000" } else { "0.00000000" },
        );
    }
}

pub fn script_unspent(sc: &ScriptedCore, outputs: &[String]) {
    sc.reply_text(Method::ListUnspent, &unspent(outputs));
}

/// `walletcreatefundedpsbt`'s result: the PSBT `psbt` (its bytes), `fee` as Core's text,
/// `changepos`.
pub fn script_funded_psbt(sc: &ScriptedCore, fee: &str, changepos: i64, psbt: &[u8]) {
    sc.reply_text(
        Method::WalletCreateFundedPsbt,
        &format!(
            "{{\"psbt\": \"{}\", \"fee\": {fee}, \"changepos\": {changepos}}}",
            b64(psbt)
        ),
    );
}

/// An honest Build's PSBT calls: `walletcreatefundedpsbt` (`fee`, `changepos`) whose PSBT
/// bytes are [`fixture_psbt`] of `outputs` and `inputs`, then [`script_decode`] of the same.
pub fn script_built(
    sc: &ScriptedCore,
    fee: &str,
    changepos: i64,
    outputs: &[(&str, &str)],
    inputs: &[&str],
    decoded_fee: &str,
) {
    script_built_weight(sc, fee, changepos, outputs, inputs, decoded_fee, None);
}

/// [`script_built`] with `decodepsbt`'s `weight`, when given.
#[allow(clippy::too_many_arguments)]
pub fn script_built_weight(
    sc: &ScriptedCore,
    fee: &str,
    changepos: i64,
    outputs: &[(&str, &str)],
    inputs: &[&str],
    decoded_fee: &str,
    weight: Option<u64>,
) {
    script_funded_psbt(sc, fee, changepos, &fixture_psbt(outputs, inputs));
    script_decode_weight(sc, outputs, inputs, decoded_fee, weight);
}

/// `decodepsbt`'s result: `outputs` (address, Core's amount text) and the
/// inputs' `witness_utxo` amounts.
pub fn script_decode(sc: &ScriptedCore, outputs: &[(&str, &str)], inputs: &[&str], fee: &str) {
    script_decode_weight(sc, outputs, inputs, fee, None);
}

/// [`script_decode`] with the transaction's `weight` (the unsigned weight), when given.
pub fn script_decode_weight(
    sc: &ScriptedCore,
    outputs: &[(&str, &str)],
    inputs: &[&str],
    fee: &str,
    weight: Option<u64>,
) {
    // Input i spends (txid(i + 1), vout i): the outputs Build gives `walletcreatefundedpsbt`
    // in this file's fixtures (`outputs_confirmed`'s member (0, 0) pair, or one `out(1, 0, ..)`),
    // so the decoded PSBT spends exactly them (Send checks it, bug hunt 2026-11-25 wallet#3).
    script_decode_vin(sc, &fixture_vin(inputs.len()), outputs, inputs, fee, weight);
}

/// [`script_decode_weight`] whose inputs spend `vin` (txid, vout).
pub fn script_decode_vin(
    sc: &ScriptedCore,
    vin: &[(String, u32)],
    outputs: &[(&str, &str)],
    inputs: &[&str],
    fee: &str,
    weight: Option<u64>,
) {
    let weight = weight
        .map(|w| format!("\"weight\": {w}, "))
        .unwrap_or_default();
    let vin: Vec<String> = vin
        .iter()
        .map(|(t, v)| format!("{{\"txid\": \"{t}\", \"vout\": {v}, \"sequence\": 4294967293}}"))
        .collect();
    let vout: Vec<String> = outputs
        .iter()
        .enumerate()
        .map(|(n, (a, v))| {
            format!(
                "{{\"value\": {v}, \"n\": {n}, \"scriptPubKey\": {{\"asm\": \"\", \"hex\": \"00\", \
                 \"address\": \"{a}\", \"type\": \"witness_v0_keyhash\"}}}}"
            )
        })
        .collect();
    let ins: Vec<String> = inputs
        .iter()
        .map(|v| {
            format!(
                "{{\"witness_utxo\": {{\"amount\": {v}, \"scriptPubKey\": {{\"hex\": \"00\"}}}}, \
                 \"bip32_derivs\": []}}"
            )
        })
        .collect();
    sc.reply_text(
        Method::DecodePsbt,
        &format!(
            "{{\"tx\": {{\"txid\": \"{}\", \"version\": 2, {weight}\"locktime\": 0, \"vin\": [{}], \
             \"vout\": [{}]}}, \"global_xpubs\": [], \"unknown\": {{}}, \"inputs\": [{}], \
             \"outputs\": [], \"fee\": {fee}}}",
            txid(99),
            vin.join(", "),
            vout.join(", "),
            ins.join(", ")
        ),
    );
}

/// The default Build of [`send_ready`]: Pay to valid, not this setup's,
/// change at index 0, member (0, 0)'s two confirmed outputs spent, fee 141
/// sat, the change (49,859 sat) at position 1.
pub fn script_build(sc: &ScriptedCore) {
    script_tip(sc);
    script_validate(sc, PAY, true);
    script_addressinfo(sc, PAY, false);
    script_change(sc, 0);
    script_unspent(sc, &outputs_confirmed());
    script_built(
        sc,
        "0.00000141",
        1,
        &[(PAY, "0.00150000"), (&addr(1, 0), "0.00049859")],
        &["0.00150000", "0.00050000"],
        "0.00000141",
    );
}

/// `api::address` for the change step: mr's value equal to Core's change
/// address at index 0.
pub fn change_api() -> Constructed {
    Constructed::address(&addr(1, 0))
}

/// "Build PSBT", run on a `STACK_BYTES` thread.
pub fn build(
    s: &mut SendModel,
    b: &BalanceModel,
    m: &RestoreModel,
    node: &mut Node,
    sc: &ScriptedCore,
    api: &dyn AddressApi,
) -> Result<(), Gate> {
    let mut core = sc.clone();
    big(|| s.build(b, m, node, &mut core, &CLOCK, api))
}

/// [`send_ready`], then a Build of [`script_build`]: the Review shown.
pub fn built() -> (SendModel, BalanceModel, RestoreModel, Node, ScriptedCore) {
    let (mut s, b, m, mut node, sc) = send_ready();
    script_build(&sc);
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    sc.clear();
    let v = view(&s, &b, &m, &node);
    assert!(v.review.is_some(), "{:?}", v.result);
    (s, b, m, node, sc)
}

/// The `walletcreatefundedpsbt` call's wallet and named parameters.
pub fn funded_call(sc: &ScriptedCore) -> (Option<String>, serde_json::Map<String, Value>) {
    sc.events()
        .into_iter()
        .find_map(|e| match e {
            refugium_node::fake::Event::NamedCall {
                wallet,
                method: Method::WalletCreateFundedPsbt,
                params,
            } => Some((wallet, params)),
            _ => None,
        })
        .expect("a walletcreatefundedpsbt call")
}

// ---- a Build held open ---------------------------------------------------------------

/// A Build on its own `STACK_BYTES` thread; the test gives its end to the
/// model.
pub struct LiveBuild {
    handle: Option<JoinHandle<BuildDone>>,
}

impl LiveBuild {
    /// Press "Build PSBT" and run the Build on its own thread.
    pub fn start(
        s: &mut SendModel,
        b: &BalanceModel,
        m: &RestoreModel,
        node: &mut Node,
        sc: &ScriptedCore,
        api: Constructed,
    ) -> LiveBuild {
        let call = s.begin_build(b, m, node).unwrap();
        let mut core = sc.clone();
        let handle = std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(move || send::run_build(call, &mut core, &CLOCK, &api))
            .unwrap();
        LiveBuild {
            handle: Some(handle),
        }
    }

    /// Wait until the script has received a call of `method`.
    pub fn wait_call(&self, sc: &ScriptedCore, method: Method) {
        let until = Instant::now() + Duration::from_secs(20);
        while !sc.calls().contains(&method) {
            assert!(Instant::now() < until, "the Build did not reach {method:?}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    /// Let the held call go on, wait for the Build's end and give it to the
    /// model.
    pub fn finish(mut self, go: Sender<()>, s: &mut SendModel, node: &mut Node) {
        go.send(()).unwrap();
        let done = self.handle.take().unwrap().join().unwrap();
        s.finish_build(node, done);
    }
}
