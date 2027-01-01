//! Plan lane D23, D23-7, `send.rs`: Send (UI spec §12.3) on a scripted Core
//! (plan "Test seams") and `api::address` for the change step (the real
//! call, a recording stand-in that runs it, or a constructed outcome): the
//! disabled states (SND-1), From (SND-3), Pay to (SND-4), Amount (SND-5),
//! Fee rate (SND-6), "Amounts" (SND-7), the own-address warning (SND-8),
//! Build (SND-9), the change address (SND-10), the call (SND-11), Not built
//! (SND-12), Review (SND-13) and Save (SND-14). Each row's test is named
//! exactly as the row.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod balance_support;
mod send_support;
mod watch_support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use balance_support::*;
use refugium_node::core::{Failure, Method};
use refugium_node::fake::{Event, ScriptedCore};
use refugium_node::job::JobKind;
use refugium_node::node::{Node, NodeState};
use refugium_node::reply::Reason;
use refugium_view::balance::BalanceModel;
use refugium_view::create::SaveResult;
use refugium_view::restore::{RestoreModel, Step6State};
use refugium_view::send::{self, SendModel};
use send_support::*;
use serde_json::{Value, json};
use watch_support::*;

/// Send is disabled with Balance's text (and its amber and elapsed-time
/// lines); nothing of From, Build, Review or Save shows.
fn assert_disabled(s: &SendModel, b: &BalanceModel, m: &RestoreModel, node: &Node, case: &str) {
    let now = Duration::from_secs(61);
    let bv = b.balance(m, node, now);
    assert!(bv.item.is_some(), "{case}: Balance shows no amounts");
    let v = s.view(b, m, node, now);
    assert!(!v.gate.enabled, "{case}: Send disabled");
    assert_eq!(
        v.gate.reason.as_deref(),
        Some(bv.lines.join("\n").as_str()),
        "{case}: with Balance's text"
    );
    assert_eq!(v.lines, bv.lines, "{case}: Balance's text on Send");
    assert_eq!(v.amber, bv.amber, "{case}: amber as Balance");
    assert_eq!(v.elapsed, bv.elapsed, "{case}: the elapsed-time lines");
    assert!(v.from.is_empty(), "{case}: no From list");
    assert!(!v.build.enabled, "{case}: Build disabled");
    assert!(v.review.is_none(), "{case}: no Review");
    assert!(v.save_label.is_none(), "{case}: no Save");
    assert!(v.footer.is_none(), "{case}: no footer while Send is off");
    assert!(
        !s.gate(b, m, node).enabled,
        "{case}: the Send button is disabled"
    );
}

/// Send enabled, From member (0, 0) chosen (plan review r3 M-1: each case
/// starts so).
fn ready() -> (SendModel, BalanceModel, RestoreModel, Node, ScriptedCore) {
    let (s, b, m, node, sc) = send_ready();
    let v = view(&s, &b, &m, &node);
    assert!(v.gate.enabled, "Send enabled");
    assert_eq!(v.chosen, Some(0), "From chosen");
    (s, b, m, node, sc)
}

/// The methods called after the first `n` events, named calls
/// (`walletcreatefundedpsbt`) included.
fn calls_after(sc: &ScriptedCore, n: usize) -> Vec<Method> {
    events_from(sc, n)
        .into_iter()
        .filter_map(|e| match e {
            Event::Call { method, .. } | Event::NamedCall { method, .. } => Some(method),
            _ => None,
        })
        .collect()
}

fn owned(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

// ---- SND-1 ---------------------------------------------------------------------------

#[test]
fn send_disabled_states() {
    // Item 1: Node not reachable's text (a Balance Refresh with no reply).
    {
        let (s, mut b, m, mut node, sc) = ready();
        sc.fail(Method::GetBlockchainInfo, Failure::NoReply);
        read(&mut b, &m, &mut node, &sc).unwrap();
        assert_eq!(
            view(&s, &b, &m, &node).lines,
            vec![Reason::U2 { port: 38332 }.text()]
        );
        assert_disabled(&s, &b, &m, &node, "(1) Node not reachable");
    }
    // Item 1: a check's text (a Connect that fails check 6).
    {
        let (s, b, m, mut node, _) = ready();
        let syncing = ScriptedCore::new().synced_but(
            NOW,
            Method::GetBlockchainInfo,
            chain_info("signet", 10, 20, NOW, TIP_TIME),
        );
        node.connect_with(&syncing.factory(), &CLOCK, &resolve)
            .unwrap();
        assert_disabled(&s, &b, &m, &node, "(1) a check's text");
    }
    // Item 2: the check-again text after rows E1, E8, E18 and E25.
    {
        let (s, b, mut m, node, _) = ready();
        m.edit_seat_check(1, "");
        assert_eq!(view(&s, &b, &m, &node).lines, owned(&[CHECK_AGAIN]));
        assert_disabled(&s, &b, &m, &node, "(2) after E1");
    }
    {
        let (s, b, mut m, mut node, sc) = ready();
        check_fast(&mut m, &mut node, &sc);
        to_screen(&sc);
        watch(&mut m, &mut node, &sc);
        sc.clear();
        assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::WalletFile);
        assert!(m.back_at_wallet_file(&mut node));
        assert_disabled(&s, &b, &m, &node, "(2) after E8");
    }
    {
        let (s, mut b, m, mut node, sc) = ready();
        sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
        sc.fail(Method::GetWalletInfo, Failure::CookieChanged);
        read(&mut b, &m, &mut node, &sc).unwrap();
        reconnect(&mut node);
        assert_eq!(view(&s, &b, &m, &node).lines, owned(&[CHECK_AGAIN]));
        assert_disabled(&s, &b, &m, &node, "(2) after E18, then Retry");
    }
    {
        let (s, b, m, mut node, _) = ready();
        reconnect(&mut node);
        assert_disabled(&s, &b, &m, &node, "(2) after E25");
    }
    // Item 3: while item 5c's rescan runs ("Rescan the chain" after the
    // offer, rescan ruling 2026-10-21), the rescan text in amber with the
    // elapsed-time display.
    {
        let (s, b, _, _, _) = ready();
        let (mut node, sc) = connected();
        let mut m = restore_set();
        check_fast(&mut m, &mut node, &sc);
        script_watching_run(&sc);
        watch(&mut m, &mut node, &sc);
        listed(&sc);
        items_4_5(&sc, &desc_texts(&descriptors()));
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        let go = sc.hold();
        sc.reply(Method::RescanBlockchain, rescan_ok());
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_rescan(n));
        live.wait_call(&sc, Method::RescanBlockchain, &mut m, Duration::ZERO);
        let v = s.view(&b, &m, &node, Duration::from_secs(61));
        assert_eq!(v.lines, owned(&[RESCAN]));
        assert!(v.amber, "(3) in amber");
        assert_eq!(v.elapsed, elapsed(0, 1), "(3) the elapsed-time display");
        assert_disabled(&s, &b, &m, &node, "(3) the rescan text");
        go.send(()).unwrap();
        live.finish(&mut m, &mut node, Duration::ZERO);
    }
    // Item 4: while another part of a run is in progress (at item 4; and
    // during an import, with the elapsed-time display).
    {
        let (s, b, mut m, mut node, sc) = ready();
        check_fast(&mut m, &mut node, &sc);
        listed(&sc);
        let go = sc.hold();
        items_4_5(&sc, &desc_texts(&descriptors()));
        let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
        live.wait_call(&sc, Method::GetWalletInfo, &mut m, Duration::ZERO);
        assert_eq!(
            view(&s, &b, &m, &node).lines,
            owned(&[RUN_LINE, AMOUNTS_SHOW])
        );
        assert_disabled(&s, &b, &m, &node, "(4) at item 4");
        go.send(()).unwrap();
        live.finish(&mut m, &mut node, Duration::ZERO);
    }
    {
        let (s, b, mut m, mut node, sc) = ready();
        let present: Vec<String> = desc_texts(&descriptors()).into_iter().skip(1).collect();
        check_fast(&mut m, &mut node, &sc);
        listed(&sc);
        items_4_5(&sc, &present);
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        let go = sc.hold();
        sc.reply(Method::ImportDescriptors, import_ok(1));
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
        live.wait_call(&sc, Method::ImportDescriptors, &mut m, Duration::ZERO);
        let v = s.view(&b, &m, &node, Duration::from_secs(61));
        assert_eq!(v.elapsed, elapsed(0, 1), "(4) the display during an import");
        assert_disabled(&s, &b, &m, &node, "(4) during an import");
        go.send(()).unwrap();
        live.finish(&mut m, &mut node, Duration::ZERO);
    }
    // Item 5: after a run ended in Wallet unusable, Import failed, Core
    // refused or Scanning.
    for case in [
        "Wallet unusable",
        "Import failed",
        "Core refused",
        "Scanning",
    ] {
        let (s, b, mut m, mut node, sc) = ready();
        check_fast(&mut m, &mut node, &sc);
        match case {
            "Wallet unusable" => {
                listed(&sc);
                sc.reply(
                    Method::GetWalletInfo,
                    json!({ "walletname": N, "private_keys_enabled": true, "descriptors": true,
                            "scanning": false, "txcount": 0 }),
                );
            }
            "Import failed" => {
                listed(&sc);
                items_4_5(&sc, &[]);
                sc.reply(Method::GetWalletInfo, walletinfo(0));
                sc.reply(
                    Method::ImportDescriptors,
                    json!([{ "success": false, "error": { "code": -4, "message": "Rescan failed." } }]),
                );
            }
            "Core refused" => {
                sc.fail(Method::ListWallets, rpc(-4, "Wallet already loading."));
            }
            _ => {
                listed(&sc);
                sc.reply(Method::GetWalletInfo, walletinfo(0));
                sc.reply(
                    Method::GetWalletInfo,
                    serde_json::from_str(&format!(
                        "{{\"walletname\": \"{N}\", \"private_keys_enabled\": false, \
                         \"descriptors\": true, \"txcount\": 0, \
                         \"scanning\": {{\"duration\": 3, \"progress\": 0.4567}}}}"
                    ))
                    .unwrap(),
                );
            }
        }
        watch(&mut m, &mut node, &sc);
        sc.clear();
        assert_eq!(
            view(&s, &b, &m, &node).lines.last().map(String::as_str),
            Some(OPEN_STEP6),
            "(5) {case}"
        );
        assert_disabled(&s, &b, &m, &node, &format!("(5) {case}"));
    }
    // Item 6: a Balance read that found `scanning`.
    {
        let (s, mut b, m, mut node, sc) = ready();
        script_read_scanning(&sc, "0.4567");
        read(&mut b, &m, &mut node, &sc).unwrap();
        assert_eq!(view(&s, &b, &m, &node).lines, vec![read_scanning(45)]);
        assert_disabled(&s, &b, &m, &node, "(6) scanning");
    }
    // Item 7: a Balance read ended by row R10, and by row R14.
    {
        let (s, mut b, m, mut node, sc) = ready();
        sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        sc.fail(Method::ListUnspent, rpc(-8, "Invalid parameter"));
        read(&mut b, &m, &mut node, &sc).unwrap();
        assert_disabled(&s, &b, &m, &node, "(7) row R10");
    }
    {
        let (s, mut b, m, mut node, sc) = ready();
        sc.reply(
            Method::GetBlockchainInfo,
            chain_info("signet", 10, 20, NOW, TIP_TIME),
        );
        read(&mut b, &m, &mut node, &sc).unwrap();
        assert_disabled(&s, &b, &m, &node, "(7) row R14");
    }
    // Item 8: no read since the latest run reached Watching.
    {
        let (s, b, mut m, mut node, sc) = ready();
        check_fast(&mut m, &mut node, &sc);
        script_watching_run(&sc);
        watch(&mut m, &mut node, &sc);
        sc.clear();
        assert_eq!(view(&s, &b, &m, &node).lines, owned(&[PRESS_REFRESH]));
        assert_disabled(&s, &b, &m, &node, "(8) no read");
    }
}

// ---- SND-3 ---------------------------------------------------------------------------

#[test]
fn from_title_lines() {
    let (s, b, m, node, _sc) = amounts_send();
    let v = view(&s, &b, &m, &node);
    // S-2 (a): two members of one refuge and epoch are listed apart, their
    // titles equal, their labels (label(0), label(2)) telling them apart.
    for i in 0..2 {
        assert_eq!(
            v.from[i].title, "OWNER AND HEIR OR EMERGENCY KEY · Origin",
            "{i}"
        );
        assert_eq!(
            v.from[i].spoken, "Owner and heir or emergency key, Origin epoch",
            "{i}"
        );
    }
    assert_ne!(v.from[0].label, v.from[1].label);
}

