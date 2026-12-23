//! Plan lane D23, D23-6, `balance.rs`: Balance (UI spec §12.2) on a
//! scripted Core (plan "Test seams"): "What Balance shows" (its conditions
//! and items 1 to 8, in that order; BAL-1), whole satoshis (BAL-2), the
//! `listunspent` filter and the Confirmed/Unconfirmed split (BAL-3), member
//! rows (BAL-4), the `getbalances` check line (BAL-5) and "Reads" (BAL-6).
//! Each row's test is named exactly as the row.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod balance_support;
mod watch_support;

use std::path::PathBuf;
use std::time::Duration;

use balance_support::*;
use refugium_node::core::{Failure, Method};
use refugium_node::fake::ScriptedCore;
use refugium_node::job::JobKind;
use refugium_node::node::{Node, NodeState};
use refugium_node::reply::Reason;
use refugium_view::balance::{self, BalanceModel, BalanceView};
use refugium_view::restore::{RestoreModel, Step6State};
use serde_json::json;
use watch_support::*;

fn view(b: &BalanceModel, m: &RestoreModel, node: &Node) -> BalanceView {
    b.balance(m, node, Duration::ZERO)
}

/// Balance shows item `item`'s `lines` in place of every amount.
fn assert_item(v: &BalanceView, item: u8, lines: &[String], case: &str) {
    assert_eq!(v.item, Some(item), "{case}: item");
    assert_eq!(v.lines, lines, "{case}: the text");
    assert!(v.sums.is_none(), "{case}: no amount");
}

