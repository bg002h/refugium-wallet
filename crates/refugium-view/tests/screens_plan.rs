//! Screens plan, model rows (the screens plan and its spec).
//! Each row's test is named exactly as the row.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod balance_support;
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