#[test]
fn send_from_list() {
    let (mut s, b, m, node, sc) = amounts_send();
    let n = sc.events().len();
    let v = view(&s, &b, &m, &node);
    assert!(v.gate.enabled, "Send enabled while Balance shows amounts");
    let from: Vec<(String, u64, bool, Option<&str>)> = v
        .from
        .iter()
        .map(|f| {
            (
                f.label.clone(),
                f.confirmed,
                f.selectable,
                f.reason.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        from,
        vec![
            // 150,000 on the receive chain and 50,000 on the change chain.
            (label(0), 200_000, true, None),
            (label(2), 300_000, true, None),
        ],
        "members with a 1-confirmation output, label and confirmed sum"
    );
    assert_eq!(v.from_none, None);
    assert!(s.choose_from(&b, &m, &node, 1));
    assert_eq!(view(&s, &b, &m, &node).chosen, Some(1));
    assert_eq!(
        view(&s, &b, &m, &node).everything_label,
        "Send everything from this member"
    );
    assert!(
        events_from(&sc, n).is_empty(),
        "opening Send and choosing From make no Core call: {:?}",
        events_from(&sc, n)
    );
}

#[test]
fn send_from_none() {
    // Only unconfirmed outputs: no member is listed.
    let (s, b, m, node, _) = watching_set(
        descriptors(),
        &[
            send_support::out(1, 0, "0.00150000", 0, &[&d(0)]),
            send_support::out(2, 0, "0.00050000", 0, &[&d(2)]),
        ],
    );
    let v = view(&s, &b, &m, &node);
    assert!(v.from.is_empty(), "{:?}", v.from);
    assert_eq!(v.from_none, Some(NO_FUNDS));
    assert_eq!(
        refugium_view::send::texts::EVERYTHING_LABEL,
        "Send everything from this wallet"
    );
    assert!(!s.build_gate(&b, &m, &node).enabled);
}

const ANY: &str = "@0 any time; @1 from height 1,260,000 (≈ 2042-10-04)";
const LOCKED: &str =
    "@0 from height 1,300,000 (≈ 2043-06-01); @1 from height 1,260,000 (≈ 2042-10-04)";

fn member(i: u32, paths: &str) -> String {
    format!(
        "member (0, {i}) [card 0af3092e]: chain {}, change chain {}; {paths}; shape 0 (id 41a87051)",
        2 * i,
        2 * i + 1
    )
}

/// Member (0, 0) on `wsh(`, any time, empty; member (0, 1) as given, with
/// 0.00100000 confirmed.
fn one_member(desc01: &str, paths: &str) -> (SendModel, BalanceModel, RestoreModel, Node) {
    let descs = vec![
        wd(&member(0, ANY), "wsh(pk(A00))#aaaaaaaa", false),
        wd("", "wsh(pk(A00c))#aaaaaaab", true),
        wd(&member(1, paths), desc01, false),
        wd("", &desc01.replace(")#", "c)#"), true),
    ];
    let (s, b, m, node, _) = watching_set(
        descs,
        &[send_support::out(1, 0, "0.00100000", 1, &[desc01])],
    );
    (s, b, m, node)
}

fn assert_greyed(desc01: &str, paths: &str, text: &str, case: &str) {
    let (mut s, b, m, node) = one_member(desc01, paths);
    let v = view(&s, &b, &m, &node);
    assert_eq!(v.from.len(), 1, "{case}: listed");
    assert_eq!(v.from[0].label, member(1, paths), "{case}");
    assert_eq!(v.from[0].confirmed, 100_000, "{case}");
    assert!(!v.from[0].selectable, "{case}: not selectable");
    assert_eq!(
        v.from[0].reason.as_deref(),
        Some(text),
        "{case}: greyed with"
    );
    assert!(!s.choose_from(&b, &m, &node, 0), "{case}: cannot be chosen");
    assert_eq!(view(&s, &b, &m, &node).chosen, None, "{case}");
}

#[test]
fn ts_from_taproot_on() {
    let (mut s, b, m, node) = one_member("tr(K01,pk(B01))#aaaaaaac", ANY);
    let v = view(&s, &b, &m, &node);
    assert!(v.from[0].selectable);
    assert_eq!(v.from[0].reason, None);
    assert!(s.choose_from(&b, &m, &node, 0));
}

#[test]
fn ts_no_weight() {
    struct Refuse;
    impl refugium_view::balance::AddressApi for Refuse {
        fn address(
            &self,
            _: mr_codec::api::AddressRequest,
            _: mr_codec::api::Network,
            _: &mut dyn mr_codec::api::Io,
        ) -> mr_codec::api::Outcome<Option<String>> {
            panic!("must not request change")
        }
        fn input_weights(
            &self,
            _: Vec<String>,
            shape: usize,
            epoch: u64,
            slot: usize,
            _: mr_codec::api::Network,
        ) -> Result<Vec<mr_codec::api::InputWeight>, String> {
            assert_eq!((shape, epoch, slot), (0, 0, 0));
            Err("boom".into())
        }
    }
    let default = change_api();
    let api: &dyn refugium_view::balance::AddressApi = &default;
    let label = member(0, ANY);
    for (label, api, suffix) in [
        (label.as_str(), api, ""),
        (&label, &Refuse, " mr says: boom"),
        (label.split_once("; shape").unwrap().0, &Refuse, ""),
    ] {
        let tr = "tr(K01,pk(B01))#aaaaaaac";
        let (mut s, b, m, mut node, sc) = watching_set(
            vec![wd(label, tr, false)],
            &[send_support::out(1, 0, "0.01000000", 1, &[tr])],
        );
        fill(&mut s, &b, &m, &node, PAY);
        let n = sc.events().len();
        script_tip(&sc);
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        build(&mut s, &b, &m, &mut node, &sc, api).unwrap();
        assert_eq!(
            calls_after(&sc, n),
            vec![
                Method::GetBlockchainInfo,
                Method::ValidateAddress,
                Method::GetAddressInfo
            ]
        );
        assert_eq!(
            view(&s, &b, &m, &node).result,
            [format!(
                "The size of a payment from this wallet could not be worked out, so no PSBT was built.{suffix}"
            )]
        );
    }
    assert_eq!(*default.calls.lock().unwrap(), 0);
}

#[test]
fn send_from_no_anytime_greyed() {
    assert_greyed(
        "wsh(pk(A01))#aaaaaaac",
        LOCKED,
        NO_ANYTIME,
        "every path locked",
    );
    // An open row's "any time, an open row" part does not end ` any time`.
    assert_greyed(
        "wsh(pk(A01))#aaaaaaac",
        "@0 from height 1,300,000 (≈ 2043-06-01); @1 from height 1 (any time, an open row)",
        NO_ANYTIME,
        "an open row",
    );
}

#[test]
fn send_from_taproot_locked() {
    assert_greyed(
        "tr(K01,pk(B01))#aaaaaaac",
        LOCKED,
        NO_ANYTIME,
        "no open path",
    );
}

// ---- SND-4 ---------------------------------------------------------------------------

#[test]
fn send_payto_invalid() {
    let (mut s, b, m, mut node, sc) = amounts_send();
    fill(&mut s, &b, &m, &node, MAINNET);
    let n = sc.events().len();
    script_tip(&sc);
    script_validate(&sc, MAINNET, false);
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    assert_eq!(
        calls_after(&sc, n),
        vec![Method::GetBlockchainInfo, Method::ValidateAddress],
        "Build ends at isvalid false: no getaddressinfo, no later call"
    );
    let v = view(&s, &b, &m, &node);
    assert_eq!(v.pay_to.refusal.as_deref(), Some(PAY_TO_REFUSED));
    assert!(
        v.result.is_empty(),
        "Pay to's text, not row R10's: {:?}",
        v.result
    );
    assert!(v.review.is_none());
    assert!(v.build.enabled, "Build PSBT enabled again");
    assert!(!v.read_only, "the fields editable");
    // Until Pay to changes.
    assert!(!s.edit_amount("0.0014"));
    assert_eq!(
        view(&s, &b, &m, &node).pay_to.refusal.as_deref(),
        Some(PAY_TO_REFUSED),
        "another field's change keeps it"
    );
    assert!(!s.edit_pay_to(PAY));
    assert_eq!(view(&s, &b, &m, &node).pay_to.refusal, None);
}

/// rw-mainnet-unknown-address-type: an address Core accepts whose type this version does
/// not know (witness version 2 and up, or a version 1 program that is not taproot's 32
/// bytes) is refused before any money call.
#[test]
fn send_payto_unknown_address_type() {
    use bitcoin::{WitnessProgram, WitnessVersion};
    let at = |version, len: usize| {
        let program = WitnessProgram::new(version, &vec![7u8; len]).unwrap();
        bitcoin::Address::from_witness_program(program, bitcoin::KnownHrp::Testnets).to_string()
    };
    for (case, address) in [
        ("version 2", at(WitnessVersion::V2, 32)),
        ("version 16, two bytes", at(WitnessVersion::V16, 2)),
        ("version 1, 20 bytes", at(WitnessVersion::V1, 20)),
    ] {
        for typed in [address.clone(), address.to_ascii_uppercase()] {
            let (mut s, b, m, mut node, sc) = amounts_send();
            fill(&mut s, &b, &m, &node, &typed);
            let n = sc.events().len();
            script_tip(&sc);
            script_validate(&sc, &address, true);
            build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
            assert_eq!(
                calls_after(&sc, n),
                vec![Method::GetBlockchainInfo, Method::ValidateAddress],
                "{case}: Build ends at validateaddress"
            );
            let v = view(&s, &b, &m, &node);
            assert_eq!(
                v.pay_to.refusal.as_deref(),
                Some("This version does not know this address type. Use a newer version."),
                "{case}"
            );
            assert!(v.result.is_empty(), "{case}: {:?}", v.result);
            assert!(v.review.is_none(), "{case}");
            assert!(v.build.enabled, "{case}");
            // Until Pay to changes.
            assert!(!s.edit_pay_to(PAY));
            assert_eq!(view(&s, &b, &m, &node).pay_to.refusal, None, "{case}");
        }
    }
    // Taproot (version 1, 32 bytes) is a known type: the Build goes on.
    let (mut s, b, m, mut node, sc) = amounts_send();
    let taproot = at(WitnessVersion::V1, 32);
    fill(&mut s, &b, &m, &node, &taproot);
    let n = sc.events().len();
    script_tip(&sc);
    script_validate(&sc, &taproot, true);
    script_addressinfo(&sc, &taproot, false);
    let _ = build(&mut s, &b, &m, &mut node, &sc, &change_api());
    assert!(calls_after(&sc, n).contains(&Method::GetAddressInfo));
    assert_eq!(view(&s, &b, &m, &node).pay_to.refusal, None);
}

#[test]
fn send_payto_checked_by_build_only() {
    let (mut s, b, m, mut node, sc) = amounts_send();
    let n = sc.events().len();
    fill(&mut s, &b, &m, &node, MAINNET);
    // Pay to edited, then left for another field: no call.
    assert!(!s.edit_pay_to(PAY));
    assert!(!s.edit_fee("2"));
    let _ = view(&s, &b, &m, &node);
    assert!(
        events_from(&sc, n).is_empty(),
        "Pay to losing focus makes no call: {:?}",
        events_from(&sc, n)
    );
    script_build(&sc);
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    let calls = calls_after(&sc, n);
    assert_eq!(
        &calls[..2],
        &[Method::GetBlockchainInfo, Method::ValidateAddress],
        "validateaddress right after Build's getblockchaininfo"
    );
    assert_eq!(
        calls
            .iter()
            .filter(|c| **c == Method::ValidateAddress)
            .count(),
        1
    );
}

#[test]
fn send_payto_trim() {
    let (mut s, b, m, mut node, sc) = amounts_send();
    fill(&mut s, &b, &m, &node, &format!(" \n{PAY} \r\n "));
    let n = sc.events().len();
    script_build(&sc);
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    let calls = calls_with(&sc, n);
    let validate = calls
        .iter()
        .find(|(_, m, _)| *m == Method::ValidateAddress)
        .unwrap();
    assert_eq!(
        validate.2,
        vec![json!(PAY)],
        "spaces and line breaks removed"
    );
    let info = calls
        .iter()
        .find(|(_, m, _)| *m == Method::GetAddressInfo)
        .unwrap();
    assert_eq!(info.2, vec![json!(PAY)]);
    let (_, p) = funded_call(&sc);
    assert_eq!(p["outputs"], json!([{ PAY: "0.00150000" }]));
}

// ---- SND-8 ---------------------------------------------------------------------------

#[test]
fn send_payto_getaddressinfo_on_n() {
    let (mut s, b, m, mut node, sc) = send_ready();
    let n = sc.events().len();
    script_build(&sc);
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    let calls = calls_with(&sc, n);
    let at = |method| calls.iter().position(|(_, m, _)| *m == method).unwrap();
    let (vi, ii) = (at(Method::ValidateAddress), at(Method::GetAddressInfo));
    assert_eq!(ii, vi + 1, "getaddressinfo right after validateaddress");
    assert_eq!(calls[vi].0, None, "validateaddress on the node");
    assert_eq!(
        calls[ii].0.as_deref(),
        Some(N),
        "getaddressinfo on wallet N"
    );
    assert_eq!(calls[ii].2, calls[vi].2, "for the same text");
}

#[test]
fn send_payto_ismine_warning() {
    let (mut s, b, m, mut node, sc) = send_ready();
    script_tip(&sc);
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, true);
    script_change(&sc, 0);
    script_unspent(&sc, &outputs_confirmed());
    script_built(
        &sc,
        "0.00000141",
        1,
        &[(PAY, "0.00150000"), (&addr(1, 0), "0.00049859")],
        &["0.00150000", "0.00050000"],
        "0.00000141",
    );
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    let v = view(&s, &b, &m, &node);
    assert_eq!(v.ismine, Some(ISMINE));
    assert!(v.review.is_some(), "Build allowed: {:?}", v.result);
    // Until Pay to changes.
    assert!(!s.edit_pay_to(MAINNET));
    assert_eq!(view(&s, &b, &m, &node).ismine, None);
}

#[test]
fn send_payto_testnet_address() {
    let (mut s, b, m, mut node, sc) = send_ready();
    script_build(&sc);
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    let v = view(&s, &b, &m, &node);
    assert_eq!(v.pay_to.refusal, None);
    assert!(v.review.is_some(), "{:?}", v.result);
    let (_, p) = funded_call(&sc);
    assert_eq!(
        p["outputs"],
        json!([{ PAY: "0.00150000" }]),
        "used as typed"
    );
}

// ---- SND-5, SND-6, SND-7 -------------------------------------------------------------

/// The restore set with member (0, 0) holding 2.00000000 sBTC confirmed.
fn two_coins() -> (SendModel, BalanceModel, RestoreModel, Node) {
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[send_support::out(1, 0, "2.00000000", 6, &[&d(0)])]),
        &balances("2.00000000", "0.00000000"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    let mut s = SendModel::new();
    assert!(s.choose_from(&b, &m, &node, 0));
    (s, b, m, node)
}

#[test]
fn send_amount_field() {
    let (mut s, b, m, node) = two_coins();
    let text = amount_refused("2.00000000");
    for typed in [
        "0,001",
        "1,000",
        "-1",
        "1e3",
        "+1",
        "0.000000001",
        "0",
        "0.00000000",
        "2.00000001",
        "18446744073709551616",
        "184467440737.09551616",
        "1.",
        ".5",
    ] {
        assert!(!s.edit_amount(typed));
        let v = view(&s, &b, &m, &node);
        assert_eq!(
            v.amount.refusal.as_deref(),
            Some(text.as_str()),
            "{typed:?}"
        );
        assert_eq!(v.amount.value, None, "{typed:?}");
        assert!(!v.build.enabled, "{typed:?}");
    }
    for (typed, sats) in [
        ("0.29", 29_000_000),
        ("1.15", 115_000_000),
        (" 0.29 ", 29_000_000),
        ("2", 200_000_000),
        ("0.00000001", 1),
        ("002.0", 200_000_000),
    ] {
        assert!(!s.edit_amount(typed));
        let v = view(&s, &b, &m, &node);
        assert_eq!(v.amount.refusal, None, "{typed:?}");
        assert_eq!(v.amount.value, Some(sats), "{typed:?}");
    }
    // Empty: not accepted, no text.
    assert!(!s.edit_amount(""));
    let v = view(&s, &b, &m, &node);
    assert_eq!((v.amount.value, v.amount.refusal), (None, None));
    assert_eq!(send::parse_amount("0.29"), Some(29_000_000));
    assert_eq!(send::parse_amount("1.15"), Some(115_000_000));
}

#[test]
fn send_fee_field() {
    let (mut s, b, m, node) = two_coins();
    for typed in [
        "0.5",
        "5000",
        "1.2345",
        "1,5",
        "0.999",
        "1000.001",
        "0",
        "-1",
        "1e2",
        "18446744073709551616",
        "",
    ] {
        assert!(!s.edit_fee(typed));
        let v = view(&s, &b, &m, &node);
        let want = (!typed.is_empty()).then_some(FEE_REFUSED);
        assert_eq!(v.fee.refusal.as_deref(), want, "{typed:?}");
        assert_eq!(v.fee.value, None, "{typed:?}");
    }
    for (typed, thousandths, sent) in [
        ("1.001", 1_001, "1.001"),
        ("2.01", 2_010, "2.010"),
        ("1", 1_000, "1.000"),
        ("1000", 1_000_000, "1000.000"),
        (" 7 ", 7_000, "7.000"),
        ("1.15", 1_150, "1.150"),
    ] {
        assert!(!s.edit_fee(typed));
        let v = view(&s, &b, &m, &node);
        assert_eq!(v.fee.refusal, None, "{typed:?}");
        assert_eq!(v.fee.value, Some(thousandths), "{typed:?}");
        assert_eq!(send::fee_string(thousandths), sent, "{typed:?}");
    }
    assert_eq!(send::parse_fee("1.001"), Some(1_001));
    assert_eq!(send::parse_fee("2.01"), Some(2_010));
}

#[test]
fn send_amount_strings() {
    assert_eq!(send::amount_string(150_000), "0.00150000");
    assert_eq!(send::amount_string(100_000_000), "1.00000000");
    assert_eq!(send::amount_string(1_234_567_890), "12.34567890");
    for (typed, sent) in [("007", "7.000"), ("7", "7.000"), ("1.5", "1.500")] {
        assert_eq!(
            send::fee_string(send::parse_fee(typed).unwrap()),
            sent,
            "{typed}"
        );
    }
    // As sent: JSON strings.
    let (mut s, b, m, mut node, sc) = send_ready();
    script_build(&sc);
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    let (_, p) = funded_call(&sc);
    assert_eq!(p["outputs"], json!([{ PAY: "0.00150000" }]));
    assert_eq!(p["options"]["fee_rate"], json!("1.500"));
}

#[test]
fn send_everything() {
    let (mut s, b, m, mut node, sc) = send_ready();
    assert!(!s.edit_amount(""));
    s.set_everything(true);
    assert!(s.build_gate(&b, &m, &node).enabled, "Send everything");
    script_tip(&sc);
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, false);
    // The everything choice makes no change: no change address calls (SP-10).
    script_unspent(&sc, &outputs_confirmed());
    script_built(
        &sc,
        "0.00000110",
        -1,
        &[(PAY, "0.00199890")],
        &["0.00150000", "0.00050000"],
        "0.00000110",
    );
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    let (_, p) = funded_call(&sc);
    assert_eq!(
        p["outputs"],
        json!([{ PAY: "0.00200000" }]),
        "Amount is the inputs' sum, the change-chain output included"
    );
    assert_eq!(p["options"]["subtractFeeFromOutputs"], json!([0]));
    assert!(view(&s, &b, &m, &node).review.is_some());
}