fn owned(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

/// A Connect on `node` with this scripted Core (the Node screen's Connect,
/// or a Retry).
fn connect(node: &mut Node, sc: &ScriptedCore) {
    node.connect_with(&sc.factory(), &CLOCK, &resolve).unwrap();
}

/// The restore set Checked (constructed outcome) on a node at Watching.
fn check_again(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    check_fast(m, node, sc);
}

/// A run from "Watch this Refugium" on this thread, scripted by `script`.
fn run_watch_with(
    m: &mut RestoreModel,
    node: &mut Node,
    sc: &ScriptedCore,
    script: impl Fn(&ScriptedCore),
) {
    script(sc);
    watch(m, node, sc);
    sc.clear();
}

/// A new session's wallet at Watching with the rescan offer ("scanned" not
/// held, nothing missing; rescan ruling 2026-10-21), Balance not read.
fn offered_b() -> (BalanceModel, RestoreModel, Node, ScriptedCore) {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    script_watching_run(&sc);
    watch(&mut m, &mut node, &sc);
    sc.clear();
    assert_eq!(m.step6(&node, Duration::ZERO).lines, [OFFER]);
    (BalanceModel::new(), m, node, sc)
}

// ---- BAL-1 ---------------------------------------------------------------------------

#[test]
fn balance_shown_only_when() {
    // (1) Node not reachable's text: a Balance read's tip read gets no
    // reply (row R4); and a check's text: a Connect that fails check 6.
    {
        let (mut b, m, mut node, sc) = amounts_a();
        sc.fail(Method::GetBlockchainInfo, Failure::NoReply);
        read(&mut b, &m, &mut node, &sc).unwrap();
        let text = Reason::U2 { port: 38332 }.text();
        assert_item(&view(&b, &m, &node), 1, &[text], "(1) Node not reachable");
    }
    {
        let (b, m, mut node, _) = amounts_a();
        let syncing = ScriptedCore::new().synced_but(
            NOW,
            Method::GetBlockchainInfo,
            chain_info("signet", 10, 20, NOW, TIP_TIME),
        );
        connect(&mut node, &syncing);
        let text =
            "Your node is still syncing (block 10 of 20). Press Retry when it has caught up.";
        assert_item(
            &view(&b, &m, &node),
            1,
            &owned(&[text]),
            "(1) a check's text",
        );
    }

    // (2) The check-again text after rows E1, E8, E18 and E25.
    {
        let (b, mut m, node, _) = amounts_a();
        m.edit_seat_check(1, "");
        assert_item(
            &view(&b, &m, &node),
            2,
            &owned(&[CHECK_AGAIN]),
            "(2) after E1",
        );
    }
    {
        let (mut node, sc) = connected();
        let mut m = restore_set();
        check_fast(&mut m, &mut node, &sc);
        to_screen(&sc);
        watch(&mut m, &mut node, &sc);
        assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::WalletFile);
        assert!(m.back_at_wallet_file(&mut node));
        let b = BalanceModel::new();
        assert_item(
            &view(&b, &m, &node),
            2,
            &owned(&[CHECK_AGAIN]),
            "(2) after E8",
        );
    }
    {
        let (mut b, m, mut node, sc) = amounts_a();
        // Row R13 on the read's second call (the tip read passes first).
        sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
        sc.fail(Method::GetWalletInfo, Failure::CookieChanged);
        read(&mut b, &m, &mut node, &sc).unwrap();
        assert_eq!(node.state().name(), "Node not reachable");
        reconnect(&mut node);
        assert_item(
            &view(&b, &m, &node),
            2,
            &owned(&[CHECK_AGAIN]),
            "(2) after E18, then Retry",
        );
    }
    {
        let (b, m, mut node, _) = amounts_a();
        reconnect(&mut node);
        assert_item(
            &view(&b, &m, &node),
            2,
            &owned(&[CHECK_AGAIN]),
            "(2) after E25",
        );
    }

    // (3) While item 5c's rescan runs ("Rescan the chain", rescan ruling
    // 2026-10-21): the rescan text, in amber, with the elapsed-time display
    // under it.
    {
        let (b, mut m, mut node, sc) = offered_b();
        listed(&sc);
        items_4_5(&sc, &desc_texts(&descriptors()));
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        let go = sc.hold();
        sc.reply(Method::RescanBlockchain, rescan_ok());
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        observe_empty(&sc);
        let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_rescan(n));
        live.wait_call(&sc, Method::RescanBlockchain, &mut m, Duration::ZERO);
        let v = view(&b, &m, &node);
        assert_item(&v, 3, &owned(&[RESCAN]), "(3) the rescan text");
        assert!(v.amber, "(3) in amber");
        assert_eq!(v.elapsed, elapsed(0, 0), "(3) the elapsed-time display");
        go.send(()).unwrap();
        live.finish(&mut m, &mut node, Duration::ZERO);
    }

    // (4) While another part of a run is in progress: the run's line and
    // "Amounts show when it ends.", with the elapsed-time display during an
    // import.
    {
        let (b, mut m, mut node, sc) = amounts_a();
        check_again(&mut m, &mut node, &sc);
        listed(&sc);
        let go = sc.hold();
        items_4_5(&sc, &desc_texts(&descriptors()));
        let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
        live.wait_call(&sc, Method::GetWalletInfo, &mut m, Duration::ZERO);
        let v = view(&b, &m, &node);
        assert_item(&v, 4, &owned(&[RUN_LINE, AMOUNTS_SHOW]), "(4) at item 4");
        assert!(
            v.elapsed.is_empty(),
            "(4) no elapsed-time display before a long call"
        );
        assert!(!v.amber);
        go.send(()).unwrap();
        live.finish(&mut m, &mut node, Duration::ZERO);
    }
    {
        let (b, mut m, mut node, sc) = amounts_a();
        let present: Vec<String> = desc_texts(&descriptors()).into_iter().skip(1).collect();
        check_again(&mut m, &mut node, &sc);
        listed(&sc);
        items_4_5(&sc, &present);
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        let go = sc.hold();
        sc.reply(Method::ImportDescriptors, import_ok(1));
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
        live.wait_call(&sc, Method::ImportDescriptors, &mut m, Duration::ZERO);
        let v = view(&b, &m, &node);
        assert_item(
            &v,
            4,
            &owned(&[RUN_LINE, AMOUNTS_SHOW]),
            "(4) during an import",
        );
        assert_eq!(
            v.elapsed,
            elapsed(0, 0),
            "(4) the elapsed-time display during an import"
        );
        go.send(()).unwrap();
        live.finish(&mut m, &mut node, Duration::ZERO);
    }

    // (5) After a run ended in Wallet unusable, Import failed, Core refused
    // or Scanning: that state's text and "Open step 6 to go on.".
    for case in [
        "Wallet unusable",
        "Import failed",
        "Core refused",
        "Scanning",
    ] {
        let (b, mut m, mut node, sc) = amounts_a();
        check_again(&mut m, &mut node, &sc);
        let want: Vec<String> = match case {
            "Wallet unusable" => {
                listed(&sc);
                sc.reply(
                    Method::GetWalletInfo,
                    json!({ "walletname": N, "private_keys_enabled": true, "descriptors": true,
                            "scanning": false, "txcount": 0 }),
                );
                vec![unusable(N)]
            }
            "Import failed" => {
                listed(&sc);
                items_4_5(&sc, &[]);
                sc.reply(Method::GetWalletInfo, walletinfo(0));
                sc.reply(
                    Method::ImportDescriptors,
                    json!([{ "success": false, "error": { "code": -4, "message": "Rescan failed." } }]),
                );
                owned(&[IMPORT_FAILED, "Rescan failed."])
            }
            "Core refused" => {
                sc.fail(Method::ListWallets, rpc(-4, "Wallet already loading."));
                owned(&["Bitcoin Core refused listwallets: Wallet already loading."])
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
                vec![scanning(45)]
            }
        };
        watch(&mut m, &mut node, &sc);
        sc.clear();
        let mut lines = want;
        lines.push(OPEN_STEP6.to_owned());
        assert_item(&view(&b, &m, &node), 5, &lines, &format!("(5) {case}"));
    }

    // (6) A read that found `scanning`: rounded down.
    {
        let (mut b, m, mut node, sc) = amounts_a();
        script_read_scanning(&sc, "0.4567");
        read(&mut b, &m, &mut node, &sc).unwrap();
        assert_item(
            &view(&b, &m, &node),
            6,
            &[read_scanning(45)],
            "(6) scanning",
        );
    }

    // (7) A read ended by row R10, and by row R14 (check 6).
    {
        let (mut b, m, mut node, sc) = amounts_a();
        sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        sc.fail(Method::ListUnspent, rpc(-8, "Invalid parameter"));
        read(&mut b, &m, &mut node, &sc).unwrap();
        let text = "Bitcoin Core answered listunspent with an error: -8 Invalid parameter.";
        assert_item(&view(&b, &m, &node), 7, &owned(&[text]), "(7) row R10");
        assert_eq!(node.state(), &NodeState::Synced);
    }
    {
        let (mut b, m, mut node, sc) = amounts_a();
        sc.reply(
            Method::GetBlockchainInfo,
            chain_info("signet", 10, 20, NOW, TIP_TIME),
        );
        read(&mut b, &m, &mut node, &sc).unwrap();
        let text = "Your node is still syncing (block 10 of 20). Press Recheck balance when it has caught up.";
        assert_item(&view(&b, &m, &node), 7, &owned(&[text]), "(7) row R14");
    }

    // (8) No read since the run reached Watching.
    {
        let (m, node, _) = watching_fast();
        let b = BalanceModel::new();
        assert_item(
            &view(&b, &m, &node),
            8,
            &owned(&[PRESS_REFRESH]),
            "(8) no read",
        );
    }

    // Where two apply, the first.
    {
        // Node not reachable with no kept results: (1), not (2).
        let (mut b, m, mut node, sc) = amounts_a();
        sc.fail(Method::GetBlockchainInfo, Failure::NoReply);
        read(&mut b, &m, &mut node, &sc).unwrap();
        assert!(m.kept(&node).is_none());
        let text = Reason::U2 { port: 38332 }.text();
        assert_item(&view(&b, &m, &node), 1, &[text], "first: (1) over (2)");
    }
    {
        // No kept results after a run that ended Import failed: (2), not (5).
        let (b, mut m, mut node, sc) = amounts_a();
        check_again(&mut m, &mut node, &sc);
        run_watch_with(&mut m, &mut node, &sc, |sc| {
            listed(sc);
            items_4_5(sc, &[]);
            sc.reply(Method::GetWalletInfo, walletinfo(0));
            sc.reply(
                Method::ImportDescriptors,
                json!([{ "success": false, "error": { "code": -4, "message": "x" } }]),
            );
        });
        assert_eq!(
            m.step6(&node, Duration::ZERO).state,
            Step6State::ImportFailed
        );
        m.edit_seat_check(1, "");
        assert_item(
            &view(&b, &m, &node),
            2,
            &owned(&[CHECK_AGAIN]),
            "first: (2) over (5)",
        );
    }
    {
        // A run in progress after a read that found `scanning`: (4), not (6).
        let (mut b, mut m, mut node, sc) = amounts_a();
        script_read_scanning(&sc, "0.4567");
        read(&mut b, &m, &mut node, &sc).unwrap();
        sc.clear();
        check_again(&mut m, &mut node, &sc);
        listed(&sc);
        let go = sc.hold();
        items_4_5(&sc, &desc_texts(&descriptors()));
        let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
        live.wait_call(&sc, Method::GetWalletInfo, &mut m, Duration::ZERO);
        assert_item(
            &view(&b, &m, &node),
            4,
            &owned(&[RUN_LINE, AMOUNTS_SHOW]),
            "first: (4) over (6)",
        );
        go.send(()).unwrap();
        live.finish(&mut m, &mut node, Duration::ZERO);
    }
}

