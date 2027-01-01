//! Restore, Receive, and build an unsigned payment through the same models as the GUI.
use crate::regtest_support::{Regtest, Session, first_session_of};
use crate::watch_support::big;
use base64::Engine;
use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;
use mr_codec::api::{self, Network, ScriptedIo, VerifyRequest};
use refugium_node::node::{NodeValues, SystemClock};
use refugium_view::balance::{BalanceModel, ClockTime, RealAddressApi, ReceiveState, ReceiveView};
use refugium_view::create::SaveResult;
use refugium_view::local::{LocalWallet, core::LocalCore};
use refugium_view::restore::{RestoreModel, Step5State};
use refugium_view::send::{self, SendModel};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

pub(super) struct GuiPayment {
    pub watch: String,
    local: LocalWallet,
    values: NodeValues,
    pub descriptors: Vec<String>,
    pub psbt: String,
    pub change_address: String,
    pub change_sats: u64,
}

impl GuiPayment {
    /// The recovered wallet of the very session that built the GUI payment. A new job
    /// must catch up with blocks mined since the previous payment.
    pub fn core(&self) -> LocalCore {
        LocalCore::new(
            (refugium_node::http::factory())(&self.values),
            self.local.clone(),
        )
    }
}

/// The offline holder runs the real `mr verify` card form with the backed-up
/// seed and other seats' public plates. Only the seed's own, set-bound check
/// and public record cross into the watch-only GUI.
fn offline_seat(kit: &RestoreModel, b: Xpriv, words: &str) -> (String, String) {
    let secp = Secp256k1::new();
    let path = "m/270028'/1'/0'";
    let child = b
        .derive_priv(&secp, &path.parse::<DerivationPath>().unwrap())
        .unwrap();
    let line = mr_codec::seatkey::line_text(
        0,
        "letter B",
        path,
        &Xpub::from_priv(&secp, &child),
        Some(b.fingerprint(&secp)),
    );

    let mut req = VerifyRequest::default();
    req.card = kit.card_values();
    req.digest = Some(
        kit.digest_value()
            .expect("Alice's kit includes its original card digest"),
    );
    req.keys.keys = kit.plate_values();
    req.seat_checks.seat_check = kit.seat_check_values();
    req.seeds.seeds.push(words.to_owned());
    let check = big(move || {
        let set_id = mr_codec::app::common::read_card(&req.card, Network::Regtest)
            .unwrap()
            .set_id();
        let result = api::verify(req, Network::Regtest, &mut ScriptedIo::new(""));
        assert_eq!(
            result.code(),
            0,
            "offline verify could not confirm Alice's seed"
        );
        let stdout = result.stdout();
        let checks: Vec<_> = stdout
            .lines()
            .filter_map(|s| s.strip_prefix("seed 1 → seat @0, sc:"))
            .collect();
        let [check] = checks.as_slice() else {
            panic!("expected one check from Alice's seed for seat @0")
        };
        format!("--seat-check {set_id}:@0=sc:{check}")
    });
    (line, check)
}

fn balance(s: &mut Session) -> BalanceModel {
    let mut b = BalanceModel::new();
    let call = b.begin_read(&s.m, &mut s.node).unwrap();
    let mut core = s.core(call.values());
    let done = big(|| {
        refugium_view::balance::run_read(call, core.as_mut(), &SystemClock, &RealAddressApi)
    });
    b.finish_read(
        &mut s.node,
        done,
        ClockTime {
            hour: 14,
            minute: 5,
        },
    );
    b
}

fn receive(s: &mut Session, b: &mut BalanceModel) -> ReceiveView {
    let call = b.begin_receive(&s.m, &mut s.node).unwrap();
    let mut core = s.core(call.values());
    let done = big(|| {
        refugium_view::balance::run_receive(call, core.as_mut(), &SystemClock, &RealAddressApi)
    });
    b.finish_receive(&s.m, &mut s.node, done);
    b.receive(&s.m, &s.node, Duration::ZERO)
}

pub(super) fn restore_and_pay(
    r: &Regtest,
    dir: &Path,
    alice_b: Xpriv,
    alice_b_words: &str,
    issued: &Value,
    payee: &str,
) -> GuiPayment {
    let kit = std::fs::read_to_string(dir.join("alice/public-kit.txt")).unwrap();
    let mut s = Session::with_model(r, RestoreModel::new());
    s.m.scan_public_records(&s.node, &kit).unwrap();
    let (key, check) = offline_seat(&s.m, alice_b, alice_b_words);
    s.m.scan_public_records(&s.node, &key).unwrap();

    // An untied recovery may watch existing coins, but it must withhold Receive.
    let mut s = first_session_of(s, Step5State::NotEveryTied);
    let mut b = balance(&mut s);
    let refused = receive(&mut s, &mut b);
    assert!(matches!(refused.state, ReceiveState::Refused(_)));
    assert!(refused.address.is_none());
    assert!(
        refused
            .shown
            .unwrap()
            .lead()
            .iter()
            .any(|line| line.contains("seat @0"))
    );

    s.m.scan_public_records(&s.node, &check).unwrap();
    let mut s = first_session_of(s, Step5State::Checked);
    let mut b = balance(&mut s);
    let next = receive(&mut s, &mut b);
    assert_eq!(next.state, ReceiveState::AddressReady, "{:?}", next.shown);
    assert_eq!(next.index, Some(1));
    assert_eq!(
        next.address.as_deref(),
        Some(issued[0][1].as_str().unwrap())
    );

    let kept = s.m.kept(&s.node).unwrap();
    let descriptors = kept
        .descriptors
        .iter()
        .filter(|d| !d.discovery)
        .map(|d| d.descriptor.clone())
        .collect();
    let mut send = SendModel::new();
    assert!(send.choose_from(&b, &s.m, &s.node, 0));
    assert!(!send.edit_pay_to(payee));
    assert!(!send.edit_amount("0.00040000"));
    assert!(!send.edit_fee("2"));
    let call = send.begin_build(&b, &s.m, &mut s.node).unwrap();
    let values = call.values().clone();
    let mut core = s.core(&values);
    let done = big(|| send::run_build(call, core.as_mut(), &SystemClock, &RealAddressApi));
    send.finish_build(&mut s.node, done);
    let view = send.view(&b, &s.m, &s.node, Duration::ZERO);
    let review = view
        .review
        .unwrap_or_else(|| panic!("GUI Send: {:?} {:?}", view.result, view.shown));
    assert_eq!(
        (review.inputs, review.inputs_sum, review.outputs.len()),
        (1, 100_000, 2)
    );
    let change = review.outputs.iter().find(|out| out.change).unwrap();
    let payment = review.outputs.iter().find(|out| !out.change).unwrap();
    assert_eq!(payment.address, payee);
    assert_eq!(payment.sats, 40_000);
    assert_eq!(change.address, issued[1][0].as_str().unwrap());
    assert!(review.fee > 0);
    assert_eq!(review.fee + payment.sats + change.sats, review.inputs_sum);

    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("unsigned.psbt");
    assert_eq!(
        send.save(&b, &s.m, &s.node, &path, false),
        SaveResult::Saved
    );
    let bytes = std::fs::read(path).unwrap();
    let saved = bitcoin::Psbt::deserialize(&bytes).unwrap();
    assert_eq!(saved.fee().unwrap().to_sat(), review.fee);
    let psbt = base64::engine::general_purpose::STANDARD.encode(bytes);
    GuiPayment {
        watch: kept.wallet.clone(),
        local: s.m.local_wallet().clone(),
        values,
        descriptors,
        psbt,
        change_address: change.address.clone(),
        change_sats: change.sats,
    }
}