/// Bug hunt 2026-11-25 wallet#3: Build checks the decoded PSBT as the move-in does. It must
/// spend exactly the outputs given, pay Pay to exactly Amount in its one output not marked
/// change, and put any change at the address mr and Core agreed on; "Send everything" makes one
/// output to Pay to and no change. Otherwise no Review is kept and the check's text shows.
#[test]
fn send_build_psbt_checked() {
    const FOREIGN: &str = "tb1qcx9zanxhty5avfx29364025ljm3kxtvs925s5v38ks03ut5x6g2qat8hrp";
    let change = addr(1, 0);
    let both = ["0.00150000", "0.00050000"];
    let three = ["0.00150000", "0.00050000", "0.00300000"];
    // The decoded inputs' amounts 10,000 sat above listunspent's for the second coin.
    let more = ["0.00150000", "0.00060000"];
    // (case, Send everything, changepos, decoded outputs, decoded inputs, Review kept)
    #[allow(clippy::type_complexity)]
    let cases: Vec<(&str, bool, i64, Vec<(&str, &str)>, &[&str], bool)> = vec![
        (
            "honest",
            false,
            1,
            vec![(PAY, "0.00150000"), (&change, "0.00049859")],
            &both,
            true,
        ),
        (
            "pays another address",
            false,
            1,
            vec![(FOREIGN, "0.00150000"), (&change, "0.00049859")],
            &both,
            false,
        ),
        (
            "pays another amount",
            false,
            1,
            vec![(PAY, "0.00140000"), (&change, "0.00059859")],
            &both,
            false,
        ),
        (
            "change to another address",
            false,
            1,
            vec![(PAY, "0.00150000"), (FOREIGN, "0.00049859")],
            &both,
            false,
        ),
        (
            "an output more",
            false,
            1,
            vec![
                (PAY, "0.00150000"),
                (&change, "0.00039859"),
                (FOREIGN, "0.00010000"),
            ],
            &both,
            false,
        ),
        (
            "spends another output",
            false,
            1,
            vec![(PAY, "0.00150000"), (&change, "0.00349859")],
            &three,
            false,
        ),
        (
            "everything, honest",
            true,
            -1,
            vec![(PAY, "0.00199859")],
            &both,
            true,
        ),
        (
            "everything, with change",
            true,
            1,
            vec![(PAY, "0.00100000"), (&change, "0.00099859")],
            &both,
            false,
        ),
        (
            "everything, output short of the fee",
            true,
            -1,
            vec![(PAY, "0.00150000")],
            &both,
            false,
        ),
        (
            "tiny change, fee field low",
            false,
            1,
            vec![(PAY, "0.00150000"), (&change, "0.00000500")],
            &both,
            false,
        ),
        (
            "inputs other than listunspent's",
            false,
            1,
            vec![(PAY, "0.00150000"), (&change, "0.00059859")],
            &more,
            false,
        ),
        (
            "everything, another address",
            true,
            -1,
            vec![(FOREIGN, "0.00199859")],
            &both,
            false,
        ),
    ];
    for (case, everything, changepos, outputs, inputs, kept) in cases {
        let (mut s, b, m, mut node, sc) = send_ready();
        if everything {
            assert!(!s.edit_amount(""));
            s.set_everything(true);
        }
        script_tip(&sc);
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        if !everything {
            script_change(&sc, 0);
        }
        script_unspent(&sc, &outputs_confirmed());
        script_built(&sc, "0.00000141", changepos, &outputs, inputs, "0.00000141");
        build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
        let v = view(&s, &b, &m, &node);
        assert_eq!(v.review.is_some(), kept, "{case}: {:?}", v.result);
        if !kept {
            assert_eq!(
                v.result,
                [refugium_view::variants::PSBT_CHECK_FAILED],
                "{case}"
            );
            assert_eq!(v.save_label, None, "{case}: nothing to save");
        }
    }
    // Pay to typed in capitals: Core's `validateaddress` writes it as the decoded PSBT does,
    // so the honest PSBT is kept.
    let (mut s, b, m, mut node, sc) = send_ready();
    assert!(!s.edit_pay_to(&PAY.to_ascii_uppercase()));
    script_build(&sc);
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    let v = view(&s, &b, &m, &node);
    assert!(v.review.is_some(), "{:?}", v.result);

    // Bug hunt fix review (Fable) F1: the paid output is bound to the Pay to typed, not to
    // `validateaddress`'s reply. (case, Pay to typed, validateaddress's address, the address the
    // PSBT and its decoding pay, Review kept)
    let upper = PAY.to_ascii_uppercase();
    let cases: [(&str, &str, &str, &str, bool); 3] = [
        (
            "validateaddress names another address, the PSBT pays it",
            PAY,
            FOREIGN,
            FOREIGN,
            false,
        ),
        (
            "Pay to in capitals, validateaddress echoes the capitals",
            &upper,
            &upper,
            PAY,
            true,
        ),
        (
            "Pay to in capitals, validateaddress names another address",
            &upper,
            FOREIGN,
            FOREIGN,
            false,
        ),
    ];
    for (case, typed, validated, paid, kept) in cases {
        let (mut s, b, m, mut node, sc) = send_ready();
        assert!(!s.edit_pay_to(typed));
        script_tip(&sc);
        script_validate(&sc, validated, true);
        script_addressinfo(&sc, validated, false);
        script_change(&sc, 0);
        script_unspent(&sc, &outputs_confirmed());
        script_built(
            &sc,
            "0.00000141",
            1,
            &[(paid, "0.00150000"), (&change, "0.00049859")],
            &both,
            "0.00000141",
        );
        build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
        let v = view(&s, &b, &m, &node);
        assert_eq!(v.review.is_some(), kept, "{case}: {:?}", v.result);
        if !kept {
            assert_eq!(
                v.result,
                [refugium_view::variants::PSBT_CHECK_FAILED],
                "{case}"
            );
            assert_eq!(v.save_label, None, "{case}: nothing to save");
        }
    }
}

/// The fee must be an exact non-negative decimal. A prior transaction alone
/// cannot stand in for decodepsbt's per-input witness amount.
#[test]
fn send_build_requires_readable_fee_and_witness_amount() {
    let change = addr(1, 0);
    let outputs = [(PAY, "0.00150000"), (change.as_str(), "0.00049859")];
    let psbt = fixture_psbt(&outputs, &["0.00150000", "0.00050000"]);
    for (case, fee) in [
        ("missing fee", ""),
        ("negative fee", r#""fee":-0.00000141,"#),
        ("exponent fee", r#""fee":1.41e-6,"#),
        ("non_witness_utxo only", r#""fee":0.00000141,"#),
    ] {
        let (mut s, b, m, mut node, sc) = send_ready();
        script_tip(&sc);
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        script_change(&sc, 0);
        script_unspent(&sc, &outputs_confirmed());
        sc.reply_text(
            Method::WalletCreateFundedPsbt,
            &format!(r#"{{"psbt":"{}",{fee}"changepos":1}}"#, b64(&psbt)),
        );
        let last = if case == "non_witness_utxo only" {
            sc.reply_text(
                Method::DecodePsbt,
                &format!(
                    r#"{{
                    "tx":{{"vout":[
                        {{"value":0.00150000,"scriptPubKey":{{"address":"{PAY}"}}}},
                        {{"value":0.00049859,"scriptPubKey":{{"address":"{change}"}}}}
                    ]}},
                    "inputs":[
                        {{"witness_utxo":{{"amount":0.00150000}}}},
                        {{"non_witness_utxo":{{"vout":[{{"value":0.00050000}}]}}}}
                    ]
                }}"#
                ),
            );
            Method::DecodePsbt
        } else {
            Method::WalletCreateFundedPsbt
        };
        build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
        let v = view(&s, &b, &m, &node);
        assert_eq!(
            v.result,
            [format!(
                "Bitcoin Core answered {} with an error: HTTP 200.",
                last.name()
            )],
            "{case}"
        );
        assert!(v.review.is_none() && v.save_label.is_none(), "{case}");
    }
}

/// Bug hunt 2026-11-25 fix review r3 F1: the checks read the PSBT bytes the wallet keeps and
/// saves, not only `decodepsbt`'s account of them. Here `decodepsbt` always describes the honest
/// transaction; the bytes Core's `walletcreatefundedpsbt` returned say otherwise, and Build keeps
/// nothing. `non_witness_utxo`, where present, must be the transaction the input spends and hold
/// the `witness_utxo` output; each input's amount must be `listunspent`'s for that output.
#[test]
fn send_build_psbt_bytes_checked() {
    use bitcoin::{Amount, Transaction, TxOut};
    const FOREIGN: &str = "tb1qcx9zanxhty5avfx29364025ljm3kxtvs925s5v38ks03ut5x6g2qat8hrp";
    let change = addr(1, 0);
    let honest_out: Vec<(&str, &str)> = vec![(PAY, "0.00150000"), (&change, "0.00049859")];
    let honest_in = ["0.00150000", "0.00050000"];
    // A previous transaction whose output 0 is coin 1 (150,000 sat at the fixture script).
    let prev = |sats: u64| Transaction {
        version: bitcoin::transaction::Version::TWO,
        lock_time: bitcoin::absolute::LockTime::ZERO,
        input: vec![],
        output: vec![TxOut {
            value: Amount::from_sat(sats),
            script_pubkey: coin_script(),
        }],
    };
    // The PSBT `bytes` with input 0's sighash type set to `n`.
    let with_sighash = |bytes: &[u8], n: u32| {
        let mut p = bitcoin::Psbt::deserialize(bytes).unwrap();
        p.inputs[0].sighash_type = Some(bitcoin::psbt::PsbtSighashType::from_u32(n));
        p.serialize()
    };
    let real = prev(150_000).compute_txid().to_string();
    let vin = fixture_vin(2);
    let bound = vec![(real.clone(), 0u32), vin[1].clone()];
    // listunspent and decodepsbt naming coin 1 by `real` (its non_witness_utxo's txid).
    let confirmed_real: Vec<String> = outputs_confirmed()
        .iter()
        .map(|o| o.replace(&txid(1), &real))
        .collect();
    // (case, decoded vin, decoded inputs, listunspent, bytes, Review kept)
    #[allow(clippy::type_complexity)]
    let cases: Vec<(
        &str,
        Vec<(String, u32)>,
        [&str; 2],
        Vec<String>,
        Vec<u8>,
        bool,
    )> = vec![
        (
            "honest",
            vin.clone(),
            honest_in,
            outputs_confirmed(),
            psbt_bytes(
                &vin,
                &[150_000, 50_000],
                &[(PAY, 150_000), (&change, 49_859)],
                &[],
            ),
            true,
        ),
        (
            "bytes pay another address",
            vin.clone(),
            honest_in,
            outputs_confirmed(),
            psbt_bytes(
                &vin,
                &[150_000, 50_000],
                &[(FOREIGN, 150_000), (&change, 49_859)],
                &[],
            ),
            false,
        ),
        (
            "bytes hide a fee",
            vin.clone(),
            honest_in,
            outputs_confirmed(),
            psbt_bytes(
                &vin,
                &[150_000, 50_000],
                &[(PAY, 150_000), (&change, 39_859)],
                &[],
            ),
            false,
        ),
        (
            "bytes pay an output more",
            vin.clone(),
            honest_in,
            outputs_confirmed(),
            psbt_bytes(
                &vin,
                &[150_000, 50_000],
                &[(PAY, 150_000), (&change, 39_859), (FOREIGN, 10_000)],
                &[],
            ),
            false,
        ),
        (
            "bytes spend another output",
            vin.clone(),
            honest_in,
            outputs_confirmed(),
            psbt_bytes(
                &[vin[0].clone(), (txid(4), 2)],
                &[150_000, 50_000],
                &[(PAY, 150_000), (&change, 49_859)],
                &[],
            ),
            false,
        ),
        (
            "bytes without witness_utxo",
            vin.clone(),
            honest_in,
            outputs_confirmed(),
            psbt_bytes(&vin, &[], &[(PAY, 150_000), (&change, 49_859)], &[]),
            false,
        ),
        (
            "bytes' input amounts other than decodepsbt's",
            vin.clone(),
            honest_in,
            outputs_confirmed(),
            psbt_bytes(
                &vin,
                &[140_000, 60_000],
                &[(PAY, 150_000), (&change, 49_859)],
                &[],
            ),
            false,
        ),
        (
            "input amounts swapped, bytes and decodepsbt alike",
            vin.clone(),
            ["0.00050000", "0.00150000"],
            outputs_confirmed(),
            psbt_bytes(
                &vin,
                &[50_000, 150_000],
                &[(PAY, 150_000), (&change, 49_859)],
                &[],
            ),
            false,
        ),
        (
            "bytes ask for SIGHASH_NONE|ANYONECANPAY",
            vin.clone(),
            honest_in,
            outputs_confirmed(),
            with_sighash(
                &psbt_bytes(
                    &vin,
                    &[150_000, 50_000],
                    &[(PAY, 150_000), (&change, 49_859)],
                    &[],
                ),
                0x82,
            ),
            false,
        ),
        (
            "bytes ask for SIGHASH_ALL",
            vin.clone(),
            honest_in,
            outputs_confirmed(),
            with_sighash(
                &psbt_bytes(
                    &vin,
                    &[150_000, 50_000],
                    &[(PAY, 150_000), (&change, 49_859)],
                    &[],
                ),
                0x01,
            ),
            true,
        ),
        (
            "not bytes at all",
            vin.clone(),
            honest_in,
            outputs_confirmed(),
            b"psbt\xff\x00".to_vec(),
            false,
        ),
        (
            "non_witness_utxo, honest",
            bound.clone(),
            honest_in,
            confirmed_real.clone(),
            psbt_bytes(
                &bound,
                &[150_000, 50_000],
                &[(PAY, 150_000), (&change, 49_859)],
                &[Some(prev(150_000)), None],
            ),
            true,
        ),
        (
            "non_witness_utxo of another transaction",
            vin.clone(),
            honest_in,
            outputs_confirmed(),
            psbt_bytes(
                &vin,
                &[150_000, 50_000],
                &[(PAY, 150_000), (&change, 49_859)],
                &[Some(prev(150_000)), None],
            ),
            false,
        ),
        (
            "non_witness_utxo holds more than witness_utxo",
            vec![
                (prev(160_000).compute_txid().to_string(), 0),
                vin[1].clone(),
            ],
            honest_in,
            outputs_confirmed()
                .iter()
                .map(|o| o.replace(&txid(1), &prev(160_000).compute_txid().to_string()))
                .collect(),
            psbt_bytes(
                &[
                    (prev(160_000).compute_txid().to_string(), 0),
                    vin[1].clone(),
                ],
                &[150_000, 50_000],
                &[(PAY, 150_000), (&change, 49_859)],
                &[Some(prev(160_000)), None],
            ),
            false,
        ),
    ];
    for (case, dvin, inputs, listed, bytes, kept) in cases {
        let (mut s, b, m, mut node, sc) = send_ready();
        script_tip(&sc);
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        script_change(&sc, 0);
        script_unspent(&sc, &listed);
        script_funded_psbt(&sc, "0.00000141", 1, &bytes);
        script_decode_vin(&sc, &dvin, &honest_out, &inputs, "0.00000141", None);
        build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
        let v = view(&s, &b, &m, &node);
        assert_eq!(v.review.is_some(), kept, "{case}: {:?}", v.result);
        if !kept {
            assert_eq!(
                v.result,
                [refugium_view::variants::PSBT_CHECK_FAILED],
                "{case}"
            );
            assert_eq!(v.save_label, None, "{case}: nothing to save");
        }
    }
    // Send everything: the bytes pay elsewhere while decodepsbt shows Pay to.
    let (mut s, b, m, mut node, sc) = send_ready();
    assert!(!s.edit_amount(""));
    s.set_everything(true);
    script_tip(&sc);
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, false);
    script_unspent(&sc, &outputs_confirmed());
    script_funded_psbt(
        &sc,
        "0.00000141",
        -1,
        &psbt_bytes(&vin, &[150_000, 50_000], &[(FOREIGN, 199_859)], &[]),
    );
    script_decode(&sc, &[(PAY, "0.00199859")], &honest_in, "0.00000141");
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    let v = view(&s, &b, &m, &node);
    assert!(v.review.is_none(), "{:?}", v.result);
    assert_eq!(v.result, [refugium_view::variants::PSBT_CHECK_FAILED]);
}

// ---- SND-9 ---------------------------------------------------------------------------

#[test]
fn send_build_enabled() {
    let (mut s, b, m, mut node, _) = amounts_send();
    let gate = |s: &SendModel, node: &Node| s.build_gate(&b, &m, node);
    assert!(!gate(&s, &node).enabled, "no From");
    assert!(s.choose_from(&b, &m, &node, 0));
    assert!(!gate(&s, &node).enabled, "no Pay to");
    assert!(!s.edit_pay_to("  "));
    assert!(!gate(&s, &node).enabled, "Pay to only spaces");
    assert!(!s.edit_pay_to(MAINNET));
    assert!(!gate(&s, &node).enabled, "no Amount");
    assert!(!s.edit_amount("0.003"));
    assert!(!gate(&s, &node).enabled, "Amount past From's sum");
    assert!(!s.edit_amount("0.0015"));
    assert!(!gate(&s, &node).enabled, "no Fee rate");
    assert!(!s.edit_fee("0.5"));
    assert!(!gate(&s, &node).enabled, "Fee rate refused");
    assert!(!s.edit_fee("1.5"));
    let g = gate(&s, &node);
    assert!(
        g.enabled,
        "every field accepted, Pay to never checked: {:?}",
        g.reason
    );
    assert!(!s.edit_amount("x"));
    s.set_everything(true);
    assert!(
        gate(&s, &node).enabled,
        "Send everything in place of Amount"
    );
    s.set_everything(false);
    assert!(!s.edit_amount("0.0015"));

    // While another job runs: disabled with that job's line.
    // A Connect last: it clears the kept results (row E25).
    for kind in [
        JobKind::Check,
        JobKind::Run,
        JobKind::Mint,
        JobKind::BalanceRead,
        JobKind::ReceiveRead,
        JobKind::Connect,
    ] {
        let ticket = if kind == JobKind::Connect {
            node.begin_connect(&resolve).unwrap()
        } else {
            node.begin_job(kind).unwrap()
        };
        let g = gate(&s, &node);
        assert!(!g.enabled, "{kind:?}");
        assert_eq!(g.reason.as_deref(), Some(kind.line()), "{kind:?}");
        assert!(s.begin_build(&b, &m, &mut node).is_err(), "{kind:?}");
        node.abandon(ticket);
    }
}

#[test]
fn send_build_order() {
    // Change index 1 (index 0 used): its calls as a Receive read's.
    let (mut s, b, m, mut node, sc) = send_ready();
    let n = sc.events().len();
    script_tip(&sc);
    let go = sc.hold();
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, false);
    script_change(&sc, 1);
    script_unspent(&sc, &outputs_confirmed());
    script_built(
        &sc,
        "0.00000141",
        1,
        &[(PAY, "0.00150000"), (&addr(1, 1), "0.00049859")],
        &["0.00150000", "0.00050000"],
        "0.00000141",
    );
    let live = LiveBuild::start(
        &mut s,
        &b,
        &m,
        &mut node,
        &sc,
        Constructed::address(&addr(1, 1)),
    );
    live.wait_call(&sc, Method::ValidateAddress);
    let v = view(&s, &b, &m, &node);
    assert_eq!(v.building, Some(BUILDING));
    assert!(v.read_only, "fields read-only meanwhile");
    assert!(!v.build.enabled);
    assert_eq!(v.build.reason.as_deref(), Some(BUILD_LINE));
    assert!(!s.edit_amount("0.001"), "an edit meanwhile changes nothing");
    assert_eq!(view(&s, &b, &m, &node).amount.text, "0.0015");
    live.finish(go, &mut s, &mut node);
    assert_eq!(
        calls_after(&sc, n),
        vec![
            Method::GetBlockchainInfo,
            Method::ValidateAddress,
            Method::GetAddressInfo,
            Method::DeriveAddresses,
            Method::GetReceivedByAddress,
            Method::DeriveAddresses,
            Method::GetReceivedByAddress,
            Method::ListUnspent,
            Method::WalletCreateFundedPsbt,
            Method::DecodePsbt,
        ],
        "one tip read, then the order of §12.3 Build"
    );
    let derive: Vec<Vec<Value>> = calls_with(&sc, n)
        .into_iter()
        .filter(|(_, m, _)| *m == Method::DeriveAddresses)
        .map(|(_, _, p)| p)
        .collect();
    assert_eq!(
        derive,
        vec![
            vec![json!(d(1)), json!([0, 0])],
            vec![json!(d(1)), json!([1, 1])]
        ],
        "member (0, 0)'s change descriptor"
    );
    let unspent: Vec<(Option<String>, Vec<Value>)> = calls_with(&sc, n)
        .into_iter()
        .filter(|(_, m, _)| *m == Method::ListUnspent)
        .map(|(w, _, p)| (w, p))
        .collect();
    assert_eq!(unspent, vec![(Some(N.to_owned()), vec![json!(1)])]);
    let v = view(&s, &b, &m, &node);
    assert_eq!(v.building, None);
    assert!(!v.read_only);
    assert!(v.review.is_some(), "{:?}", v.result);
}