#[test]
fn balance_uses_kept_results_export() {
    // A Check of another setup while Watching (row E4; E29 then disables
    // "Watch this Refugium"): the kept results stay the restore set's.
    let (mut m, mut node, sc) = watching_fast();
    let other = SetApi::other(4);
    check_other(&mut m, &mut node, &sc, &other);
    let other_desc = other.descriptors[0].descriptor.clone();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[
            utxo("0.00100000", 1, &[&d(0)]),
            utxo("0.00200000", 1, &[&other_desc]),
        ]),
        &balances("0.00300000", "0.00000000"),
    );
    let mut b = BalanceModel::new();
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    let s = view(&b, &m, &node).sums.expect("amounts");
    assert_eq!(
        s.confirmed, 100_000,
        "only the kept results' descriptors count"
    );
    assert_eq!(
        s.members.len() + s.empty.len(),
        17,
        "the restore set's 17 members"
    );
    assert_eq!(s.members[0].label, label(0));

    // A Check of the same set id with a smaller export: the kept results
    // stay until "Watch this Refugium" (row E5) makes it the kept results.
    check_other(&mut m, &mut node, &sc, &SetApi::restore().first(2));
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[
            utxo("0.00100000", 1, &[&d(0)]),
            utxo("0.00200000", 1, &[&d(2)]),
        ]),
        &balances("0.00300000", "0.00000000"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    let s = view(&b, &m, &node).sums.expect("amounts, before E5");
    assert_eq!(s.confirmed, 300_000, "before E5: the 34 kept descriptors");
    assert_eq!(s.members.len() + s.empty.len(), 17);
    // E5: the run uses the 2-descriptor export ("scanned" held, nothing missing: E12).
    run_watch_with(&mut m, &mut node, &sc, |sc| {
        listed(sc);
        items_4_5(sc, &desc_texts(&descriptors()));
    });
    assert_eq!(m.kept(&node).unwrap().descriptors.len(), 2);
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[
            utxo("0.00100000", 1, &[&d(0)]),
            utxo("0.00200000", 1, &[&d(2)]),
        ]),
        &balances("0.00300000", "0.00000000"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    let s = view(&b, &m, &node).sums.expect("amounts, after E5");
    assert_eq!(s.confirmed, 100_000, "after E5: member (0, 0) only");
    assert_eq!(s.members.len() + s.empty.len(), 1);
    assert_eq!(s.core_line, Some(core_line("0.00200000")));
}

// ---- BAL-2 ---------------------------------------------------------------------------

#[test]
fn amounts_from_decimal_text() {
    // The parser every amount Core returns goes through (`amount`, `fee`,
    // `value` and the `getbalances` fields; Send's `fee` and `value` are
    // D23-7's calls).
    for (text, sat) in [
        ("0.00150000", 150_000u64),
        ("20999999.97690000", 2_099_999_997_690_000),
        ("0.29000000", 29_000_000),
        ("1.15000000", 115_000_000),
        ("0.00000029", 29),
    ] {
        assert_eq!(balance::sats(text), Some(sat), "{text}");
    }
    assert_eq!(balance::sbtc(29_000_000), "0.29000000 sBTC");
    assert_eq!(balance::sbtc(29), "0.00000029 sBTC");
    assert_eq!(
        balance::sbtc(2_099_999_997_690_000),
        "20999999.97690000 sBTC"
    );

    // Through a read: `listunspent`'s `amount` and `getbalances`' fields.
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[
            utxo("0.29000000", 1, &[&d(0)]),
            utxo("1.15000000", 0, &[&d(0)]),
            utxo("0.00000029", 2, &[&d(2)]),
            utxo("0.00150000", 1, &[&d(4)]),
        ]),
        &balances("20999999.97690000", "1.15000000"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    let s = view(&b, &m, &node).sums.expect("amounts");
    assert_eq!(
        s.members[0].confirmed, 29_000_000,
        "0.29 (an f64 read truncated: 28,999,999)"
    );
    assert_eq!(
        s.members[0].unconfirmed, 115_000_000,
        "1.15 (f64: 114,999,999)"
    );
    assert_eq!(s.members[1].confirmed, 29, "0.00000029 (f64: 28)");
    assert_eq!(s.members[2].confirmed, 150_000);
    assert_eq!(s.confirmed, 29_150_029);
    assert_eq!(s.unconfirmed, 115_000_000);
    // getbalances: 20999999.97690000 + 1.15000000 against 0.29150029 + 1.15.
    assert_eq!(s.core_line, Some(core_line("20999999.68539971")));
    assert_eq!(s.members[0].confirmed_text(), "0.29000000 sBTC");
    assert_eq!(s.members[0].unconfirmed_text(), "1.15000000 sBTC");
}

