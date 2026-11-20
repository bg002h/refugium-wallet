//! Screens plan, model rows (the screens plan and its spec).
//! Each row's test is named exactly as the row.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod balance_support;
mod support;
mod watch_support;

use std::time::Duration;

use balance_support::*;
use refugium_node::job::JobKind;
use refugium_node::node::Node;
use refugium_view::balance::{self, BalanceModel, BalanceView, sbtc};
use refugium_view::restore::RestoreModel;
use watch_support::*;

fn view(b: &BalanceModel, m: &RestoreModel, node: &Node) -> BalanceView {
    b.balance(m, node, Duration::ZERO)
}

/// SP-7: the read button, the read line, item 8 and the Syncing text read "Recheck balance".
#[test]
fn scp_recheck_texts() {
    assert_eq!(balance::RECHECK_LABEL, "Recheck balance", "T-RB-01");
    let (m, node, _) = watching_fast();
    let b = BalanceModel::new();
    assert_eq!(
        view(&b, &m, &node).lines,
        vec!["Press Recheck balance to read this Refugium's amounts.".to_owned()],
        "T-RB-03"
    );
    let (b, m, node, _) = amounts_a();
    let line = view(&b, &m, &node).sums.unwrap().read_line;
    assert!(
        line.starts_with("Read from Bitcoin Core at 14:05, block ")
            && line.ends_with(". Press Recheck balance to read again."),
        "T-RB-02: {line}"
    );
    assert!(!line.contains("Refresh"), "no leftover Refresh: {line}");
    // T-RB-05: a Syncing reply to a Balance read.
    let (mut b, m, mut node, sc) = amounts_a();
    sc.reply(
        refugium_node::core::Method::GetBlockchainInfo,
        chain_info("signet", 10, 20, NOW, TIP_TIME),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    assert_eq!(
        view(&b, &m, &node).lines,
        vec![
            "Your node is still syncing (block 10 of 20). Press Recheck balance when it has caught up."
                .to_owned()
        ],
        "T-RB-05"
    );
}

/// SP-6: the panel with no read with amounts, the total line and the T-EN-02 button.
#[test]
fn scpp_dashboard_no_sums_panel() {
    // Item 8: no read yet. Total line T-DB-03, no read line, no button.
    let (m, node, _) = watching_fast();
    let b = BalanceModel::new();
    let v = view(&b, &m, &node);
    assert_eq!(
        v.total_line, "Total in this Refugium: not read yet",
        "T-DB-03"
    );
    assert_eq!(v.item, Some(8));
    assert!(v.sums.is_none(), "no read line, no sums");
    assert_eq!(v.enter_button, None, "T-EN-02 only with no kept results");
    assert_eq!(v.refresh.enabled, b.refresh_gate(&m, &node).enabled);
    // Item 2: no kept results. The built check-again text and T-EN-02.
    let (b, mut m, node, _) = amounts_a();
    m.edit_seat_check(1, "");
    let v = view(&b, &m, &node);
    assert_eq!(v.item, Some(2));
    assert_eq!(v.lines, vec![CHECK_AGAIN.to_owned()], "Q-03");
    assert_eq!(v.total_line, "Total in this Refugium: not read yet");
    assert_eq!(
        v.enter_button.as_deref(),
        Some("Open Restore, step 5"),
        "T-EN-02"
    );
    // With amounts (0.00150000 confirmed): T-DB-02, no "of which" at zero unconfirmed.
    let (b, m, node, _) = amounts_a();
    let v = view(&b, &m, &node);
    assert_eq!(
        v.total_line,
        format!("Total in this Refugium: {}", sbtc(150_000)),
        "T-DB-02 without the of-which part"
    );
    assert_eq!(v.enter_button, None);
}

/// SP-7 (I-9): a Balance read and a Recheck-started Receive read name "Recheck balance".
#[test]
fn scpp_r14_balance_button() {
    assert_eq!(JobKind::BalanceRead.button(), Some("Recheck balance"));
    assert_eq!(JobKind::ReceiveRead.button(), Some("Recheck balance"));
}

// ---- P1: the pin, the wait text -------------------------------------------------------

/// SP-23: `wait_text` is mr's library form, an own block-to-time conversion is not.
#[test]
fn scpp_wait_text_is_library_form() {
    use refugium_view::dashboard::format::wait_text;
    for (blocks, want) in [
        (1, "1 block (9 to 11 minutes)"),
        (7, "7 blocks (1 to 2 hours)"),
        (160, "160 blocks (1 to 2 days)"),
        (52_560, "52,560 blocks (328 to 402 days)"),
        (65_535, "65,535 blocks (409 to 501 days)"),
    ] {
        assert_eq!(wait_text(blocks), want, "{blocks} blocks");
    }
}

/// SP-2 (P1 (a)): seconds locks keep the built seconds text, a time-axis wait keeps
/// "N days", a block lock reads `wait_text(n)` plus " after each deposit".
#[test]
fn scpp_wait_text_seconds_keep_days() {
    use refugium_view::balance::plain::plain_conditions;
    use refugium_view::dashboard::format::wait_text;
    let l = |paths: &str| {
        format!(
            "member (1, 0) [card 0011aabb]: chain 2, change chain 3; {paths}; shape 1 (id 01020304)"
        )
    };
    let p = |paths: &str| plain_conditions(&l(paths), true);
    assert_eq!(
        p("@0 each UTXO's confirmation + 172,800 seconds").as_deref(),
        Some("Owner: about 2 days after each deposit"),
        "seconds keep days_text"
    );
    assert_eq!(
        p("@0 each UTXO's confirmation + 4,320 blocks").as_deref(),
        Some(format!("Owner: {} after each deposit", wait_text(4_320)).as_str()),
        "a block lock reads wait_text"
    );
    assert!(
        p("@0 each UTXO's confirmation + 4,320 blocks")
            .unwrap()
            .contains("4,320 blocks ("),
        "the library form names the blocks"
    );
}

// ---- P2: the typed no-epoch answer ----------------------------------------------------

/// The restore set's card on the signet at height `height`, shape 0, the default lead.
fn epoch_request(height: u32) -> mr_codec::api::FirstReceivableEpochRequest {
    mr_codec::api::FirstReceivableEpochRequest {
        card: vec![support::CARD.to_owned()],
        tip: mr_codec::api::TipRequest {
            height,
            time: support::TIP_TIME,
            accept_tip: false,
        },
        ..Default::default()
    }
}

fn real_epoch(height: u32) -> balance::FirstEpoch {
    use balance::AddressApi;
    support::on_stack_bytes_worker(move || {
        let mut io = mr_codec::api::ScriptedIo::new("");
        balance::RealAddressApi.first_receivable_epoch(
            epoch_request(height),
            mr_codec::api::Network::Signet,
            &mut io,
        )
    })
}

/// SP-18 (the epoch seam): the real adapter keeps mr's three answers apart.
#[test]
fn scpp_epoch_api_typed_none() {
    use balance::FirstEpoch;
    assert_eq!(
        real_epoch(support::TIP_HEIGHT),
        FirstEpoch::Epoch(0),
        "a receivable epoch"
    );
    assert_eq!(
        real_epoch(499_999_999),
        FirstEpoch::None,
        "no epoch left receivable at the last block height"
    );
    match real_epoch(500_000_000) {
        FirstEpoch::Refused(line) => assert!(line.starts_with("mr: "), "mr's failure line: {line}"),
        other => panic!("a refused tip answers refused, not {other:?}"),
    }
}