#[test]
fn send_fields_after_error() {
    let case = |name: &str, script: &dyn Fn(&ScriptedCore), want: Option<&str>| {
        let (mut s, b, m, mut node, sc) = send_ready();
        script(&sc);
        build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
        let v = view(&s, &b, &m, &node);
        assert!(!v.read_only, "{name}: the fields editable");
        assert!(
            v.build.enabled,
            "{name}: Build PSBT enabled: {:?}",
            v.build.reason
        );
        assert!(v.review.is_none(), "{name}");
        if let Some(w) = want {
            assert_eq!(v.result, vec![w.to_owned()], "{name}");
        }
        assert_eq!(node.state(), &NodeState::Synced, "{name}");
        assert!(!s.edit_amount("0.001"), "{name}");
        assert_eq!(view(&s, &b, &m, &node).amount.text, "0.001", "{name}");
    };
    case(
        "R9",
        &|sc| {
            script_tip(sc);
            script_validate(sc, PAY, true);
            script_addressinfo(sc, PAY, false);
            script_change(sc, 0);
            script_unspent(sc, &outputs_confirmed());
            sc.fail(
                Method::WalletCreateFundedPsbt,
                rpc(-4, "Insufficient funds"),
            );
        },
        Some(&not_built("Insufficient funds")),
    );
    case(
        "R10",
        &|sc| {
            script_tip(sc);
            script_validate(sc, PAY, true);
            script_addressinfo(sc, PAY, false);
            script_change(sc, 0);
            sc.fail(Method::ListUnspent, rpc(-8, "Invalid parameter"));
        },
        Some("Bitcoin Core answered listunspent with an error: -8 Invalid parameter."),
    );
    case(
        "R14 (check 7)",
        &|sc| {
            sc.reply(
                Method::GetBlockchainInfo,
                chain_info("signet", TIP_HEIGHT, TIP_HEIGHT, NOW - 3 * 3600, TIP_TIME),
            );
        },
        Some(
            "Your node's newest block is more than 2 hours old. Check its connection to peers, \
             then press Build PSBT.",
        ),
    );
}

#[test]
fn send_build_sum_changed() {
    let (mut s, b, m, mut node, sc) = send_ready();
    let n = sc.events().len();
    script_tip(&sc);
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, false);
    script_change(&sc, 0);
    // Member (0, 0)'s confirmed outputs now sum to 100,000 sat.
    script_unspent(
        &sc,
        &[
            send_support::out(5, 0, "0.00100000", 4, &[&d(0)]),
            send_support::out(4, 2, "0.00300000", 2, &[&d(2)]),
        ],
    );
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    assert_eq!(
        calls_after(&sc, n).last(),
        Some(&Method::ListUnspent),
        "Build ends before walletcreatefundedpsbt"
    );
    let v = view(&s, &b, &m, &node);
    assert_eq!(
        v.amount.refusal.as_deref(),
        Some(
            "Amount: digits with \".\" as the decimal point, more than 0, at most 0.00100000 \
             sBTC, with at most 8 decimals."
        )
    );
    assert!(v.review.is_none());
    assert!(v.build.enabled);
}

// ---- SND-10 --------------------------------------------------------------------------

#[test]
fn send_change_address() {
    // (a) The real `api::address`, recorded: Receive's item 3 on the change
    // chain, `change` true, at Build's tip (324,701), not the session tip
    // (324,700, the Check's).
    {
        let (mut s, b, m, mut node, sc) = send_ready();
        assert_eq!(node.session_tip().map(|t| t.blocks), Some(TIP_HEIGHT));
        let n = sc.events().len();
        sc.reply(
            Method::GetBlockchainInfo,
            tip_reply(TIP_HEIGHT + 1, TIP_TIME),
        );
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        script_change(&sc, 0);
        script_unspent(&sc, &outputs_confirmed());
        script_built(
            &sc,
            "0.00000141",
            1,
            &[(PAY, "0.00150000"), (&addr(1, 0), "0.00049859")],
            &["0.00150000", "0.00050000"],
            "0.00000141",
        );
        let rec = Recording::default();
        build(&mut s, &b, &m, &mut node, &sc, &rec).unwrap();
        assert_eq!(rec.count(), 1);
        let r = &rec.0.lock().unwrap()[0];
        assert_eq!(r.card, vec![CARD.to_owned()]);
        assert_eq!((r.epoch, r.slot, r.shape, r.index), (0, 0, None, 0));
        assert!(r.change, "change true");
        assert_eq!(
            (r.height, r.time, r.accept_tip),
            (TIP_HEIGHT as u32 + 1, TIP_TIME as u32, false),
            "Build's tip"
        );
        assert_eq!(r.keys, vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")]);
        assert_eq!(r.keys_file, None);
        assert!(r.seeds_empty);
        // SP-10: the guards are min_lead 180 and no accepted deadline (the epoch is d(k) = 0).
        assert_eq!((r.min_lead, r.accept_deadline), (180, false));
        assert!(!r.accept_tie_mismatch && !r.accept_unconfirmed_seeds);
        assert_eq!(
            r.seat_checks,
            vec![
                mr_codec::seatcheck::parse(SC0).unwrap(),
                mr_codec::seatcheck::parse(SC1).unwrap()
            ]
        );
        assert_eq!(r.min_deposit, None);
        assert!(!r.compromised);
        assert!(r.chain.is_empty());
        assert_eq!(r.kits_updated, None);
        assert_eq!(r.network, mr_codec::api::Network::Signet);
        assert_eq!(
            calls_after(&sc, n)
                .iter()
                .filter(|c| **c == Method::GetBlockchainInfo)
                .count(),
            1,
            "no second tip read"
        );
        let (_, p) = funded_call(&sc);
        assert_eq!(p["options"]["changeAddress"], json!(addr(1, 0)));
        assert!(view(&s, &b, &m, &node).review.is_some());
    }
    // (b) Addresses disagree: Send stops with that state.
    {
        let (mut s, b, m, mut node, sc) = send_ready();
        let n = sc.events().len();
        script_tip(&sc);
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        script_change(&sc, 0);
        build(
            &mut s,
            &b,
            &m,
            &mut node,
            &sc,
            &Constructed::address("tb1qnotcore"),
        )
        .unwrap();
        assert_eq!(
            calls_after(&sc, n).last(),
            Some(&Method::GetReceivedByAddress)
        );
        let v = view(&s, &b, &m, &node);
        assert_eq!(v.result, vec![disagree_rh(0)]);
        assert!(v.review.is_none());
    }
    // (c) mr refuses (code 1): §4.1.1's state and its panel.
    {
        let (mut s, b, m, mut node, sc) = send_ready();
        let n = sc.events().len();
        script_tip(&sc);
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        script_change(&sc, 0);
        build(
            &mut s,
            &b,
            &m,
            &mut node,
            &sc,
            &Constructed::failing(1, "seat @0: refused"),
        )
        .unwrap();
        assert_eq!(
            calls_after(&sc, n).last(),
            Some(&Method::GetReceivedByAddress)
        );
        let v = view(&s, &b, &m, &node);
        let shown = v.shown.expect("mr's panel");
        assert!(
            shown
                .panel()
                .lines()
                .iter()
                .any(|l| l.text == "mr: seat @0: refused"),
            "{:?}",
            shown.panel().lines()
        );
        assert!(v.review.is_none());
    }
    // (d) PMD-7b: no member (0, 0) receive descriptor: No member (0, 0),
    // and no walletcreatefundedpsbt.
    {
        let descs = vec![
            wd(&member(1, ANY), "wsh(pk(A01))#aaaaaaac", false),
            wd("", "wsh(pk(A01c))#aaaaaaad", true),
        ];
        let (mut s, b, m, mut node, sc) = watching_set(
            descs,
            &[send_support::out(
                1,
                0,
                "0.00200000",
                1,
                &["wsh(pk(A01))#aaaaaaac"],
            )],
        );
        assert!(s.choose_from(&b, &m, &node, 0));
        assert!(!s.edit_pay_to(PAY));
        assert!(!s.edit_amount("0.0015"));
        assert!(!s.edit_fee("1.5"));
        let n = sc.events().len();
        script_tip(&sc);
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        let api = change_api();
        build(&mut s, &b, &m, &mut node, &sc, &api).unwrap();
        assert_eq!(
            calls_after(&sc, n),
            vec![
                Method::GetBlockchainInfo,
                Method::ValidateAddress,
                Method::GetAddressInfo
            ],
            "stopped at the change step"
        );
        assert_eq!(*api.calls.lock().unwrap(), 0, "no api::address call");
        // T-RH-06, naming wallet (k, c) (SP-10).
        assert_eq!(
            view(&s, &b, &m, &node).result,
            vec![
                "mr listed no receive descriptor for Owner and heir or emergency key, Origin. \
                 This version cannot hand out an address for it."
                    .to_owned()
            ]
        );
    }
}

/// A label of member (0, `i`) of shape `k` (display id `id`), any time.
fn shape_member(k: usize, i: u32, id: &str) -> String {
    format!(
        "member (0, {i}) [card 0af3092e]: chain {}, change chain {}; {ANY}; shape {k} (id {id})",
        2 * i,
        2 * i + 1
    )
}

/// The `deriveaddresses` calls' descriptors, in order.
fn derived(sc: &ScriptedCore) -> Vec<Value> {
    sc.events()
        .into_iter()
        .filter_map(|e| match e {
            Event::Call {
                method: Method::DeriveAddresses,
                params,
                ..
            } => params.first().cloned(),
            _ => None,
        })
        .collect()
}

/// FIX_xr_send_change_refuge: on a card with two shapes, change goes to the
/// change chain of member (0, 0) of the From member's own shape, and the
/// change step's `api::address` is given that shape (`None` for shape 0).
#[test]
fn send_change_stays_in_its_refuge() {
    let descs = vec![
        wd(
            &shape_member(0, 0, "41a87051"),
            "wsh(pk(A00))#aaaaaaaa",
            false,
        ),
        wd("", "wsh(pk(A00c))#aaaaaaab", true),
        wd(
            &shape_member(0, 1, "41a87051"),
            "wsh(pk(A01))#aaaaaaac",
            false,
        ),
        wd("", "wsh(pk(A01c))#aaaaaaad", true),
        wd(
            &shape_member(1, 0, "beea34e2"),
            "wsh(pk(B00))#aaaaaaae",
            false,
        ),
        wd("", "wsh(pk(B00c))#aaaaaaaf", true),
        wd(
            &shape_member(1, 1, "beea34e2"),
            "wsh(pk(B01))#aaaaaaag",
            false,
        ),
        wd("", "wsh(pk(B01c))#aaaaaaah", true),
    ];
    let outputs = [
        send_support::out(1, 0, "0.00200000", 1, &["wsh(pk(A01))#aaaaaaac"]),
        send_support::out(2, 0, "0.00200000", 1, &["wsh(pk(B00))#aaaaaaae"]),
        send_support::out(3, 0, "0.00200000", 1, &["wsh(pk(B01))#aaaaaaag"]),
    ];
    for (i, from, change, shape) in [
        (
            0,
            shape_member(0, 1, "41a87051"),
            "wsh(pk(A00c))#aaaaaaab",
            None,
        ),
        (
            1,
            shape_member(1, 0, "beea34e2"),
            "wsh(pk(B00c))#aaaaaaaf",
            Some(1),
        ),
        (
            2,
            shape_member(1, 1, "beea34e2"),
            "wsh(pk(B00c))#aaaaaaaf",
            Some(1),
        ),
    ] {
        let (mut s, b, m, mut node, sc) = watching_set(descs.clone(), &outputs);
        assert_eq!(view(&s, &b, &m, &node).from[i].label, from, "From {i}");
        assert!(s.choose_from(&b, &m, &node, i));
        assert!(!s.edit_pay_to(PAY));
        assert!(!s.edit_amount("0.0015"));
        assert!(!s.edit_fee("1.5"));
        script_tip(&sc);
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        script_change(&sc, 0);
        let rec = Recording::default();
        build(&mut s, &b, &m, &mut node, &sc, &rec).unwrap();
        assert_eq!(
            derived(&sc),
            vec![json!(change)],
            "From {from}: the change chain of member (0, 0) of its own shape"
        );
        assert_eq!(rec.count(), 1, "From {from}");
        assert_eq!(
            rec.0.lock().unwrap()[0].shape,
            shape,
            "From {from}: api::address given its shape"
        );
    }
}

/// FIX_xr_send_change_refuge: a From member whose label has no `shape k
/// (id ...)` part gives no change descriptor: Build stops at the change step
/// with the state No member (0, 0), and no `api::address` call.
#[test]
fn send_change_no_shape_part() {
    let bare = |i: u32| {
        format!(
            "member (0, {i}) [card 0af3092e]: chain {}, change chain {}; {ANY}",
            2 * i,
            2 * i + 1
        )
    };
    for (case, label00) in [
        ("member (0, 0) with its shape part", member(0, ANY)),
        ("member (0, 0) without one", bare(0)),
    ] {
        let descs = vec![
            wd(&label00, "wsh(pk(A00))#aaaaaaaa", false),
            wd("", "wsh(pk(A00c))#aaaaaaab", true),
            wd(&bare(1), "wsh(pk(A01))#aaaaaaac", false),
            wd("", "wsh(pk(A01c))#aaaaaaad", true),
        ];
        let (mut s, b, m, mut node, sc) = watching_set(
            descs,
            &[send_support::out(
                1,
                0,
                "0.00200000",
                1,
                &["wsh(pk(A01))#aaaaaaac"],
            )],
        );
        assert_eq!(view(&s, &b, &m, &node).from[0].label, bare(1), "{case}");
        assert!(s.choose_from(&b, &m, &node, 0), "{case}");
        assert!(!s.edit_pay_to(PAY));
        assert!(!s.edit_amount("0.0015"));
        assert!(!s.edit_fee("1.5"));
        let n = sc.events().len();
        script_tip(&sc);
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        let api = change_api();
        build(&mut s, &b, &m, &mut node, &sc, &api).unwrap();
        assert_eq!(
            calls_after(&sc, n),
            vec![
                Method::GetBlockchainInfo,
                Method::ValidateAddress,
                Method::GetAddressInfo
            ],
            "{case}: stopped at the change step"
        );
        assert_eq!(
            *api.calls.lock().unwrap(),
            0,
            "{case}: no api::address call"
        );
        assert_eq!(
            view(&s, &b, &m, &node).result,
            vec![
                "mr listed no receive descriptor for Origin. This version cannot hand out an address for it."
                    .to_owned()
            ],
            "{case}"
        );
    }
}

// ---- SND-11 --------------------------------------------------------------------------

#[test]
fn send_call_arguments() {
    let (mut s, b, m, mut node, sc) = send_ready();
    script_build(&sc);
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    let (wallet, p) = funded_call(&sc);
    assert_eq!(wallet.as_deref(), Some(N), "on wallet N");
    let want = json!({
        "inputs": [
            { "txid": send_support::txid(1), "vout": 0 },
            { "txid": send_support::txid(2), "vout": 1 },
        ],
        "outputs": [{ PAY: "0.00150000" }],
        "locktime": 0,
        "options": {
            "add_inputs": false,
            "changeAddress": addr(1, 0),
            "fee_rate": "1.500",
            "replaceable": true,
        },
        "bip32derivs": true,
    });
    assert_eq!(Value::Object(p), want, "named arguments exactly");
}

// ---- SND-12 --------------------------------------------------------------------------

#[test]
fn send_not_built() {
    let message = "The preselected coins total amount does not cover the transaction target. \
Please allow other inputs to be automatically selected or include more coins manually";
    let (mut s, b, m, mut node, sc) = send_ready();
    let n = sc.events().len();
    script_tip(&sc);
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, false);
    script_change(&sc, 0);
    script_unspent(&sc, &outputs_confirmed());
    sc.fail(Method::WalletCreateFundedPsbt, rpc(-4, message));
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    assert_eq!(
        calls_after(&sc, n).last(),
        Some(&Method::WalletCreateFundedPsbt)
    );
    let v = view(&s, &b, &m, &node);
    assert_eq!(v.result, vec![format!("Bitcoin Core refused: {message}")]);
    assert!(v.build.enabled, "Build PSBT enabled again");
    // §12.3 Build: "after a refusal or error the fields are editable again".
    assert!(!v.read_only, "the fields editable again");
    assert_eq!(v.building, None);
    assert!(v.review.is_none() && v.save_label.is_none());
}