// ---- BAL-3 ---------------------------------------------------------------------------

#[test]
fn balance_filter_and_split() {
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    let without_checksum = d(0).split('#').next().unwrap().to_owned();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[
            utxo("0.00100000", 1, &[&d(0)]),
            utxo("0.00200000", 6, &[&d(2)]),
            utxo("0.00400000", 0, &[&d(1)]),
            // Another descriptor of wallet N: in no amount here.
            utxo(
                "0.50000000",
                3,
                &["addr(tb1qextra0000000000000000000000000000000)#5y6fhw4u"],
            ),
            // The descriptor without its checksum is not it.
            utxo("0.70000000", 3, &[&without_checksum]),
            // No `parent_descs` match at all.
            utxo("0.90000000", 3, &[]),
        ]),
        &balances("2.40300000", "0.00400000"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    let s = view(&b, &m, &node).sums.expect("amounts");
    assert_eq!(s.confirmed, 300_000, "confirmations 1 and 6: Confirmed");
    assert_eq!(s.unconfirmed, 400_000, "confirmations 0: Unconfirmed");
    let c = calls_with(&sc, 0);
    let lu = c
        .iter()
        .find(|(_, m, _)| *m == Method::ListUnspent)
        .unwrap();
    assert_eq!(lu.0.as_deref(), Some(N), "on wallet N");
    assert_eq!(lu.2, vec![json!(0)], "`minconf` 0");
}

// ---- BAL-4 ---------------------------------------------------------------------------

#[test]
fn balance_member_rows() {
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[
            utxo("0.00100000", 1, &[&d(4)]),
            utxo("0.00200000", 1, &[&d(0)]),
            // Member (0, 0)'s change chain: counted with its member.
            utxo("0.00300000", 0, &[&d(1)]),
        ]),
        &balances("0.00300000", "0.00300000"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    let s = view(&b, &m, &node).sums.expect("amounts");
    let rows: Vec<(String, u64, u64)> = s
        .members
        .iter()
        .map(|r| (r.label.clone(), r.confirmed, r.unconfirmed))
        .collect();
    assert_eq!(
        rows,
        vec![(label(0), 200_000, 300_000), (label(4), 100_000, 0)],
        "export order, each receive label verbatim, change with its member"
    );
    assert_eq!(s.empty.len(), 15);
    assert_eq!(s.empty[0].label, label(2));
    assert_eq!(s.fold, None);
    assert_eq!(
        s.rows
            .iter()
            .map(|r| (
                r.title.clone(),
                r.spoken.clone(),
                r.labels.clone(),
                r.confirmed,
                r.unconfirmed
            ))
            .collect::<Vec<_>>(),
        vec![(
            "OWNER AND HEIR OR EMERGENCY KEY · Origin".to_owned(),
            "Owner and heir or emergency key, Origin epoch".to_owned(),
            vec![label(0), label(4)],
            300_000,
            300_000
        )]
    );
    assert_eq!(s.rows[0].confirmed_text(), "0.00300000 sBTC");
    assert_eq!(s.rows[0].unconfirmed_text(), "0.00300000 sBTC");
    assert!(s.empty_rows.is_empty());
    assert!(
        label(0)
            .starts_with("member (0, 0) [card 0af3092e]: chain 0, change chain 1; @0 any time;")
    );
}

// ---- BAL-5 ---------------------------------------------------------------------------

#[test]
fn balance_getbalances_line() {
    for (trusted, pending, want) in [
        ("0.00350000", "0.00000000", Some(core_line("0.00200000"))),
        ("0.00100000", "0.00050000", None),
        ("0.00000000", "0.00350000", Some(core_line("0.00200000"))),
        // Below the members' total: the difference has a minus sign
        // (FOLLOWUPS d24 r1 create-balance-send N-3).
        ("0.00100000", "0.00000000", Some(core_line("-0.00050000"))),
    ] {
        let (m, mut node, sc) = watching_fast();
        let mut b = BalanceModel::new();
        script_read(
            &sc,
            TIP_HEIGHT,
            &unspent(&[
                utxo("0.00100000", 1, &[&d(0)]),
                utxo("0.00050000", 0, &[&d(2)]),
            ]),
            &balances(trusted, pending),
        );
        read(&mut b, &m, &mut node, &sc).unwrap();
        let s = view(&b, &m, &node).sums.expect("amounts");
        assert_eq!(
            s.core_line, want,
            "trusted {trusted}, untrusted_pending {pending}"
        );
    }
}

// ---- BAL-6 ---------------------------------------------------------------------------