// ---- SND-13 --------------------------------------------------------------------------

#[test]
fn send_review() {
    let (s, b, m, node, _) = built();
    let v = view(&s, &b, &m, &node);
    let r = v.review.unwrap();
    let outs: Vec<(String, u64, bool)> = r
        .outputs
        .iter()
        .map(|o| (o.address.clone(), o.sats, o.change))
        .collect();
    assert_eq!(
        outs,
        vec![(PAY.to_owned(), 150_000, false), (addr(1, 0), 49_859, true)]
    );
    assert_eq!(r.fee, 141, "the result's fee");
    assert_eq!(
        (r.inputs, r.inputs_sum),
        (2, 200_000),
        "the inputs' count and sum"
    );
    assert_eq!(r.fee_warning, None);
    assert_eq!(r.not_signed, not_signed("Owner"));
    assert!(
        r.lines
            .iter()
            .any(|l| l.contains(CHANGE_MARK) && l.contains(&addr(1, 0))),
        "{:?}",
        r.lines
    );
    assert!(
        !r.lines
            .iter()
            .any(|l| l.contains(PAY) && l.contains(CHANGE_MARK))
    );
    assert_eq!(v.save_label, Some(SAVE_LABEL));

    // No change output (`changepos` -1): nothing marked.
    let (mut s, b, m, mut node, sc) = send_ready();
    script_tip(&sc);
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, false);
    script_change(&sc, 0);
    script_unspent(&sc, &outputs_confirmed());
    script_built(
        &sc,
        "0.00050000",
        -1,
        &[(PAY, "0.00150000")],
        &["0.00150000", "0.00050000"],
        "0.00050000",
    );
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    let r = view(&s, &b, &m, &node).review.unwrap();
    assert_eq!(r.outputs.len(), 1);
    assert!(!r.outputs[0].change);
    assert!(!r.lines.iter().any(|l| l.contains(CHANGE_MARK)));

    // Two parts that spend at any time: joined by " or ".
    let paths = "@0 any time; @1 any time";
    let descs = vec![
        wd(&member(0, paths), "wsh(pk(A00))#aaaaaaaa", false),
        wd("", "wsh(pk(A00c))#aaaaaaab", true),
    ];
    let (mut s, b, m, mut node, sc) = watching_set(
        descs,
        &[send_support::out(
            1,
            0,
            "0.00200000",
            1,
            &["wsh(pk(A00))#aaaaaaaa"],
        )],
    );
    assert!(s.choose_from(&b, &m, &node, 0));
    assert!(!s.edit_pay_to(PAY));
    assert!(!s.edit_amount("0.0015"));
    assert!(!s.edit_fee("1.5"));
    script_tip(&sc);
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, false);
    sc.reply(
        Method::DeriveAddresses,
        json!(["tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu"]),
    );
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    script_unspent(
        &sc,
        &[send_support::out(
            1,
            0,
            "0.00200000",
            1,
            &["wsh(pk(A00))#aaaaaaaa"],
        )],
    );
    script_built(
        &sc,
        "0.00000141",
        1,
        &[
            (PAY, "0.00150000"),
            (
                "tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu",
                "0.00049859",
            ),
        ],
        &["0.00200000"],
        "0.00000141",
    );
    build(
        &mut s,
        &b,
        &m,
        &mut node,
        &sc,
        &Constructed::address("tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu"),
    )
    .unwrap();
    let v = view(&s, &b, &m, &node);
    let r = v.review.unwrap_or_else(|| panic!("{:?}", v.result));
    assert_eq!(r.not_signed, not_signed("Owner or Heir or emergency key"));
    // The same wallet's own plain line uses these role words (canvas Q19).
    assert_eq!(
        v.from[0].plain.as_deref(),
        Some("Owner: any time · Heir or emergency key: any time")
    );
}

// ---- send-actual-fee-rate (architect-send-actual-fee-rate, Brian 2026-11-20) -----------

const RATE_OR_D: &str = "wsh(or_d(pk([9a6a2580/270028h/1h/0h/1/0]033919738faf405d3dd9906ede0a0b13942aa5e6ba1ce9906a5dd4b4cc08b24d98),and_v(v:pkh([5d388376/270028h/1h/1h/1/0]037aaef61941a909ec503895dcfd334918ae62138361f3224d328348c0bc06de18),after(1260000))))#shklljz2";
const RATE_OR_I: &str = "wsh(or_i(multi(2,038f7b26a68bdc08f7f57f085c0eb715438b0b2ef1a6146f883d4d7fe33ad3801a,03700c4c1d8eb7bb4d654787155e15ecd3cc248c35bb0fa350fb41877047803185),and_v(v:pkh(0372dd611f40b3e4b7686e155d7010011dc8faba51a0898e841a6bc237664d54c3),older(26280))))#565tstrk";
const RATE_OR_D_PKH: &str = "wsh(or_d(pk(038f7b26a68bdc08f7f57f085c0eb715438b0b2ef1a6146f883d4d7fe33ad3801a),pkh(03700c4c1d8eb7bb4d654787155e15ecd3cc248c35bb0fa350fb41877047803185)))";

/// A Build of member (0, 0) whose one output carries `desc` and whose `decodepsbt` reports
/// `weight` as `tx.weight`; the Review's fee line. The Review reads the weight from the PSBT
/// bytes, not `weight` (cx1205 rwb-3b); the fixture bytes (1 input, a P2WPKH Pay to and a P2WSH
/// change) weigh 500 WU.
fn rate_fee_line(
    paths: &str,
    desc: Option<&str>,
    weight: Option<u64>,
    fee: &str,
    typed: &str,
) -> String {
    rate_fee_line_for_script(paths, desc, weight, fee, typed, true)
}

#[test]
fn review_hides_rate_for_another_coin_script() {
    let wrong = rate_fee_line_for_script(
        "@0 any time",
        Some(RATE_OR_D),
        Some(500),
        "0.00000364",
        "2",
        false,
    );
    let unavailable = rate_fee_line("@0 any time", None, Some(500), "0.00000364", "2");
    assert_eq!(wrong, "Fee: 0.00000364 sBTC");
    assert_eq!(wrong, unavailable);
}

fn rate_fee_line_for_script(
    paths: &str,
    desc: Option<&str>,
    weight: Option<u64>,
    fee: &str,
    typed: &str,
    matches_coin: bool,
) -> String {
    let parent = "wsh(pk(A00))#aaaaaaaa";
    let descs = vec![
        wd(&member(0, paths), parent, false),
        wd("", "wsh(pk(A00c))#aaaaaaab", true),
    ];
    use miniscript::{DefiniteDescriptorKey, Descriptor, bitcoin::Psbt};
    let script = desc
        .filter(|_| matches_coin)
        .and_then(|d| d.parse::<Descriptor<DefiniteDescriptorKey>>().ok())
        .map(|d| d.script_pubkey())
        .unwrap_or_else(coin_script);
    let outs = [
        send_support::out_desc(1, 0, "0.00200000", 1, &[parent], desc)
            .replace(&coin_script().to_hex_string(), &script.to_hex_string()),
    ];
    let (mut s, b, m, mut node, sc) = watching_set(descs, &outs);
    assert!(s.choose_from(&b, &m, &node, 0));
    assert!(!s.edit_pay_to(PAY));
    assert!(!s.edit_amount("0.0015"));
    assert!(!s.edit_fee(typed));
    script_tip(&sc);
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, false);
    sc.reply(
        Method::DeriveAddresses,
        json!(["tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu"]),
    );
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    script_unspent(&sc, &outs);
    // The change is what is left after Amount and `fee`, as Core makes it (the values balance).
    let (whole, frac) = fee.split_once('.').unwrap();
    let fee_sats = whole.parse::<u64>().unwrap() * 100_000_000 + frac.parse::<u64>().unwrap();
    let change = format!("0.{:08}", 50_000 - fee_sats);
    let outputs = [
        (PAY, "0.00150000"),
        (
            "tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu",
            change.as_str(),
        ),
    ];
    let inputs = ["0.00200000"];
    let mut p = Psbt::deserialize(&fixture_psbt(&outputs, &inputs)).unwrap();
    p.inputs[0].witness_utxo.as_mut().unwrap().script_pubkey = script;
    script_funded_psbt(&sc, fee, 1, &p.serialize());
    script_decode_weight(&sc, &outputs, &inputs, fee, weight);
    build(
        &mut s,
        &b,
        &m,
        &mut node,
        &sc,
        &Constructed::address("tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu"),
    )
    .unwrap();
    let v = view(&s, &b, &m, &node);
    let r = v.review.unwrap_or_else(|| panic!("{:?}", v.result));
    r.lines
        .iter()
        .find(|l| l.starts_with("Fee: "))
        .cloned()
        .unwrap()
}

/// R1: Core sizes for the largest path; the any-time path signs smaller, so the paid rate is
/// above the typed one and Review says so.
#[test]
fn review_fee_line_paid_rate_above_typed() {
    assert_eq!(
        rate_fee_line("@0 any time", Some(RATE_OR_D), Some(500), "0.00000340", "2"),
        "Fee: 0.00000340 sBTC (2.098 sat/vB)"
    );
}

/// R2: the any-time path is the largest, so the typed rate is the paid rate.
#[test]
fn review_fee_line_rate_is_typed_when_any_time_is_largest() {
    assert_eq!(
        rate_fee_line("@0 any time", Some(RATE_OR_I), Some(500), "0.00000378", "2"),
        "Fee: 0.00000378 sBTC (2.000 sat/vB)"
    );
}

/// R3: two any-time parts and a rate above the typed one: the range form.
#[test]
fn review_fee_line_range_two_any_time_parts() {
    assert_eq!(
        rate_fee_line(
            "@0 any time; @1 any time",
            Some(RATE_OR_D_PKH),
            Some(500),
            "0.00000338",
            "2"
        ),
        "Fee: 0.00000338 sBTC (2.000 to 2.112 sat/vB, by the path that signs)"
    );
}

/// R6 (review s2): an input without a readable `desc`, or a desc with no any-time path: no rate
/// is shown, though the other inputs of the fixture are complete. (A missing `tx.weight` no
/// longer counts: the weight comes from the PSBT bytes, cx1205 rwb-3b.)
#[test]
fn review_fee_line_omits_rate_when_not_computable() {
    let no_rate = "Fee: 0.00000364 sBTC";
    assert_eq!(
        rate_fee_line("@0 any time", None, Some(500), "0.00000364", "2"),
        no_rate,
        "no desc"
    );
    assert_eq!(
        rate_fee_line(
            "@0 any time",
            Some(
                "wsh(and_v(v:pk(038f7b26a68bdc08f7f57f085c0eb715438b0b2ef1a6146f883d4d7fe33ad3801a),after(1260000)))"
            ),
            Some(500),
            "0.00000364",
            "2"
        ),
        no_rate,
        "no any-time path"
    );
}

#[test]
fn send_review_fee_warning() {
    let review = |fee: &str| {
        let (mut s, b, m, mut node, sc) = send_ready();
        script_tip(&sc);
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        script_change(&sc, 0);
        script_unspent(&sc, &outputs_confirmed());
        let change = 50_000 - send::parse_amount(fee).unwrap();
        script_built(
            &sc,
            fee,
            1,
            &[
                (PAY, "0.00150000"),
                (&addr(1, 0), &send::amount_string(change)),
            ],
            &["0.00150000", "0.00050000"],
            fee,
        );
        build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
        view(&s, &b, &m, &node).review.unwrap()
    };
    // A tenth of 150,000 sat is 15,000.
    let r = review("0.00015001");
    assert_eq!(r.fee_warning, Some(FEE_WARNING), "more than a tenth");
    assert!(r.lines.iter().any(|l| l == FEE_WARNING));
    let r = review("0.00015000");
    assert_eq!(r.fee_warning, None, "exactly a tenth");
}

#[test]
fn send_change_drops_psbt() {
    type Change = fn(&mut SendModel, &BalanceModel, &RestoreModel, &Node);
    let changes: [(&str, Change); 6] = [
        ("From", |s, b, m, n| assert!(s.choose_from(b, m, n, 1))),
        ("Pay to", |s, _, _, _| assert!(!s.edit_pay_to(MAINNET))),
        ("Pay to, back", |s, _, _, _| {
            assert!(!s.edit_pay_to(&format!("{PAY}x")));
            assert!(!s.edit_pay_to(PAY));
        }),
        ("Amount", |s, _, _, _| assert!(!s.edit_amount("0.0014"))),
        ("Send everything", |s, _, _, _| s.set_everything(true)),
        ("Fee rate", |s, _, _, _| assert!(!s.edit_fee("2"))),
    ];
    for (name, change) in changes {
        let (mut s, b, m, node, _) = built();
        assert!(s.psbt(&b, &m, &node).is_some());
        change(&mut s, &b, &m, &node);
        let v = view(&s, &b, &m, &node);
        assert!(v.review.is_none(), "{name}: the Review removed");
        assert!(v.save_label.is_none(), "{name}: no Save without its Review");
        assert!(s.psbt(&b, &m, &node).is_none(), "{name}: the PSBT dropped");
        assert!(v.build.enabled, "{name}: Build enabled again");
        let dir = tmp(&format!("drops-{}", name.replace([' ', ','], "-")));
        let path = dir.join("unsigned.psbt");
        assert_eq!(
            s.save(&b, &m, &node, &path, false),
            SaveResult::NothingToSave,
            "{name}"
        );
        assert!(!path.exists(), "{name}");
    }
}

// ---- SND-14 --------------------------------------------------------------------------

fn tmp(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("refugium-view-send")
        .join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn send_save_binary() {
    let (mut s, b, m, node, _) = built();
    let home = tmp("home");
    assert_eq!(
        s.save_dialog_path(&home),
        home.join("unsigned.psbt"),
        "the default name in the home directory"
    );
    let path = home.join("unsigned.psbt");
    assert_eq!(s.save(&b, &m, &node, &path, false), SaveResult::Saved);
    assert_eq!(std::fs::read(&path).unwrap(), built_psbt(), "BIP 174 bytes");
    let shown = path.display().to_string();
    assert_eq!(
        view(&s, &b, &m, &node).saved,
        vec![saved_to(&shown), SAME_COINS.to_owned()]
    );
    assert_eq!(
        view(&s, &b, &m, &node).footer,
        Some("The PSBT is saved. Nothing moves until it is signed and sent."),
        "canvas Q11: the saved footer"
    );

    // A file there: asked before replacing; nothing written until Replace.
    let other = home.join("other.psbt");
    std::fs::write(&other, b"keep").unwrap();
    assert_eq!(s.save(&b, &m, &node, &other, false), SaveResult::AskReplace);
    assert_eq!(
        std::fs::read(&other).unwrap(),
        b"keep",
        "Go back writes nothing"
    );
    assert_eq!(s.save(&b, &m, &node, &other, true), SaveResult::Saved);
    assert_eq!(std::fs::read(&other).unwrap(), built_psbt());
    #[cfg(unix)]
    mode600(&other);
    #[cfg(unix)]
    mode600(&path);
    assert_eq!(
        view(&s, &b, &m, &node).saved,
        vec![
            saved_to(&other.display().to_string()),
            SAME_COINS.to_owned()
        ]
    );
}

// ---- JS-12, E18 -----------------------------------------------------------------------

#[test]
fn send_node_not_reachable_drops_unsaved() {
    let failures = [
        ("R1", Failure::Http { status: 401 }),
        ("R4", Failure::NoReply),
        ("R12", Failure::CookieMissing),
        ("R13", Failure::CookieChanged),
    ];
    for how in ["(a) Build PSBT again", "(b) Balance's Refresh"] {
        for (row, failure) in &failures {
            let case = format!("{how}, {row}");
            let (mut s, mut b, mut m, mut node, sc) = built();
            assert!(s.psbt(&b, &m, &node).is_some(), "{case}");
            if how.starts_with("(a)") {
                assert!(s.build_gate(&b, &m, &node).enabled, "{case}: Build enabled");
                let go = sc.hold();
                sc.fail(Method::GetBlockchainInfo, failure.clone());
                let live = LiveBuild::start(&mut s, &b, &m, &mut node, &sc, change_api());
                live.wait_call(&sc, Method::GetBlockchainInfo);
                let v = view(&s, &b, &m, &node);
                assert!(
                    v.review.is_some(),
                    "{case}: the Review stays while that Build runs"
                );
                assert_eq!(v.building, Some(BUILDING), "{case}");
                live.finish(go, &mut s, &mut node);
            } else {
                sc.fail(Method::GetBlockchainInfo, failure.clone());
                read(&mut b, &m, &mut node, &sc).unwrap();
            }
            sc.clear();
            assert_eq!(node.state().name(), "Node not reachable", "{case}");
            assert_disabled(&s, &b, &m, &node, &case);
            let v = view(&s, &b, &m, &node);
            let text = node.state().text().unwrap();
            assert_eq!(v.lines, vec![text], "{case}: Node not reachable's text");
            assert_eq!(v.pay_to.text, PAY, "{case}: fields kept");
            assert_eq!(v.amount.text, "0.0015", "{case}");
            assert_eq!(v.fee.text, "1.5", "{case}");
            assert!(s.psbt(&b, &m, &node).is_none(), "{case}: no PSBT held");

            // Retry gives Synced: the check-again text until Check and
            // "Watch this Refugium" reach Watching again, with no rescan: row
            // E18 left "scanned" (rescan ruling 2026-10-21, item 5b).
            reconnect(&mut node);
            assert_eq!(
                view(&s, &b, &m, &node).lines,
                owned(&[CHECK_AGAIN]),
                "{case}"
            );
            check_fast(&mut m, &mut node, &sc);
            assert_eq!(
                view(&s, &b, &m, &node).lines,
                owned(&[CHECK_AGAIN]),
                "{case}"
            );
            script_watching_run(&sc);
            watch(&mut m, &mut node, &sc);
            assert!(
                !sc.calls().contains(&Method::RescanBlockchain),
                "{case}: no rescan"
            );
            sc.clear();
            script_read_send(&sc);
            read(&mut b, &m, &mut node, &sc).unwrap();
            sc.clear();
            let v = view(&s, &b, &m, &node);
            assert!(v.gate.enabled, "{case}: Send enabled again");
            assert_eq!(v.chosen, Some(0), "{case}: From kept");
            assert_eq!(v.pay_to.text, PAY, "{case}");
            assert!(v.review.is_none(), "{case}: the PSBT was dropped");
            assert!(v.save_label.is_none(), "{case}");
            assert!(s.psbt(&b, &m, &node).is_none(), "{case}");
        }
    }
}

// ---- JS-8, JS-10, JS-14 ---------------------------------------------------------------

#[test]
fn send_one_member_per_psbt() {
    for (from, want) in [(0, vec![(1, 0), (2, 1)]), (1, vec![(4, 2)])] {
        let (mut s, b, m, mut node, sc) = amounts_send();
        assert!(s.choose_from(&b, &m, &node, from));
        assert!(!s.edit_pay_to(PAY));
        assert!(!s.edit_amount("0.0015"));
        assert!(!s.edit_fee("1.5"));
        script_build(&sc);
        build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
        let (_, p) = funded_call(&sc);
        let inputs: Vec<Value> = want
            .iter()
            .map(|(t, v)| json!({ "txid": send_support::txid(*t), "vout": v }))
            .collect();
        assert_eq!(
            p["inputs"],
            Value::Array(inputs),
            "From {from}'s outputs only"
        );
        assert_eq!(
            p["options"]["changeAddress"],
            json!(addr(1, 0)),
            "change on member (0, 0)'s change chain"
        );
    }
}

#[test]
fn send_not_signed_documentation() {
    let (mut s, b, m, node, _) = built();
    let v = view(&s, &b, &m, &node);
    assert_eq!(
        v.review.as_ref().map(|r| r.not_signed.clone()),
        Some(not_signed("Owner")),
        "the Not signed text"
    );
    assert!(
        v.review
            .unwrap()
            .lines
            .last()
            .is_some_and(|l| *l == not_signed("Owner"))
    );
    let path = tmp("doc").join("unsigned.psbt");
    assert_eq!(s.save(&b, &m, &node, &path, false), SaveResult::Saved);
    assert!(
        view(&s, &b, &m, &node)
            .saved
            .iter()
            .any(|l| l == SAME_COINS),
        "the same-coins line"
    );
    assert_eq!(send::SAME_COINS_TEXT, SAME_COINS);
}

// ---- §4.6.1, an added row (FOLLOWUPS gui-plan-d24-r1 tests M-9) -----------------------

#[test]
fn send_fields_take_seed_rule() {
    let words = "abandon ability able about above absent absorb abstract";
    let ms1 = "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw";
    for (field, text) in [
        ("Pay to", words),
        ("Pay to", ms1),
        ("Amount", words),
        ("Fee rate", words),
    ] {
        let (mut s, b, m, node, _) = amounts_send();
        let refused = match field {
            "Pay to" => s.edit_pay_to(text),
            "Amount" => s.edit_amount(text),
            _ => s.edit_fee(text),
        };
        assert!(refused, "{field}: refused");
        let v = view(&s, &b, &m, &node);
        let f = match field {
            "Pay to" => v.pay_to,
            "Amount" => v.amount,
            _ => v.fee,
        };
        assert_eq!(f.text, "", "{field}: cleared");
        assert_eq!(
            f.refusal.as_deref(),
            Some(refugium_view::field_guard::SEED_RULE_TEXT),
            "{field}: the seed rule's text"
        );
    }
}

// ---- D23-7 STOP 1 ((a) BOUND; (b), (c) ratified, Brian 2026-10-21 ratification
// batch: `gui-d23-7-provisional-stops`) -------------------------------------------

/// The Review and Save on screen, and the PSBT held.
fn assert_review_held(s: &SendModel, b: &BalanceModel, m: &RestoreModel, node: &Node, case: &str) {
    let v = view(s, b, m, node);
    assert!(v.gate.enabled, "{case}: Send enabled");
    assert!(v.review.is_some(), "{case}: the Review shown");
    assert_eq!(v.save_label, Some(SAVE_LABEL), "{case}: Save shown");
    assert_eq!(
        s.psbt(b, m, node),
        Some(built_psbt().as_slice()),
        "{case}: the PSBT held"
    );
}

/// No Review, no Save and no PSBT held, Send enabled.
fn assert_no_review(s: &SendModel, b: &BalanceModel, m: &RestoreModel, node: &Node, case: &str) {
    let v = view(s, b, m, node);
    assert!(v.gate.enabled, "{case}: Send enabled");
    assert!(v.review.is_none(), "{case}: no Review");
    assert!(v.save_label.is_none(), "{case}: no Save");
    assert!(s.psbt(b, m, node).is_none(), "{case}: no PSBT held");
}

/// (a) BOUND (§12.2 "Reads": "No amount read before the latest run reached
/// Watching is ever shown"; §12.3: "Save is never shown without the Review
/// of the PSBT it writes"): a PSBT built before the latest run reached
/// Watching is never shown again.
#[test]
fn stop_1_new_watching_drops_psbt() {
    for case in ["E1", "E8", "E25", "a new run"] {
        let (s, mut b, mut m, mut node, sc) = built();
        match case {
            "E1" => {
                m.edit_seat_check(1, "");
                m.edit_seat_check(1, SC1);
                check_fast(&mut m, &mut node, &sc);
                script_watching_run(&sc);
            }
            "E8" => {
                check_fast(&mut m, &mut node, &sc);
                to_screen(&sc);
                watch(&mut m, &mut node, &sc);
                assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::WalletFile);
                assert!(m.back_at_wallet_file(&mut node));
                script_watching_run(&sc);
            }
            "E25" => {
                reconnect(&mut node);
                check_fast(&mut m, &mut node, &sc);
                script_rescan_run(&sc);
            }
            _ => {
                check_fast(&mut m, &mut node, &sc);
                script_watching_run(&sc);
            }
        }
        watch(&mut m, &mut node, &sc);
        sc.clear();
        assert_eq!(
            m.step6(&node, Duration::ZERO).state,
            Step6State::Watching,
            "{case}"
        );
        script_read_send(&sc);
        read(&mut b, &m, &mut node, &sc).unwrap();
        sc.clear();
        assert_no_review(&s, &b, &m, &node, case);
    }
}

/// (b) ratified (Brian 2026-10-21 ratification batch): a Balance Refresh that ends at item 6 or 7 under the
/// same Watching hides the Review and Save while Send is disabled; a good
/// Refresh shows them again, unless a Balance read that ended after the Build
/// no longer lists, with 1 or more confirmations, every output the PSBT spends
/// (`stop_1_refresh_from_member_gone_drops_review`,
/// `stop_1_refresh_fewer_outputs_drops_review`).
#[test]
fn stop_1_balance_refresh_hides_then_restores() {
    for case in ["(6) scanning", "(7) row R10", "(7) row R14"] {
        let (mut s, mut b, m, mut node, sc) = built();
        let before = view(&s, &b, &m, &node).review;
        match case {
            "(6) scanning" => script_read_scanning(&sc, "0.4567"),
            "(7) row R10" => {
                sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
                sc.reply(Method::GetWalletInfo, walletinfo(0));
                sc.fail(Method::ListUnspent, rpc(-8, "Invalid parameter"));
            }
            _ => {
                sc.reply(
                    Method::GetBlockchainInfo,
                    chain_info("signet", 10, 20, NOW, TIP_TIME),
                );
            }
        }
        read(&mut b, &m, &mut node, &sc).unwrap();
        sc.clear();
        assert_disabled(&s, &b, &m, &node, case);
        assert!(s.psbt(&b, &m, &node).is_none(), "{case}: nothing to save");
        let path = tmp("stop1b").join(format!("{}.psbt", case.len()));
        assert_eq!(
            s.save(&b, &m, &node, &path, false),
            SaveResult::NothingToSave,
            "{case}"
        );
        script_read_send(&sc);
        read(&mut b, &m, &mut node, &sc).unwrap();
        sc.clear();
        assert_review_held(&s, &b, &m, &node, case);
        assert_eq!(
            view(&s, &b, &m, &node).review,
            before,
            "{case}: the same Review"
        );
    }
}

/// A Balance read in which only member (0, 1) has an output.
fn script_read_member_1_only(sc: &ScriptedCore) {
    script_read(
        sc,
        TIP_HEIGHT,
        &unspent(&[out(4, 2, "0.00300000", 2, &[&d(2)])]),
        &balances("0.00300000", "0.00000000"),
    );
}

/// A Balance read in which no member has an output.
fn script_read_no_outputs(sc: &ScriptedCore) {
    script_read(
        sc,
        TIP_HEIGHT,
        &unspent(&[]),
        &balances("0.00000000", "0.00000000"),
    );
}