#[test]
fn balance_reads() {
    // A read is a job: its calls, in order.
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    let n = sc.events().len();
    script_read_a(&sc);
    b.open(
        &m,
        &mut node,
        &mut sc.clone(),
        &CLOCK,
        AT,
        &Constructed::none(),
    )
    .unwrap();
    let c = calls_with(&sc, n);
    let methods: Vec<Method> = c.iter().map(|(_, m, _)| *m).collect();
    assert_eq!(
        methods,
        [
            Method::GetBlockchainInfo,
            Method::GetWalletInfo,
            Method::ListUnspent,
            Method::GetBalances,
            // G2-W7: once per distinct confirmed txid (here one, unanswered by the script).
            Method::GetTransaction
        ],
        "opening Balance reads"
    );
    assert_eq!(c[0].0, None, "the tip read is on the node");
    for (w, m, _) in &c[1..] {
        assert_eq!(w.as_deref(), Some(N), "{m:?} on wallet N");
    }
    assert_eq!(node.running(), None, "the job ended");
    let v = view(&b, &m, &node);
    let s = v.sums.expect("amounts");
    assert_eq!(s.read_line, read_line("14:05", 324_700));
    assert_eq!(
        s.read_line,
        "Read from Bitcoin Core at 14:05, block 324,700. Press Recheck balance to read again."
    );
    assert!(v.refresh.enabled);

    // Refresh reads again.
    let n = sc.events().len();
    script_read_a(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    assert_eq!(
        methods_from(&sc, n).len(),
        5,
        "Refresh reads (the fifth is G2-W7's gettransaction)"
    );

    // Nothing reads by itself: no call in the next 6 seconds, none when the
    // clock is 61 minutes later.
    let n = sc.events().len();
    std::thread::sleep(Duration::from_secs(6));
    let _ = b.balance(&m, &node, Duration::from_secs(61 * 60));
    let _ = b.refresh_gate(&m, &node);
    assert_eq!(sc.events().len(), n, "a call with no press");

    // `scanning` not false: no `listunspent`, item 6's text.
    let n = sc.events().len();
    script_read_scanning(&sc, "0.4567");
    read(&mut b, &m, &mut node, &sc).unwrap();
    assert_eq!(
        methods_from(&sc, n),
        [Method::GetBlockchainInfo, Method::GetWalletInfo],
        "no `listunspent` while scanning"
    );
    assert_eq!(view(&b, &m, &node).lines, [read_scanning(45)]);

    // Not Synced, no kept results, or the latest run not at Watching
    // (items 1, 2 and 5): opening makes no call; Refresh disabled with the text.
    for case in ["item 1", "item 2", "item 5"] {
        let (mut b, mut m, mut node, sc) = amounts_a();
        match case {
            "item 1" => {
                sc.fail(Method::GetBlockchainInfo, Failure::NoReply);
                read(&mut b, &m, &mut node, &sc).unwrap();
            }
            "item 2" => {
                m.edit_seat_check(1, "");
            }
            _ => {
                check_again(&mut m, &mut node, &sc);
                run_watch_with(&mut m, &mut node, &sc, |sc| {
                    sc.fail(Method::ListWallets, rpc(-4, "Wallet already loading."));
                });
            }
        }
        sc.clear();
        let v = view(&b, &m, &node);
        let n = sc.events().len();
        assert!(
            b.open(
                &m,
                &mut node,
                &mut sc.clone(),
                &CLOCK,
                AT,
                &Constructed::none()
            )
            .is_err(),
            "{case}"
        );
        assert_eq!(sc.events().len(), n, "{case}: opening made a call");
        let g = b.refresh_gate(&m, &node);
        assert!(!g.enabled, "{case}: Refresh");
        assert_eq!(g.reason, Some(v.lines.join("\n")), "{case}: Refresh's text");
    }

    // While another job runs: no call; Refresh disabled with its line.
    for kind in [
        JobKind::Connect,
        JobKind::Check,
        JobKind::Run,
        JobKind::Mint,
        JobKind::ReceiveRead,
        JobKind::Build,
    ] {
        let (mut b, m, mut node, sc) = amounts_a();
        let t = if kind == JobKind::Connect {
            node.begin_connect(&|| PathBuf::from("/nonexistent/signet/.cookie"))
                .unwrap()
        } else {
            node.begin_job(kind).unwrap()
        };
        let n = sc.events().len();
        assert!(
            b.open(
                &m,
                &mut node,
                &mut sc.clone(),
                &CLOCK,
                AT,
                &Constructed::none()
            )
            .is_err(),
            "{kind:?}"
        );
        assert_eq!(sc.events().len(), n, "{kind:?}: opening made a call");
        let g = b.refresh_gate(&m, &node);
        assert!(!g.enabled, "{kind:?}");
        assert_eq!(g.reason.as_deref(), Some(kind.line()), "{kind:?}");
        node.abandon(t);
    }
}

#[test]
fn balance_no_amount_read_before_watching() {
    // Case E12: a new run with the same inputs, "scanned" held, nothing
    // missing: Watching with no rescan.
    {
        let (mut b, mut m, mut node, sc) = amounts_a();
        let a = view(&b, &m, &node).sums.unwrap();
        check_again(&mut m, &mut node, &sc);
        listed(&sc);
        let go = sc.hold();
        items_4_5(&sc, &desc_texts(&descriptors()));
        let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
        live.wait_call(&sc, Method::GetWalletInfo, &mut m, Duration::ZERO);
        let v = view(&b, &m, &node);
        assert_eq!(v.item, Some(4), "E12: during the run, item 4");
        assert!(v.sums.is_none());
        go.send(()).unwrap();
        live.finish(&mut m, &mut node, Duration::ZERO);
        sc.clear();
        assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
        let v = view(&b, &m, &node);
        assert_eq!(v.lines, [PRESS_REFRESH], "E12: not A");
        assert_ne!(v.sums, Some(a), "E12: not A");
        // Opening Balance reads again: amounts B.
        script_read(
            &sc,
            TIP_HEIGHT,
            &unspent(&[utxo("0.00250000", 1, &[&d(0)])]),
            &balances("0.00250000", "0.00000000"),
        );
        b.open(
            &m,
            &mut node,
            &mut sc.clone(),
            &CLOCK,
            AT,
            &Constructed::none(),
        )
        .unwrap();
        assert_eq!(
            view(&b, &m, &node).sums.unwrap().confirmed,
            250_000,
            "E12: B"
        );
    }
    // Case E13 after item 5c's rescan: the offer (a new session's wallet,
    // "scanned" not held), amounts A read, then "Rescan the chain" (rescan
    // ruling 2026-10-21).
    {
        let (mut b, mut m, mut node, sc) = offered_b();
        script_read_a(&sc);
        read(&mut b, &m, &mut node, &sc).unwrap();
        sc.clear();
        let a = view(&b, &m, &node).sums.unwrap();
        listed(&sc);
        items_4_5(&sc, &desc_texts(&descriptors()));
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        let go = sc.hold();
        sc.reply(Method::RescanBlockchain, rescan_ok());
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        observe_empty(&sc);
        let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_rescan(n));
        live.wait_call(&sc, Method::RescanBlockchain, &mut m, Duration::ZERO);
        assert_eq!(
            view(&b, &m, &node).item,
            Some(3),
            "E13: while 5c rescans, item 3"
        );
        go.send(()).unwrap();
        live.finish(&mut m, &mut node, Duration::ZERO);
        sc.clear();
        assert!(m.scanned(&node), "E13");
        let v = view(&b, &m, &node);
        assert_eq!(v.lines, [PRESS_REFRESH], "E13: not A");
        assert_ne!(v.sums, Some(a), "E13: not A");
        script_read(
            &sc,
            TIP_HEIGHT,
            &unspent(&[utxo("0.00250000", 1, &[&d(0)])]),
            &balances("0.00250000", "0.00000000"),
        );
        b.open(
            &m,
            &mut node,
            &mut sc.clone(),
            &CLOCK,
            AT,
            &Constructed::none(),
        )
        .unwrap();
        assert_eq!(
            view(&b, &m, &node).sums.unwrap().confirmed,
            250_000,
            "E13: B"
        );
    }
}

#[test]
fn balance_node_not_reachable() {
    let cookie = PathBuf::from("/nonexistent/signet/.cookie");
    for (row, method, failure, reason) in [
        (
            "R1",
            Method::GetBlockchainInfo,
            Failure::Http { status: 401 },
            Reason::U5 {
                port: 38332,
                path: cookie.clone(),
            },
        ),
        (
            "R2",
            Method::GetWalletInfo,
            rpc(-28, "Loading wallet…"),
            Reason::U4 {
                message: "Loading wallet…".to_owned(),
            },
        ),
        (
            "R3",
            Method::ListUnspent,
            rpc(-18, "Requested wallet does not exist or is not loaded"),
            Reason::U6,
        ),
        (
            "R4",
            Method::GetBalances,
            Failure::NoReply,
            Reason::U2 { port: 38332 },
        ),
        (
            "R12",
            Method::GetBlockchainInfo,
            Failure::CookieMissing,
            Reason::U1 {
                path: cookie.clone(),
            },
        ),
        (
            "R13",
            Method::ListUnspent,
            Failure::CookieChanged,
            Reason::U7,
        ),
    ] {
        let (mut b, m, mut node, sc, a) = address_ready();
        // The read's calls up to `method`, which gets the row's reply.
        for mm in [
            Method::GetBlockchainInfo,
            Method::GetWalletInfo,
            Method::ListUnspent,
            Method::GetBalances,
        ] {
            if mm == method {
                sc.fail(mm, failure.clone());
                break;
            }
            match mm {
                Method::GetBlockchainInfo => sc.reply(mm, tip_reply(TIP_HEIGHT, TIP_TIME)),
                Method::GetWalletInfo => sc.reply(mm, walletinfo(0)),
                _ => sc.reply_text(mm, "[]"),
            };
        }
        read(&mut b, &m, &mut node, &sc).unwrap();
        sc.clear();
        let text = reason.text();
        let v = view(&b, &m, &node);
        assert_eq!(v.lines, std::slice::from_ref(&text), "{row}: Balance");
        assert!(v.sums.is_none(), "{row}: no amount");
        let r = b.receive(&m, &node, Duration::ZERO);
        assert_eq!(r.lines, std::slice::from_ref(&text), "{row}: Receive");
        assert_eq!(r.address, None, "{row}: no address");
        assert!(
            !r.lines.iter().any(|l| l.contains(&a)),
            "{row}: the earlier address is not on screen"
        );
        assert!(node.state().shows_retry(), "{row}: Retry");
        // Retry gives Synced: the check-again text (rows E18 and E25).
        reconnect(&mut node);
        assert_eq!(
            view(&b, &m, &node).lines,
            [CHECK_AGAIN],
            "{row}: after Retry"
        );
        assert_eq!(
            b.receive(&m, &node, Duration::ZERO).lines,
            [CHECK_AGAIN],
            "{row}: Receive after Retry"
        );
    }

    // Row R10 to `listunspent`: its text in place of the amounts; Refresh
    // enabled again; the node state Synced.
    {
        let (mut b, m, mut node, sc, _) = address_ready();
        sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        sc.fail(Method::ListUnspent, rpc(-8, "Invalid parameter"));
        read(&mut b, &m, &mut node, &sc).unwrap();
        let v = view(&b, &m, &node);
        assert_eq!(
            v.lines,
            ["Bitcoin Core answered listunspent with an error: -8 Invalid parameter."]
        );
        assert!(v.sums.is_none());
        assert!(v.refresh.enabled, "R10: Refresh enabled again");
        assert_eq!(node.state(), &NodeState::Synced);
    }
    // Row R14 (check 6).
    {
        let (mut b, m, mut node, sc, _) = address_ready();
        sc.reply(
            Method::GetBlockchainInfo,
            chain_info("signet", 10, 20, NOW, TIP_TIME),
        );
        read(&mut b, &m, &mut node, &sc).unwrap();
        let v = view(&b, &m, &node);
        assert_eq!(
            v.lines,
            [
                "Your node is still syncing (block 10 of 20). Press Recheck balance when it has caught up."
            ]
        );
        assert!(v.refresh.enabled, "R14: Refresh enabled again");
        assert_eq!(node.state(), &NodeState::Synced);
    }
}

// ---- G-S3 (a): a member the grid places in no cell -------------------------------------

/// The label a member's receive descriptor carries in [`check_unplaced`]: no `member (e, s)`, no `shape k`.
const UNPLACED: &str = "entry 1 [card 0af3092e]: a wallet of seed A, BIP 84 account 0";

fn check_unplaced(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    let mut api = SetApi::restore();
    api.descriptors[4].label = UNPLACED.to_owned();
    check_other(m, node, sc, &api);
}