/// (b) amended (ruling of Brian, 2026-11-11): a good Refresh under the same
/// Watching shows the Review and Save again, unless a Balance read that ended
/// after the Build no longer lists, with 1 or more confirmations, every output
/// the PSBT spends (`stop_1_refresh_from_member_gone_drops_review`,
/// `stop_1_refresh_fewer_outputs_drops_review`). Here no member has one: From
/// says so, and neither the Review, Save nor the PSBT is held out.
#[test]
fn stop_1_refresh_from_member_gone_drops_review() {
    let (s, mut b, m, mut node, sc) = built();
    script_read_no_outputs(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    let v = view(&s, &b, &m, &node);
    assert!(v.gate.enabled, "Send enabled");
    assert_eq!(v.from_none, Some(send::FROM_NONE_TEXT), "From says none");
    assert!(v.from.is_empty(), "From lists no member");
    assert_eq!(v.chosen, None, "nothing chosen");
    assert!(v.review.is_none(), "no Review");
    assert!(v.save_label.is_none(), "no Save");
    assert_eq!(v.result, owned(&[COINS_GONE]), "the coins-gone line");
    assert!(!v.build.enabled, "Build disabled");
    assert!(s.psbt(&b, &m, &node).is_none(), "no PSBT held out");
}

/// The same when other members still have outputs: only the From member's
/// outputs decide.
#[test]
fn stop_1_refresh_other_member_left_drops_review() {
    let (mut s, mut b, m, mut node, sc) = built();
    script_read_member_1_only(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    let v = view(&s, &b, &m, &node);
    assert!(v.gate.enabled, "Send enabled");
    assert_eq!(v.from.len(), 1, "From lists the member that has an output");
    assert_eq!(v.from_none, None, "From does not say none");
    assert_eq!(v.chosen, None, "the From member is not listed");
    assert!(v.review.is_none(), "no Review");
    assert!(v.save_label.is_none(), "no Save");
    assert_eq!(v.result, owned(&[COINS_GONE]), "the coins-gone line");
    assert!(!v.build.enabled, "Build disabled");
    assert!(s.psbt(&b, &m, &node).is_none(), "no PSBT held out");
    let path = tmp("stop1b-other").join("unsigned.psbt");
    assert_eq!(
        s.save(&b, &m, &node, &path, false),
        SaveResult::NothingToSave
    );
    assert!(!path.exists(), "nothing written");
}

/// A good Refresh that lists the From member again shows the same Review
/// and Save, with From chosen and no new Build.
#[test]
fn stop_1_refresh_from_member_returns_shows_review() {
    let (mut s, mut b, m, mut node, sc) = built();
    let before = view(&s, &b, &m, &node);
    script_read_no_outputs(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert!(view(&s, &b, &m, &node).review.is_none(), "gone: no Review");
    script_read_send(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert_review_held(&s, &b, &m, &node, "returned");
    let v = view(&s, &b, &m, &node);
    assert_eq!(v.review, before.review, "the same Review");
    assert_eq!(v.chosen, before.chosen, "From chosen again");
    assert!(v.result.is_empty(), "no line beside the Review");
    assert!(v.build.enabled, "Build enabled");
    let path = tmp("stop1b-return").join("unsigned.psbt");
    assert_eq!(s.save(&b, &m, &node, &path, false), SaveResult::Saved);
    assert_eq!(std::fs::read(&path).unwrap(), built_psbt());
}

/// A good Refresh with the From member's outputs unchanged keeps the Review
/// and Save.
#[test]
fn stop_1_refresh_same_outputs_keeps_review() {
    let (s, mut b, m, mut node, sc) = built();
    let before = view(&s, &b, &m, &node).review;
    script_read_send(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert_review_held(&s, &b, &m, &node, "same outputs");
    assert_eq!(view(&s, &b, &m, &node).review, before, "the same Review");
}

/// The "Saved to" lines go with the Review and come back with it.
#[test]
fn stop_1_refresh_from_member_gone_hides_saved_lines() {
    let (mut s, mut b, m, mut node, sc) = built();
    let path = tmp("stop1b-saved").join("unsigned.psbt");
    assert_eq!(s.save(&b, &m, &node, &path, false), SaveResult::Saved);
    let saved = view(&s, &b, &m, &node).saved;
    assert_eq!(saved.len(), 2, "the two lines after a save");
    script_read_no_outputs(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert!(view(&s, &b, &m, &node).saved.is_empty(), "no Saved lines");
    script_read_send(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert_eq!(view(&s, &b, &m, &node).saved, saved, "the lines return");
}

/// A Balance read in which member (0, 0) keeps only its receive output
/// (`case` "spent": the change output is gone) or holds the change output
/// with 0 confirmations (`case` "unconfirmed", as after a reorg); member
/// (0, 1) is unchanged.
fn script_read_fewer(sc: &ScriptedCore, case: &str) {
    let mut outs = vec![
        out(1, 0, "0.00150000", 3, &[&d(0)]),
        out(4, 2, "0.00300000", 2, &[&d(2)]),
    ];
    if case == "unconfirmed" {
        outs.push(out(2, 1, "0.00050000", 0, &[&d(1)]));
    }
    script_read(
        sc,
        TIP_HEIGHT,
        &unspent(&outs),
        &balances("0.00450000", "0.00000000"),
    );
}

/// (b) amended (architect xr-send-stale-review-s1, Q1 (b)): a good Refresh
/// that leaves the From member listed and chosen but no longer lists, with 1
/// or more confirmations, every output the PSBT spends: no Review, no Save,
/// no PSBT held out, and the coins-gone line; Build stays enabled.
#[test]
fn stop_1_refresh_fewer_outputs_drops_review() {
    for case in ["spent", "unconfirmed"] {
        let (mut s, mut b, m, mut node, sc) = built();
        script_read_fewer(&sc, case);
        read(&mut b, &m, &mut node, &sc).unwrap();
        sc.clear();
        let v = view(&s, &b, &m, &node);
        assert!(v.gate.enabled, "{case}: Send enabled");
        assert_eq!(v.chosen, Some(0), "{case}: From still chosen");
        assert!(v.review.is_none(), "{case}: no Review");
        assert!(v.save_label.is_none(), "{case}: no Save");
        assert_eq!(
            v.result,
            owned(&[COINS_GONE]),
            "{case}: the coins-gone line"
        );
        assert!(v.build.enabled, "{case}: Build enabled");
        assert!(s.psbt(&b, &m, &node).is_none(), "{case}: no PSBT held out");
        let path = tmp(&format!("stop1b-fewer-{case}")).join("unsigned.psbt");
        assert_eq!(
            s.save(&b, &m, &node, &path, false),
            SaveResult::NothingToSave,
            "{case}"
        );
        assert!(!path.exists(), "{case}: nothing written");
    }
}

/// Hidden, not dropped (Q2): a later good Refresh that lists every output
/// the PSBT spends again shows the same Review, with no line beside it.
#[test]
fn stop_1_refresh_fewer_outputs_returns_shows_review() {
    let (s, mut b, m, mut node, sc) = built();
    let before = view(&s, &b, &m, &node);
    script_read_fewer(&sc, "spent");
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert!(view(&s, &b, &m, &node).review.is_none(), "fewer: no Review");
    script_read_send(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert_review_held(&s, &b, &m, &node, "returned");
    let v = view(&s, &b, &m, &node);
    assert_eq!(v.review, before.review, "the same Review");
    assert!(v.result.is_empty(), "no line beside the Review");
}

/// Q1 (b), not (c): a good Refresh that lists a new confirmed output of the
/// From member, and every output the PSBT spends, keeps the Review and Save.
#[test]
fn stop_1_refresh_new_output_keeps_review() {
    let (s, mut b, m, mut node, sc) = built();
    let before = view(&s, &b, &m, &node).review;
    let mut outs = outputs_all();
    outs.push(out(5, 0, "0.00020000", 1, &[&d(0)]));
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&outs),
        &balances("0.00520000", "0.00010000"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert_review_held(&s, &b, &m, &node, "new output");
    let v = view(&s, &b, &m, &node);
    assert_eq!(v.review, before, "the same Review");
    assert!(v.result.is_empty(), "no line beside the Review");
}

/// Only a Balance read that ended after the Build decides: a Build that
/// spends an output Balance's earlier read showed with 0 confirmations (it
/// confirmed before Build's `listunspent`) shows its Review.
#[test]
fn stop_1_build_after_older_read_shows_review() {
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[
            out(1, 0, "0.00150000", 3, &[&d(0)]),
            out(2, 1, "0.00050000", 0, &[&d(1)]),
            out(4, 2, "0.00300000", 2, &[&d(2)]),
        ]),
        &balances("0.00450000", "0.00050000"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    let mut s = SendModel::new();
    fill(&mut s, &b, &m, &node, PAY);
    script_build(&sc);
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    sc.clear();
    assert_review_held(&s, &b, &m, &node, "built after the older read");
    assert!(
        view(&s, &b, &m, &node).result.is_empty(),
        "no line beside the Review"
    );
}

fn read_fewer_spent(sc: &ScriptedCore) {
    script_read(
        sc,
        TIP_HEIGHT,
        &unspent(&[
            out(1, 0, "0.00150000", 3, &[&d(0)]),
            out(4, 2, "0.00300000", 2, &[&d(2)]),
        ]),
        &balances("0.00450000", "0.00000000"),
    );
}

#[test]
fn stop_1_swap_same_count_hidden() {
    let (s, mut b, m, mut node, sc) = built();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[
            out(1, 0, "0.00150000", 3, &[&d(0)]),
            out(5, 0, "0.00050000", 1, &[&d(0)]),
            out(4, 2, "0.00300000", 2, &[&d(2)]),
        ]),
        &balances("0.00500000", "0.00000000"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    let v = view(&s, &b, &m, &node);
    assert!(v.review.is_none(), "swap: no Review");
    assert!(v.save_label.is_none(), "swap: no Save");
    assert!(s.psbt(&b, &m, &node).is_none(), "swap: no PSBT");
}

#[test]
fn stop_1_saved_lines_hidden_fewer() {
    let (mut s, mut b, m, mut node, sc) = built();
    let path = tmp("rv-saved-fewer").join("unsigned.psbt");
    assert_eq!(s.save(&b, &m, &node, &path, false), SaveResult::Saved);
    read_fewer_spent(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    let v = view(&s, &b, &m, &node);
    assert!(v.saved.is_empty(), "no Saved lines");
    assert_eq!(v.result, owned(&[COINS_GONE]));
}

#[test]
fn stop_1_gone_then_failed_read_then_good() {
    let (s, mut b, m, mut node, sc) = built();
    read_fewer_spent(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.fail(Method::ListUnspent, rpc(-8, "Invalid parameter"));
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert!(s.psbt(&b, &m, &node).is_none(), "failed read: no PSBT");
    assert!(
        view(&s, &b, &m, &node).review.is_none(),
        "failed read: no Review"
    );
    read_fewer_spent(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert!(s.psbt(&b, &m, &node).is_none(), "fewer again: no PSBT");
    script_read_send(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert_review_held(&s, &b, &m, &node, "back");
}

#[test]
fn stop_1_second_build_after_gone_shows_new_review() {
    let (mut s, mut b, m, mut node, sc) = built();
    read_fewer_spent(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    script_build(&sc);
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    sc.clear();
    assert_review_held(&s, &b, &m, &node, "rebuilt");
}

#[test]
fn stop_1_rebuild_fail_after_gone_shows_reason() {
    let (mut s, mut b, m, mut node, sc) = built();
    read_fewer_spent(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    sc.reply(
        Method::GetBlockchainInfo,
        chain_info("signet", TIP_HEIGHT, TIP_HEIGHT, NOW - 3 * 3600, TIP_TIME),
    );
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    sc.clear();
    let v = view(&s, &b, &m, &node);
    assert!(v.review.is_none(), "rebuild failed: no Review");
    assert!(s.psbt(&b, &m, &node).is_none());
    eprintln!("RESULT AREA: {:?}", v.result);
    assert!(
        v.result.iter().any(|l| l.contains("more than 2 hours old")),
        "the failed rebuild's reason is shown: {:?}",
        v.result
    );
}

/// (c) ratified (Brian 2026-10-21 ratification batch): "Build PSBT" pressed again (no field change) and ended by
/// row R10 or R14, or by a result it cannot use (row R10's text): the earlier
/// Review and Save stay, that row's text beside them, until the next Build
/// starts (ruling MR-2 and row E24's Check; D23-3 STOP 3).
#[test]
fn stop_1_rebuild_reply_keeps_review() {
    type Case<'a> = (&'a str, &'a dyn Fn(&ScriptedCore), &'a str);
    let cases: [Case; 3] = [
        (
            "R10",
            &|sc| {
                script_tip(sc);
                script_validate(sc, PAY, true);
                script_addressinfo(sc, PAY, false);
                script_change(sc, 0);
                sc.fail(Method::ListUnspent, rpc(-8, "Invalid parameter"));
            },
            "Bitcoin Core answered listunspent with an error: -8 Invalid parameter.",
        ),
        (
            "R14 (check 7)",
            &|sc| {
                sc.reply(
                    Method::GetBlockchainInfo,
                    chain_info("signet", TIP_HEIGHT, TIP_HEIGHT, NOW - 3 * 3600, TIP_TIME),
                );
            },
            "Your node's newest block is more than 2 hours old. Check its connection to peers, \
             then press Build PSBT.",
        ),
        (
            "unreadable",
            &|sc| {
                script_tip(sc);
                sc.reply(Method::ValidateAddress, json!({ "address": PAY }));
            },
            "Bitcoin Core answered validateaddress with an error: HTTP 200.",
        ),
    ];
    for (case, script, text) in cases {
        let (mut s, b, m, mut node, sc) = built();
        let before = view(&s, &b, &m, &node).review;
        script(&sc);
        build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
        sc.clear();
        assert_eq!(node.state(), &NodeState::Synced, "{case}");
        assert_review_held(&s, &b, &m, &node, case);
        let v = view(&s, &b, &m, &node);
        assert_eq!(v.review, before, "{case}: the earlier Review");
        assert_eq!(v.result, vec![text.to_owned()], "{case}: the row's text");
        assert!(v.build.enabled, "{case}: Build PSBT enabled again");
        assert!(!v.read_only, "{case}: the fields editable");
        let path = tmp("stop1c").join(format!("{}.psbt", case.len()));
        assert_eq!(
            s.save(&b, &m, &node, &path, false),
            SaveResult::Saved,
            "{case}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), built_psbt(), "{case}");

        // The next Build's start removes the text; the Review stays.
        let go = sc.hold();
        script_build(&sc);
        let live = LiveBuild::start(&mut s, &b, &m, &mut node, &sc, change_api());
        live.wait_call(&sc, Method::GetBlockchainInfo);
        let v = view(&s, &b, &m, &node);
        assert!(
            v.result.is_empty(),
            "{case}: the text goes at the next start"
        );
        assert!(v.review.is_some(), "{case}: the Review stays meanwhile");
        live.finish(go, &mut s, &mut node);
        assert!(view(&s, &b, &m, &node).review.is_some(), "{case}");

        // A field change still removes the Review and the text.
        let (mut s, b, m, mut node, sc) = built();
        script(&sc);
        build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
        assert!(!s.edit_amount("0.001"));
        let v = view(&s, &b, &m, &node);
        assert!(
            v.review.is_none() && v.result.is_empty(),
            "{case}: a field change"
        );
    }
}

/// (c) ratified (Brian 2026-10-21 ratification batch): "Build PSBT" pressed again and ended in a Send state
/// (Not built, a change-step state) or a field's refusal (the sum check):
/// the later Build's result replaces the Review; no PSBT held.
#[test]
fn stop_1_rebuild_state_drops_review() {
    for case in ["R9 Not built", "the sum check", "Addresses disagree"] {
        let (mut s, b, m, mut node, sc) = built();
        script_tip(&sc);
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        script_change(&sc, 0);
        let api = match case {
            "R9 Not built" => {
                script_unspent(&sc, &outputs_confirmed());
                sc.fail(
                    Method::WalletCreateFundedPsbt,
                    rpc(-4, "Insufficient funds"),
                );
                change_api()
            }
            "the sum check" => {
                script_unspent(&sc, &[send_support::out(5, 0, "0.00100000", 4, &[&d(0)])]);
                change_api()
            }
            _ => Constructed::address("tb1qnotcore"),
        };
        build(&mut s, &b, &m, &mut node, &sc, &api).unwrap();
        sc.clear();
        assert_no_review(&s, &b, &m, &node, case);
        let v = view(&s, &b, &m, &node);
        match case {
            "R9 Not built" => assert_eq!(v.result, vec![not_built("Insufficient funds")]),
            "the sum check" => assert!(v.amount.refusal.is_some(), "{case}"),
            _ => assert_eq!(v.result, vec![disagree_rh(0)]),
        }
        assert!(v.build.enabled, "{case}: Build PSBT enabled again");
    }
}

// ---- D23-7 STOP 2 (option A, ratified, Brian 2026-10-21 ratification batch:
// `gui-d23-7-provisional-stops`) ------------------------------------------------

/// The Review's lines, word for word and in §12.3's order.
#[test]
fn stop_2_review_line_forms() {
    let (s, b, m, node, _) = built();
    let r = view(&s, &b, &m, &node).review.unwrap();
    assert_eq!(
        r.lines,
        vec![
            "Inputs: 2, 0.00200000 sBTC".to_owned(),
            format!("{PAY}: 0.00150000 sBTC"),
            format!(
                "{}: 0.00049859 sBTC (Change, Owner and heir or emergency key, Origin)",
                addr(1, 0)
            ),
            "Fee: 0.00000141 sBTC".to_owned(),
            not_signed("Owner"),
        ]
    );

    // With the fee warning: after the inputs, before the "Not signed" text.
    let (mut s, b, m, mut node, sc) = send_ready();
    script_tip(&sc);
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, false);
    script_change(&sc, 0);
    script_unspent(&sc, &outputs_confirmed());
    script_built(
        &sc,
        "0.00050000",
        -1,
        &[(PAY, "0.00150000")],
        &["0.00150000", "0.00050000"],
        "0.00050000",
    );
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    let r = view(&s, &b, &m, &node).review.unwrap();
    assert_eq!(
        r.lines,
        vec![
            "Inputs: 2, 0.00200000 sBTC".to_owned(),
            format!("{PAY}: 0.00150000 sBTC"),
            "Fee: 0.00050000 sBTC".to_owned(),
            FEE_WARNING.to_owned(),
            not_signed("Owner"),
        ]
    );
}

/// Canvas Q11 (boards R1 f1 and f4): the form's footer line, and after a save the saved one; the
/// save dialog's heading.
#[test]
fn c1_q11_send_footer_lines_and_save_heading() {
    let (s, b, m, node, _) = built();
    let v = view(&s, &b, &m, &node);
    assert_eq!(
        v.footer,
        Some("Nothing moves until the PSBT is signed and sent.")
    );
    assert_eq!(refugium_view::send::SAVE_HEADING, "Save unsigned PSBT");
    assert_eq!(
        refugium_view::send::SAVED_FOOTER,
        "The PSBT is saved. Nothing moves until it is signed and sent."
    );
}

#[cfg(unix)]
fn mode600(p: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(
        std::fs::metadata(p).unwrap().permissions().mode() & 0o777,
        0o600,
        "{}",
        p.display()
    );
}

/// cx1205 rwb-2: the review checks the requested spend semantics against the PSBT bytes.
/// Each mutated byte string is consistent with decodepsbt for amounts and outputs, and must be
/// refused (the honest control is kept).
#[test]
fn cx1205_rwb2_psbt_semantics_checked() {
    let change = addr(1, 0);
    let honest_out: Vec<(&str, &str)> = vec![(PAY, "0.00150000"), (&change, "0.00049859")];
    let honest_in = ["0.00150000", "0.00050000"];
    let vin = fixture_vin(2);
    let base = psbt_bytes(
        &vin,
        &[150_000, 50_000],
        &[(PAY, 150_000), (&change, 49_859)],
        &[],
    );
    let edit = |f: &dyn Fn(&mut bitcoin::Psbt)| {
        let mut p = bitcoin::Psbt::deserialize(&base).unwrap();
        f(&mut p);
        p.serialize()
    };
    let other_script = bitcoin::ScriptBuf::new_p2wsh(
        &<bitcoin::WScriptHash as bitcoin::hashes::Hash>::from_byte_array([9u8; 32]),
    );
    let coin_hex = coin_script().to_hex_string();
    // listunspent entries say which script each coin pays to (the fixture's coin script).
    let with_spk: Vec<String> = outputs_confirmed();
    assert!(
        with_spk
            .iter()
            .all(|o| o.contains(&format!("\"scriptPubKey\": \"{coin_hex}\"")))
    );
    // The same entries without it.
    let no_spk: Vec<String> = with_spk
        .iter()
        .map(|o| o.replace(&format!("\"scriptPubKey\": \"{coin_hex}\", "), ""))
        .collect();
    let check = refugium_view::variants::PSBT_CHECK_FAILED;
    let unreadable = "Bitcoin Core answered listunspent with an error: HTTP 200.";
    // (case, listunspent entries, PSBT bytes, the result line; None: the Review shows).
    type Case<'a> = (&'a str, Vec<String>, Vec<u8>, Option<&'a str>);
    let cases: Vec<Case> = vec![
        ("control", with_spk.clone(), base.clone(), None),
        (
            "explicit zero sighash on P2WSH",
            with_spk.clone(),
            edit(&|p| p.inputs[0].sighash_type = Some(bitcoin::psbt::PsbtSighashType::from_u32(0))),
            Some(check),
        ),
        (
            "locktime not the requested 0",
            with_spk.clone(),
            edit(&|p| {
                p.unsigned_tx.lock_time = bitcoin::absolute::LockTime::from_height(500_000).unwrap()
            }),
            Some(check),
        ),
        (
            "sequence final, not the requested replaceable",
            with_spk.clone(),
            edit(&|p| p.unsigned_tx.input[0].sequence = bitcoin::Sequence::MAX),
            Some(check),
        ),
        (
            "sequence 1 on the second input (older(1) satisfiable)",
            with_spk.clone(),
            edit(&|p| p.unsigned_tx.input[1].sequence = bitcoin::Sequence::from_height(1)),
            Some(check),
        ),
        (
            "witness_utxo script not the selected coin's",
            with_spk.clone(),
            edit(&|p| {
                p.inputs[0].witness_utxo.as_mut().unwrap().script_pubkey = other_script.clone()
            }),
            Some(check),
        ),
        (
            "listunspent entry without scriptPubKey",
            no_spk.clone(),
            base.clone(),
            Some(unreadable),
        ),
    ];
    let mut wrong = Vec::new();
    for (case, listed, bytes, want) in cases {
        let (mut s, b, m, mut node, sc) = send_ready();
        script_tip(&sc);
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        script_change(&sc, 0);
        script_unspent(&sc, &listed);
        script_funded_psbt(&sc, "0.00000141", 1, &bytes);
        script_decode_vin(&sc, &vin, &honest_out, &honest_in, "0.00000141", None);
        build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
        let v = view(&s, &b, &m, &node);
        let got = (v.review.is_some(), v.result.clone());
        let expected = (
            want.is_none(),
            want.map(|w| vec![w.to_owned()]).unwrap_or_default(),
        );
        if got != expected {
            wrong.push(format!(
                "{case}: (review shown, result) = {got:?}, want {expected:?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// cx1205 rwb-3b: the Review's paid rate comes from the PSBT the wallet holds, not from the
/// `weight` RPC reports: a `decodepsbt` that misreports `tx.weight` must not change the line.
#[test]
fn cx1205_rwb3_review_rate_from_local_psbt() {
    let change = "tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu";
    let outputs = [(PAY, "0.00150000"), (change, "0.00049636")];
    let local = bitcoin::Psbt::deserialize(&fixture_psbt(&outputs, &["0.00200000"]))
        .unwrap()
        .unsigned_tx
        .weight()
        .to_wu();
    let honest = rate_fee_line(
        "@0 any time",
        Some(RATE_OR_D),
        Some(local),
        "0.00000364",
        "2",
    );
    let lying = rate_fee_line(
        "@0 any time",
        Some(RATE_OR_D),
        Some(local + 4000),
        "0.00000364",
        "2",
    );
    let silent = rate_fee_line("@0 any time", Some(RATE_OR_D), None, "0.00000364", "2");
    assert_eq!(
        honest, "Fee: 0.00000364 sBTC (2.246 sat/vB)",
        "local weight {local}"
    );
    assert_eq!(lying, honest, "a tx.weight 4000 WU above the bytes'");
    assert_eq!(silent, honest, "no tx.weight");
}

/// Two coins of member (0, 0), each with a `desc`; `second_matches` says whether the second
/// coin's `desc` produces its script. `label_paths` is the member's label (the any-time parts).
fn rate_two_coins_line(label_paths: &str, second_matches: bool) -> String {
    use miniscript::{DefiniteDescriptorKey, Descriptor, bitcoin::Psbt};
    let parent = "wsh(pk(A00))#aaaaaaaa";
    let descs = vec![
        wd(&member(0, label_paths), parent, false),
        wd("", "wsh(pk(A00c))#aaaaaaab", true),
    ];
    let script = RATE_OR_D
        .parse::<Descriptor<DefiniteDescriptorKey>>()
        .unwrap()
        .script_pubkey();
    let second = if second_matches {
        script.clone()
    } else {
        coin_script()
    };
    let outs = [
        send_support::out_desc(1, 0, "0.00100000", 1, &[parent], Some(RATE_OR_D))
            .replace(&coin_script().to_hex_string(), &script.to_hex_string()),
        send_support::out_desc(2, 1, "0.00100000", 1, &[parent], Some(RATE_OR_D))
            .replace(&coin_script().to_hex_string(), &second.to_hex_string()),
    ];
    let (mut s, b, m, mut node, sc) = watching_set(descs, &outs);
    assert!(s.choose_from(&b, &m, &node, 0));
    assert!(!s.edit_pay_to(PAY));
    assert!(!s.edit_amount("0.0015"));
    assert!(!s.edit_fee("2"));
    script_tip(&sc);
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, false);
    let change_addr = "tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu";
    sc.reply(Method::DeriveAddresses, json!([change_addr]));
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    script_unspent(&sc, &outs);
    let outputs = [(PAY, "0.00150000"), (change_addr, "0.00049636")];
    let inputs = ["0.00100000", "0.00100000"];
    let mut p = Psbt::deserialize(&fixture_psbt(&outputs, &inputs)).unwrap();
    p.inputs[0].witness_utxo.as_mut().unwrap().script_pubkey = script.clone();
    p.inputs[1].witness_utxo.as_mut().unwrap().script_pubkey = second;
    script_funded_psbt(&sc, "0.00000364", 1, &p.serialize());
    script_decode_weight(&sc, &outputs, &inputs, "0.00000364", None);
    build(
        &mut s,
        &b,
        &m,
        &mut node,
        &sc,
        &Constructed::address(change_addr),
    )
    .unwrap();
    let v = view(&s, &b, &m, &node);
    let r = v.review.unwrap_or_else(|| panic!("{:?}", v.result));
    r.lines
        .iter()
        .find(|l| l.starts_with("Fee: "))
        .cloned()
        .unwrap()
}

/// RW-04 with several inputs: one input whose `desc` is for another coin hides the rate;
/// two honest inputs keep it. A label with no any-time part hides it too (RW-06, end to end).
#[test]
fn review_rate_needs_every_input_bound_and_a_path() {
    let honest = rate_two_coins_line("@0 any time", true);
    assert!(honest.contains("sat/vB"), "{honest}");
    assert_eq!(
        rate_two_coins_line("@0 any time", false),
        "Fee: 0.00000364 sBTC"
    );
}

// ---- rw-7 (RW-02; grade R2a-R2d): the heir path of an owner-heir wallet ---------------
// Rows of the rw-7 FIX document (the heir's GUI payment), section 5 and its Appendix H.

const HEIR_OWNER: &str = "[9a6a2580/270028h/1h/0h/1/0]033919738faf405d3dd9906ede0a0b13942aa5e6ba1ce9906a5dd4b4cc08b24d98";
const HEIR_HEIR: &str = "[5d388376/270028h/1h/1h/1/0]037aaef61941a909ec503895dcfd334918ae62138361f3224d328348c0bc06de18";
const HEIR_OWNER_C: &str = "038f7b26a68bdc08f7f57f085c0eb715438b0b2ef1a6146f883d4d7fe33ad3801a";
const HEIR_HEIR_C: &str = "03700c4c1d8eb7bb4d654787155e15ecd3cc248c35bb0fa350fb41877047803185";

/// `heir_build`'s result: the funding call's named arguments, and the Review's (fee line, Not
/// signed text) or the result lines.
type HeirBuild = (
    serde_json::Map<String, Value>,
    Result<(String, String), Vec<String>>,
);

fn owner_heir(owner: &str, heir: &str, h: u32) -> String {
    format!("wsh(or_d(pk({owner}),and_v(v:pkh({heir}),after({h}))))")
}

/// A Build of an owner-heir member (0, 0) whose lock is `after(lock)` on a tip of
/// TIP_HEIGHT (324,700); Core's PSBT carries `psbt_lock`. Returns the
/// `walletcreatefundedpsbt` named arguments and the Review's (fee line, Not signed text), or
/// the result lines when no Review shows.
fn heir_build(lock: u32, psbt_lock: u32, typed: &str, fee: &str) -> HeirBuild {
    let (params, v) = heir_view(lock, None, psbt_lock, typed, fee);
    let review = match v.review {
        Some(r) => Ok((
            r.lines
                .iter()
                .find(|l| l.starts_with("Fee: "))
                .cloned()
                .unwrap(),
            r.not_signed,
        )),
        None => Err(v.result),
    };
    (params, review)
}

/// [`heir_build`]'s funding arguments and the whole view; with `later`, deposits and so the change
/// go to member (1, 0), whose lock is `after(later)`.
fn heir_view(
    lock: u32,
    later: Option<u32>,
    psbt_lock: u32,
    typed: &str,
    fee: &str,
) -> (serde_json::Map<String, Value>, send::SendView) {
    heir_view_from(lock, later, psbt_lock, typed, fee, false)
}

/// [`heir_view`]; with `back`, no wallet takes deposits, so the change goes back to member (0, 0)
/// once the holder has typed the sentence.
fn heir_view_from(
    lock: u32,
    later: Option<u32>,
    psbt_lock: u32,
    typed: &str,
    fee: &str,
    back: bool,
) -> (serde_json::Map<String, Value>, send::SendView) {
    let (params, (s, b, m, node, _), _) = heir_built(lock, later, psbt_lock, typed, fee, back);
    (params, view(&s, &b, &m, &node))
}

type Built = (SendModel, BalanceModel, RestoreModel, Node, ScriptedCore);

/// [`heir_view_from`]'s Send itself after the Build, and the coins its wallet holds.
fn heir_built(
    lock: u32,
    later: Option<u32>,
    psbt_lock: u32,
    typed: &str,
    fee: &str,
    back: bool,
) -> (serde_json::Map<String, Value>, Built, Vec<String>) {
    use miniscript::{DefiniteDescriptorKey, Descriptor, bitcoin::Psbt};
    let receive = owner_heir(HEIR_OWNER, HEIR_HEIR, lock);
    let change_desc = owner_heir(HEIR_OWNER_C, HEIR_HEIR_C, lock);
    let paths = format!(
        "@0 any time; @1 from height {} (reached)",
        refugium_view_fmt(lock)
    );
    let mut descs = vec![
        wd(&member(0, &paths), &receive, false),
        wd("", &change_desc, true),
    ];
    let mut api =
        Constructed::address("tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu");
    if let Some(later) = later {
        let label = format!(
            "member (1, 0) [card 0af3092e]: chain 34, change chain 35; @0 any time; @1 from height {}; shape 0 (id 41a87051)",
            refugium_view_fmt(later)
        );
        descs.push(wd(&label, &owner_heir(HEIR_OWNER, HEIR_HEIR, later), false));
        descs.push(wd("", &owner_heir(HEIR_OWNER_C, HEIR_HEIR_C, later), true));
        api = api.first(refugium_view::balance::FirstEpoch::Epoch(1));
    }
    if back {
        api = api.first(refugium_view::balance::FirstEpoch::None);
    }
    let script = receive
        .parse::<Descriptor<DefiniteDescriptorKey>>()
        .unwrap()
        .script_pubkey();
    let outs = [
        send_support::out_desc(1, 0, "0.00200000", 1, &[&receive], Some(&receive))
            .replace(&coin_script().to_hex_string(), &script.to_hex_string()),
    ];
    let (mut s, b, m, mut node, sc) = watching_set(descs, &outs);
    assert!(s.choose_from(&b, &m, &node, 0), "From member (0, 0)");
    assert!(!s.edit_pay_to(PAY));
    assert!(!s.edit_amount("0.0015"));
    assert!(!s.edit_fee(typed));
    if back {
        script_tip(&sc);
        script_validate(&sc, PAY, true);
        script_addressinfo(&sc, PAY, false);
        build(&mut s, &b, &m, &mut node, &sc, &api).unwrap();
        s.edit_sentence("I know my heir can spend this immediately");
        assert!(view(&s, &b, &m, &node).build.enabled, "the sentence");
    }
    script_tip(&sc);
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, false);
    sc.reply(
        Method::DeriveAddresses,
        json!(["tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu"]),
    );
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    script_unspent(&sc, &outs);
    let fee_sats = send::parse_amount(fee).unwrap();
    let change = send::amount_string(50_000 - fee_sats);
    let outputs = [
        (PAY, "0.00150000"),
        (
            "tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu",
            change.as_str(),
        ),
    ];
    let inputs = ["0.00200000"];
    let mut p = Psbt::deserialize(&fixture_psbt(&outputs, &inputs)).unwrap();
    p.inputs[0].witness_utxo.as_mut().unwrap().script_pubkey = script;
    p.unsigned_tx.lock_time =
        miniscript::bitcoin::absolute::LockTime::from_height(psbt_lock).unwrap();
    script_funded_psbt(&sc, fee, 1, &p.serialize());
    script_decode_weight(&sc, &outputs, &inputs, fee, Some(500));
    build(&mut s, &b, &m, &mut node, &sc, &api).unwrap();
    let (_, params) = funded_call(&sc);
    (params, (s, b, m, node, sc), outs.to_vec())
}

/// A payment signed at the heir's reached height, and then blocks undone below that height while
/// the coin stays confirmed: Bitcoin Core refuses the payment until the height is reached again,
/// so the Review says so above its lines, as it does for a rest choice.
#[test]
fn deep_read_a_reached_height_that_lies_ahead_again_is_told() {
    let (_, (s, mut b, m, mut node, sc), outs) =
        heir_built(324_700, None, 324_700, "1.5", "0.00000340", false);
    let above = |s: &SendModel, b: &BalanceModel, node: &Node| {
        view(s, b, &m, node).review.expect("the Review stays").above
    };
    assert_eq!(above(&s, &b, &node), None);
    let read_at = |b: &mut BalanceModel, node: &mut Node, tip: u64| {
        sc.clear();
        script_read(
            &sc,
            tip,
            &unspent(&outs),
            &balances("0.00000000", "0.00000000"),
        );
        read(b, &m, node, &sc).unwrap();
    };
    read_at(&mut b, &mut node, TIP_HEIGHT - 1);
    let said = above(&s, &b, &node).expect("the height lies ahead again");
    assert!(
        said.starts_with("Bitcoin Core undid blocks after this PSBT was built: block 324,700 is not reached any more. Bitcoin Core refuses this payment before block 324,700"),
        "{said}"
    );
    assert!(
        said.ends_with(". After that the same PSBT works."),
        "{said}"
    );
    read_at(&mut b, &mut node, TIP_HEIGHT);
    assert_eq!(above(&s, &b, &node), None, "reached again");
}

/// The Review's addresses are written by this program for the chosen network, not copied from the
/// node's answer: the same script under another network's prefix is not what the person typed.
#[test]
fn deep_read_review_addresses_are_the_networks_own() {
    use miniscript::bitcoin::{Address, Network};
    let other = |a: &str| {
        Address::from_script(&script_of(a), Network::Bitcoin)
            .unwrap()
            .to_string()
    };
    let (mut s, b, m, mut node, sc) = send_ready();
    script_tip(&sc);
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, false);
    script_change(&sc, 0);
    script_unspent(&sc, &outputs_confirmed());
    let (pay, change) = (other(PAY), other(&addr(1, 0)));
    assert!(pay.starts_with("bc1") && change.starts_with("bc1"));
    script_built(
        &sc,
        "0.00000141",
        1,
        &[
            (pay.as_str(), "0.00150000"),
            (change.as_str(), "0.00049859"),
        ],
        &["0.00150000", "0.00050000"],
        "0.00000141",
    );
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    let r = view(&s, &b, &m, &node).review.expect("the Review");
    let shown: Vec<&str> = r.outputs.iter().map(|o| o.address.as_str()).collect();
    assert_eq!(shown, [PAY, addr(1, 0).as_str()]);
    assert!(r.lines.iter().all(|l| !l.contains("bc1")), "{:?}", r.lines);
}

fn refugium_view_fmt(h: u32) -> String {
    let d = h.to_string();
    let mut out = String::new();
    for (i, c) in d.chars().enumerate() {
        if i > 0 && (d.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The heir's part payment: the line before the Not signed one names the change's amount and the
/// block, with its dates, before which she cannot spend it alone. None of it before her date, or
/// when the change stays in the wallet spent from.
#[test]
fn send_heir_change_line() {
    let (_, v) = heir_view(324_700, Some(377_260), 324_700, "1.5", "0.00000340");
    let lines = v.review.unwrap().lines;
    let when = refugium_view::dashboard::format::when(
        377_260,
        refugium_view::dashboard::format::Dating::Live(refugium_view::dashboard::format::Tip {
            height: 324_700,
            time: i64::try_from(TIP_TIME).unwrap(),
        }),
    );
    assert!(
        when.starts_with("block 377,260, estimated between "),
        "{when}"
    );
    assert_eq!(
        lines[lines.len() - 2],
        format!(
            "If you are the heir whose lock at block 324,700 is reached: you cannot spend the change, 0.00049660 sBTC, alone before {when}. To keep it within your reach, do not save this PSBT: put an address of a new wallet that is only yours in Pay to, tick \"Send everything from this wallet\" and build again."
        )
    );
    assert!(lines[lines.len() - 1].starts_with("Not signed. "));
    for (lock, later, psbt_lock) in [(324_701, Some(377_261), 0), (324_700, None, 324_700)] {
        let (_, v) = heir_view(lock, later, psbt_lock, "1.5", "0.00000340");
        let lines = v.review.unwrap().lines;
        assert!(
            !lines.iter().any(|l| l.contains("If you are the heir")),
            "{lines:#?}"
        );
    }
    // The change goes back to the wallet spent from: a later wallet's block is not its lock.
    let (_, v) = heir_view_from(324_700, Some(377_260), 324_700, "1.5", "0.00000340", true);
    let lines = v.review.unwrap().lines;
    assert!(
        !lines.iter().any(|l| l.contains("If you are the heir")),
        "{lines:#?}"
    );
}

/// R2d row 1 (R2a, R2b): the lock is reached (h == the tip): `locktime` is h and the Not
/// signed text names the heir's path.
#[test]
fn send_heir_lock_reached_sets_locktime() {
    let (params, review) = heir_build(324_700, 324_700, "1.5", "0.00000340");
    assert_eq!(params["locktime"], json!(324_700), "the locktime argument");
    let (_, not_signed) = review.unwrap();
    assert_eq!(
        not_signed,
        "Not signed. This PSBT can be signed by a path that spends at any time: Owner, or by the heir's path, whose lock at block 324,700 is reached. Refugium Wallet cannot sign or broadcast in this version."
    );
}

/// R2d row 2: h == tip + 1 keeps `locktime` 0 and the unchanged text.
#[test]
fn send_heir_lock_one_block_ahead_keeps_zero() {
    let (params, review) = heir_build(324_701, 0, "1.5", "0.00000340");
    assert_eq!(params["locktime"], json!(0), "the locktime argument");
    let (_, ns) = review.unwrap();
    assert_eq!(ns, not_signed("Owner"));
}

/// R2c: the lock is reached, a typed rate below the owner path's rate: the range.
#[test]
fn send_heir_lock_reached_fee_range() {
    let (_, review) = heir_build(324_700, 324_700, "2", "0.00000340");
    let (fee, _) = review.unwrap();
    assert_eq!(
        fee,
        "Fee: 0.00000340 sBTC (2.000 to 2.098 sat/vB, by the path that signs)"
    );
}

/// R2a bytes check: the lock is reached but Core's PSBT carries locktime 0: Build stops.
#[test]
fn send_heir_psbt_locktime_must_match() {
    let (params, review) = heir_build(324_700, 0, "1.5", "0.00000340");
    assert_eq!(params["locktime"], json!(324_700), "the locktime argument");
    assert!(review.is_err(), "no Review: {review:?}");
}

#[test]
fn send_payto_wrong_chain_stops_even_if_the_node_accepts_it() {
    let (mut s, b, m, mut node, sc) = amounts_send();
    fill(&mut s, &b, &m, &node, MAINNET);
    let n = sc.events().len();
    script_tip(&sc);
    script_validate(&sc, MAINNET, true);
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    assert_eq!(
        calls_after(&sc, n),
        vec![Method::GetBlockchainInfo, Method::ValidateAddress]
    );
    assert_eq!(
        view(&s, &b, &m, &node).pay_to.refusal.as_deref(),
        Some(PAY_TO_REFUSED)
    );
}

// ---- the PSBT version Build asks for --------------------------------------------------

/// One Build on a Core of this version: the funding request's parameters, the Review shown.
fn funded_params_on(version: u64) -> serde_json::Map<String, Value> {
    let (mut s, b, m, mut node, sc) = send_ready_on(version);
    script_build(&sc);
    build(&mut s, &b, &m, &mut node, &sc, &change_api()).unwrap();
    assert!(view(&s, &b, &m, &node).review.is_some(), "{version}");
    funded_call(&sc).1
}

/// Core 32 makes a version 2 PSBT unless asked; the wallet reads version 0.
#[test]
fn send_build_asks_core_32_for_psbt_version_0() {
    for version in [320_000, 320_100, 330_000] {
        let params = funded_params_on(version);
        assert_eq!(params.get("psbt_version"), Some(&json!(0)), "{version}");
        // The parameter is the call's own, not one of its options.
        assert!(params["options"].get("psbt_version").is_none(), "{version}");
    }
}

/// Before version 320000 Core has no such parameter and refuses the call that names it.
#[test]
fn send_build_asks_core_31_for_no_psbt_version() {
    for version in [310_100, 319_999] {
        let params = funded_params_on(version);
        assert!(params.get("psbt_version").is_none(), "{version}");
        assert!(params["options"].get("psbt_version").is_none(), "{version}");
    }
}