/// T-DB-08 (architect rw166 Q1 (a)): a member with funds whose label names no epoch or no shape has no grid cell,
/// so its coins get a line of their own under the amounts, with its label; members in cells and members with
/// nothing get none; the getbalances line still counts only what is in no member.
#[test]
fn balance_unplaced_member_line() {
    let (m, mut node, sc) = watching_model(restore_set(), check_unplaced);
    assert_eq!(m.kept(&node).unwrap().descriptors[4].label, UNPLACED);
    let mut b = BalanceModel::new();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[
            utxo("0.00100000", 1, &[&d(4)]),
            utxo("0.00200000", 1, &[&d(0)]),
        ]),
        &balances("0.00350000", "0.00000000"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    let s = view(&b, &m, &node).sums.expect("amounts");
    assert_eq!(
        s.confirmed, 300_000,
        "the unplaced member counts in the total"
    );
    assert_eq!(
        s.unplaced,
        vec![format!(
            "0.00100000 sBTC in a wallet outside the refuges above: {UNPLACED}"
        )]
    );
    assert_eq!(s.core_line, Some(core_line("0.00050000")));
    let grid = b.grid_read(&m, &node).expect("a grid read");
    assert!(
        grid.wallets.iter().all(|w| w.label != UNPLACED),
        "the grid has no cell for it"
    );
    assert!(!grid.complete, "money the grid does not hold");
}

/// The label of the first member on a later one too: the grid has one cell for the two.
fn check_twin(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    let mut api = SetApi::restore();
    api.descriptors[4].label = api.descriptors[0].label.clone();
    check_other(m, node, sc, &api);
}

/// Money the grid does not hold in the two rarer ways: a funded member with the label of an
/// earlier one, and a member with no place that holds unconfirmed money only.
#[test]
fn balance_grid_read_twin_labels_and_unconfirmed() {
    type Check = fn(&mut RestoreModel, &mut Node, &ScriptedCore);
    let complete = |check: Check, confirmations: u64, trusted: &str, pending: &str| {
        let (m, mut node, sc) = watching_model(restore_set(), check);
        let mut b = BalanceModel::new();
        script_read(
            &sc,
            TIP_HEIGHT,
            &unspent(&[utxo("0.00100000", confirmations, &[&d(4)])]),
            &balances(trusted, pending),
        );
        read(&mut b, &m, &mut node, &sc).unwrap();
        let grid = b.grid_read(&m, &node).expect("a grid read");
        assert!(view(&b, &m, &node).sums.is_some());
        grid.complete
    };
    assert!(!complete(check_twin, 1, "0.00100000", "0.00000000"), "twin");
    assert!(
        !complete(check_unplaced, 0, "0.00000000", "0.00100000"),
        "unconfirmed only, no place"
    );
}

/// Newly mined coins are in no `listunspent` reply: Core counting any, or giving no readable
/// figure, leaves the grid read incomplete while Balance reads as before.
#[test]
fn balance_grid_read_immature_is_incomplete() {
    let complete = |immature: &str| {
        let (m, mut node, sc) = watching_fast();
        let mut b = BalanceModel::new();
        let reply =
            balances("0.00000000", "0.00000000").replace("\"immature\": 0.00000000", immature);
        script_read(&sc, TIP_HEIGHT, &unspent(&[]), &reply);
        read(&mut b, &m, &mut node, &sc).unwrap();
        assert!(
            view(&b, &m, &node).sums.is_some(),
            "{immature}: the read ends"
        );
        b.grid_read(&m, &node).expect("a grid read").complete
    };
    assert!(complete("\"immature\": 0.00000000"));
    assert!(!complete("\"immature\": 50.00000000"), "mined coins");
    assert!(!complete("\"other\": 0.00000000"), "no member");
    assert!(!complete("\"immature\": \"x\""), "unreadable");
}

/// A grid read is complete only when Core's total agrees and every funded member has a place:
/// each of the two alone makes it incomplete.
#[test]
fn balance_grid_read_says_when_it_is_incomplete() {
    let complete = |unplaced: bool, coin: usize, core: &str| {
        let (m, mut node, sc) = if unplaced {
            watching_model(restore_set(), check_unplaced)
        } else {
            watching_fast()
        };
        let mut b = BalanceModel::new();
        script_read(
            &sc,
            TIP_HEIGHT,
            &unspent(&[utxo("0.00100000", 1, &[&d(coin)])]),
            &balances(core, "0.00000000"),
        );
        read(&mut b, &m, &mut node, &sc).unwrap();
        b.grid_read(&m, &node).expect("a grid read").complete
    };
    assert!(complete(false, 0, "0.00100000"));
    assert!(!complete(false, 0, "0.00150000"), "a difference");
    assert!(!complete(true, 4, "0.00100000"), "a member with no place");
    assert!(
        complete(true, 0, "0.00100000"),
        "the odd member holds nothing"
    );
}

/// T-DB-08 is not shown when every member with funds has a cell.
#[test]
fn balance_no_unplaced_line_when_all_placed() {
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[utxo("0.00100000", 1, &[&d(4)])]),
        &balances("0.00100000", "0.00000000"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    let s = view(&b, &m, &node).sums.expect("amounts");
    assert!(s.unplaced.is_empty());
}

// ---- C3b item 3 (G2-W7): the Activity list's WHEN is the confirming block's date --------------------

/// A read of one confirmed coin (3 confirmations) and one unconfirmed one on member (0, 0), then the wallet
/// screen's Activity rows `(what, when)`, with the Core's `gettransaction` answer scripted by `answer`.
fn activity_after(answer: impl FnOnce(&ScriptedCore)) -> (Vec<(String, String)>, u64, usize) {
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[
            utxo("0.00150000", 3, &[&d(0)]),
            utxo("0.00020000", 0, &[&d(0)]),
        ]),
        &balances("0.00150000", "0.00020000"),
    );
    answer(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    let asked = sc
        .calls()
        .iter()
        .filter(|c| **c == Method::GetTransaction)
        .count();
    let confirmed = view(&b, &m, &node).sums.expect("amounts").confirmed;
    let s = b.wallet_screen(&m, &node, 0, 0, "R").expect("the screen");
    (
        s.activity
            .iter()
            .map(|r| (r.what.clone(), r.when.clone()))
            .collect(),
        confirmed,
        asked,
    )
}

/// C3f G2-C3 (architect ruling 2): the Activity rows by coin origin. Three confirmed coins (receive chain with no
/// `fee`, receive chain with a `fee`, change chain) and one unconfirmed receive-chain coin.
#[test]
fn c3f_g2_c3_rows_by_origin() {
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[
            utxo("0.00150000", 3, &[&d(0)]),
            utxo("0.00050000", 4, &[&d(0)]),
            utxo("0.00010000", 5, &[&d(1)]),
            utxo("0.00020000", 0, &[&d(0)]),
        ]),
        &balances("0.00210000", "0.00020000"),
    );
    sc.reply(
        Method::GetTransaction,
        json!({"blocktime": 1_700_000_000u64}),
    );
    sc.reply(
        Method::GetTransaction,
        json!({"blocktime": 1_700_000_000u64, "fee": -0.00000141}),
    );
    sc.reply(
        Method::GetTransaction,
        json!({"blocktime": 1_700_000_000u64, "fee": -0.00000141}),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    let s = b.wallet_screen(&m, &node, 0, 0, "R").expect("the screen");
    let rows: Vec<(String, String, bool)> = s
        .activity
        .iter()
        .map(|r| (r.what.clone(), r.amount.clone(), r.received))
        .collect();
    assert_eq!(
        rows,
        vec![
            (
                "Coin, unconfirmed".to_owned(),
                "0.00020000 sBTC".to_owned(),
                false
            ),
            ("Received".to_owned(), "+0.00150000 sBTC".to_owned(), true),
            ("Moved".to_owned(), "0.00050000 sBTC".to_owned(), false),
            ("Change".to_owned(), "0.00010000 sBTC".to_owned(), false),
        ]
    );
}

/// C3f G2-C3: a `gettransaction` that fails leaves the confirmed receive-chain coin "Coin", unsigned.
#[test]
fn c3f_g2_c3_unanswered_is_coin() {
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[utxo("0.00150000", 3, &[&d(0)])]),
        &balances("0.00150000", "0.00000000"),
    );
    sc.fail(
        Method::GetTransaction,
        rpc(-5, "Invalid or non-wallet transaction id"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    let s = b.wallet_screen(&m, &node, 0, 0, "R").expect("the screen");
    let r = &s.activity[0];
    assert_eq!(
        (r.what.as_str(), r.amount.as_str(), r.received),
        ("Coin", "0.00150000 sBTC", false)
    );
}

/// G2-W7 (a): a `gettransaction` reply with `blocktime` 1700000000 gives the confirmed coin's WHEN "2023-11-14"
/// (UTC), asked once for the one confirmed txid; the unconfirmed row keeps its built text (c).
#[test]
fn canvas_c3b_g2_w7_when_is_the_block_date() {
    let (rows, _, asked) = activity_after(|sc| {
        sc.reply(
            Method::GetTransaction,
            json!({"confirmations": 3, "blocktime": 1_700_000_000u64, "blockheight": 324_698}),
        );
    });
    assert_eq!(asked, 1, "one gettransaction, for the confirmed txid");
    // (C3f G2-C3: a reply with no `fee` is a receipt from outside, so its WHAT is "Received".)
    let coin = rows.iter().find(|r| r.0 == "Received").expect("the coin");
    assert_eq!(coin.1, "2023-11-14");
    let pending = rows
        .iter()
        .find(|r| r.0 == "Coin, unconfirmed")
        .expect("the unconfirmed coin");
    assert_eq!(pending.1, "", "(c) an unconfirmed row keeps its built text");
}

/// G2-W7 (b): the reply failing leaves "3 confirmations" and every amount as it was.
#[test]
fn canvas_c3b_g2_w7_failed_answer_keeps_confirmations_and_amounts() {
    let (rows, confirmed, _) = activity_after(|sc| {
        sc.fail(
            Method::GetTransaction,
            rpc(-5, "Invalid or non-wallet transaction id"),
        );
    });
    let coin = rows.iter().find(|r| r.0 == "Coin").expect("the coin");
    assert_eq!(coin.1, "3 confirmations");
    let (_, plain, _) = activity_after(|_| {});
    assert_eq!(
        confirmed, plain,
        "the amounts are the same with no answer at all"
    );
    assert_eq!(confirmed, 150_000);
}

/// G2-W7: `gettransaction` is asked once per distinct confirmed txid, and no more after the first call that gets no
/// answer. (The fixture's txid is `confirmations + 7`, so equal confirmations are one txid.)
#[test]
fn canvas_c3b_g2_w7_once_per_txid_and_stops_after_no_answer() {
    let asked_with = |coins: &[(&str, u64)], answers: usize| {
        let (m, mut node, sc) = watching_fast();
        let mut b = BalanceModel::new();
        let utxos: Vec<String> = coins.iter().map(|(a, c)| utxo(a, *c, &[&d(0)])).collect();
        script_read(
            &sc,
            TIP_HEIGHT,
            &unspent(&utxos),
            &balances("0.00300000", "0.00000000"),
        );
        for _ in 0..answers {
            sc.reply(
                Method::GetTransaction,
                json!({"blocktime": 1_700_000_000u64}),
            );
        }
        read(&mut b, &m, &mut node, &sc).unwrap();
        sc.calls()
            .iter()
            .filter(|c| **c == Method::GetTransaction)
            .count()
    };
    assert_eq!(
        asked_with(&[("0.00150000", 3), ("0.00150000", 3)], 2),
        1,
        "two coins of one txid: one call"
    );
    assert_eq!(
        asked_with(&[("0.00150000", 3), ("0.00150000", 5)], 2),
        2,
        "two txids, both answered: two calls"
    );
    assert_eq!(
        asked_with(&[("0.00150000", 3), ("0.00150000", 5)], 0),
        1,
        "the first call got no answer: no second call"
    );
}

/// RED row (rv-rw218 M-1): a gettransaction answer that is not an object (JSON null) is not knowledge of origin.
#[test]
fn rv218_probe_null_reply_is_coin() {
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[utxo("0.00150000", 3, &[&d(0)])]),
        &balances("0.00150000", "0.00000000"),
    );
    sc.reply(Method::GetTransaction, json!(null));
    read(&mut b, &m, &mut node, &sc).unwrap();
    let s = b.wallet_screen(&m, &node, 0, 0, "R").expect("the screen");
    let r = &s.activity[0];
    assert_eq!((r.what.as_str(), r.received), ("Coin", false));
}
