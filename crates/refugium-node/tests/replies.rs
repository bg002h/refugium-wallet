//! Plan lane D23, D23-2, `replies.rs`: "Replies after Connect" (UI §4.2.1,
//! rows R1 to R4, R6, R8 to R14). Each case is a reply to a call of a fake
//! job other than a Connect, after a Connect gave Synced.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use refugium_node::core::{Failure, Method};
use refugium_node::job::JobKind;
use refugium_node::node::NodeState;
use refugium_node::reply::{self, Reason, Reply, TipCheck};
use serde_json::json;

use support::fake_http::Answer;
use support::{BALANCE, bci, bci_with, job, synced};

fn not_reachable(reason: &str) -> String {
    format!(
        "Refugium Wallet cannot reach Bitcoin Core: {reason}. Press Retry when Bitcoin Core is running."
    )
}

/// The reason of a NotReachable reply.
fn reason(r: &Reply) -> &Reason {
    match r {
        Reply::NotReachable { reason } => reason,
        other => panic!("not NotReachable: {other:?}"),
    }
}

/// U1's whole text (UI §4.2.1, D24-E15).
fn u1_text(path: &std::path::Path) -> String {
    format!(
        "Refugium Wallet cannot reach Bitcoin Core: there is no cookie file at {}. If Bitcoin Core is \
         not running on signet, start it with -signet and -server, then press Retry. If it \
         is running on signet but was started without -server (the Bitcoin Core app needs \
         -server, server=1 in its bitcoin.conf, or its option \"Enable RPC server\"), \
         restart it with that, then press Retry. If it is running on signet with -server, it \
         keeps its files in another folder: on the Node screen, put in Cookie file the file \
         signet/.cookie inside the folder it was started with (its -datadir), or the file \
         its -rpccookiefile names, then press Connect. A Bitcoin Core started with \
         -rpcpassword writes no cookie file, and Refugium Wallet signs in with the cookie file only \
         in this version.",
        path.display()
    )
}

#[test]
fn reply_r12_cookie_missing() {
    let mut h = synced("r12");
    std::fs::remove_file(&h.cookie).unwrap();
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![Answer::result(bci())],
    );
    assert_eq!(ran.sent, 0, "no request is sent");
    let r = ran.results[0].as_ref().unwrap_err();
    assert_eq!(
        *reason(r),
        Reason::U1 {
            path: h.cookie.clone()
        }
    );
    assert_eq!(r.text().unwrap(), u1_text(&h.cookie));
    assert_eq!(ran.ended(), Some(r), "the job ends");
    assert!(matches!(
        h.node.state(),
        NodeState::NotReachable(Reason::U1 { .. })
    ));
}

#[test]
fn reply_r12_cookie_unreadable_u1a() {
    use refugium_node::cookie::ReadKind;
    let mut h = synced("r12-u1a");
    std::fs::remove_file(&h.cookie).unwrap();
    std::fs::create_dir(&h.cookie).unwrap();
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![Answer::result(bci())],
    );
    assert_eq!(ran.sent, 0, "no request is sent");
    let r = ran.results[0].as_ref().unwrap_err();
    let Reason::U1a { path, error } = reason(r) else {
        panic!("not U1a: {r:?}");
    };
    assert_eq!(path, &h.cookie);
    assert_eq!(error.kind, ReadKind::Folder);
    let t = r.text().unwrap();
    assert!(
        t.ends_with(
            " This is a folder: Cookie file needs the file .cookie in the signet folder \
             inside the folder Bitcoin Core was started with (its -datadir). Put that file in \
             Cookie file, then press Connect."
        ),
        "{t}"
    );
    assert_eq!(ran.ended(), Some(r), "the job ends");
    assert!(matches!(
        h.node.state(),
        NodeState::NotReachable(Reason::U1a { .. })
    ));
}

#[test]
fn reply_r12_cookie_oversize_sends_nothing() {
    let mut h = synced("r12-oversize");
    std::fs::write(&h.cookie, "x".repeat(4097)).unwrap();
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![Answer::result(bci())],
    );
    assert_eq!(ran.sent, 0);
    assert!(matches!(
        ran.ended(),
        Some(Reply::NotReachable {
            reason: Reason::U1a { .. }
        })
    ));
}

#[test]
fn reply_r13_cookie_changed() {
    let mut h = synced("r13");
    std::fs::write(&h.cookie, "__cookie__:bbbb").unwrap();
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![Answer::result(bci())],
    );
    assert_eq!(ran.sent, 0, "no request is sent");
    let r = ran.results[0].as_ref().unwrap_err();
    assert_eq!(*reason(r), Reason::U7);
    assert_eq!(
        r.text().unwrap(),
        "Refugium Wallet cannot reach Bitcoin Core: Bitcoin Core has restarted since Refugium Wallet connected. \
         Press Retry when Bitcoin Core is running."
    );
    assert_eq!(ran.ended(), Some(r), "the job ends");
    assert!(
        ran.results[1..].iter().all(|x| x.is_err()),
        "it does not go on"
    );
    assert_eq!(*h.node.state(), NodeState::NotReachable(Reason::U7));
}

#[test]
fn reply_r1_http_401() {
    let mut h = synced("r1");
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![Answer::result(bci()), Answer::raw(401, "")],
    );
    let r = ran.results[1].as_ref().unwrap_err();
    assert_eq!(
        *reason(r),
        Reason::U5 {
            path: h.cookie.clone(),
            port: h.node.port_field().parse().unwrap()
        }
    );
    assert_eq!(
        r.text().unwrap(),
        format!(
            "Bitcoin Core at 127.0.0.1:{} refused the sign-in from the cookie file {}: check that the port belongs to the node that wrote this cookie file, then press Connect.",
            h.node.port_field(),
            h.cookie.display()
        )
    );
    assert_eq!(ran.ended(), Some(r));
    assert_eq!(ran.sent, 2, "the job ends at the 401");
    assert!(matches!(
        h.node.state(),
        NodeState::NotReachable(Reason::U5 { .. })
    ));
}

#[test]
fn reply_r2_warmup() {
    let mut h = synced("r2");
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![
            Answer::result(bci()),
            Answer::rpc_error(500, -28, "Loading wallet…"),
        ],
    );
    let r = ran.results[1].as_ref().unwrap_err();
    assert_eq!(
        *reason(r),
        Reason::U4 {
            message: "Loading wallet…".into()
        }
    );
    assert_eq!(
        r.text().unwrap(),
        not_reachable("Bitcoin Core is starting: Loading wallet…")
    );
    assert!(matches!(
        h.node.state(),
        NodeState::NotReachable(Reason::U4 { .. })
    ));
}

#[test]
fn reply_r3_wallet_not_found() {
    let mut h = synced("r3");
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![
            Answer::result(bci()),
            Answer::rpc_error(500, -18, "Requested wallet does not exist or is not loaded"),
        ],
    );
    let r = ran.results[1].as_ref().unwrap_err();
    assert_eq!(*reason(r), Reason::U6);
    assert_eq!(
        r.text().unwrap(),
        not_reachable("Bitcoin Core has not loaded this Refugium's wallet: it has restarted")
    );
    assert_eq!(*h.node.state(), NodeState::NotReachable(Reason::U6));
}

#[test]
fn reply_r3_run_wallet_call_stays_u6() {
    // R3: a run's -18 to any call but `loadwallet` is still U6 (only `loadwallet`'s is R8).
    let mut h = synced("r3-run");
    let ran = job(
        &mut h,
        JobKind::Run,
        &[Method::ListWallets, Method::GetWalletInfo],
        vec![
            Answer::result(json!([])),
            Answer::rpc_error(500, -18, "Requested wallet does not exist or is not loaded"),
        ],
    );
    assert_eq!(*reason(ran.results[1].as_ref().unwrap_err()), Reason::U6);
    assert_eq!(*h.node.state(), NodeState::NotReachable(Reason::U6));
}

#[test]
fn reply_r4_no_reply() {
    // A connection closed before a reply, on a Balance read and on a Build call.
    let mut h = synced("r4-closed");
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![Answer::result(bci()), Answer::Close],
    );
    let port = h.server.port();
    assert_eq!(
        *reason(ran.results[1].as_ref().unwrap_err()),
        Reason::U2 { port }
    );
    assert_eq!(
        *h.node.state(),
        NodeState::NotReachable(Reason::U2 { port })
    );
    let mut h = synced("r4-build");
    let ran = job(
        &mut h,
        JobKind::Build,
        &[Method::GetBlockchainInfo, Method::WalletCreateFundedPsbt],
        vec![Answer::result(bci()), Answer::Close],
    );
    let port = h.server.port();
    assert_eq!(
        *ran.results[1].as_ref().unwrap_err(),
        Reply::NotReachable {
            reason: Reason::U2 { port }
        },
        "a Build call with no reply is not NotBuilt"
    );
    // The connection refused.
    let mut h = synced("r4-refused");
    let port = h.server.port();
    h.server.stop();
    let ran = job(&mut h, JobKind::BalanceRead, &BALANCE, vec![]);
    let r = ran.results[0].as_ref().unwrap_err();
    assert_eq!(*reason(r), Reason::U2 { port });
    assert_eq!(
        r.text().unwrap(),
        not_reachable(&format!(
            "no node answers at 127.0.0.1:{port}. Start Bitcoin Core with -signet and -server, or correct the port"
        ))
    );
}

#[test]
fn reply_r4_http_503() {
    let mut h = synced("r4-503");
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![Answer::result(bci()), Answer::raw(503, "")],
    );
    let r = ran.results[1].as_ref().unwrap_err();
    assert_eq!(*reason(r), Reason::U3);
    assert_eq!(
        r.text().unwrap(),
        not_reachable("Bitcoin Core is shutting down")
    );
    assert_eq!(*h.node.state(), NodeState::NotReachable(Reason::U3));
    // A 503 whose body IS a JSON-RPC error is classified by that error
    // (FOLLOWUPS gui-plan-d23-r3 tests M-8): row R10 on a Balance read.
    let mut h = synced("r4-503-rpc");
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![Answer::result(bci()), Answer::rpc_error(503, -1, "busy")],
    );
    assert!(matches!(
        ran.results[1].as_ref().unwrap_err(),
        Reply::JobError {
            method: Method::GetWalletInfo,
            ..
        }
    ));
    assert_eq!(*h.node.state(), NodeState::Synced);
}

#[test]
fn reply_r6_already_loaded() {
    let mut h = synced("r6");
    let ran = job(
        &mut h,
        JobKind::Run,
        &[
            Method::ListWallets,
            Method::LoadWallet,
            Method::GetWalletInfo,
        ],
        vec![
            Answer::result(json!([])),
            Answer::rpc_error(500, -35, "Wallet \"w\" is already loaded."),
            Answer::result(json!({"walletname": "w"})),
        ],
    );
    assert_eq!(*ran.results[1].as_ref().unwrap_err(), Reply::GoOnAtItem4);
    assert!(ran.results[2].is_ok(), "the run goes on");
    assert_eq!(ran.ended(), None);
    assert_eq!(*h.node.state(), NodeState::Synced);
}

#[test]
fn reply_r8_core_refused() {
    let cases = [
        (
            "loadwallet cannot load the wallet",
            Method::LoadWallet,
            -18,
            "Wallet file could not be loaded.",
        ),
        (
            "loadwallet already loading",
            Method::LoadWallet,
            -4,
            "Wallet already loading.",
        ),
        (
            "importdescriptors rescanning",
            Method::ImportDescriptors,
            -4,
            "Wallet is currently rescanning. Abort existing rescan or wait.",
        ),
        (
            "rescanblockchain rescanning",
            Method::RescanBlockchain,
            -4,
            "Wallet is currently rescanning. Abort existing rescan or wait.",
        ),
        (
            "importdescriptors aborted",
            Method::ImportDescriptors,
            -1,
            "Rescan aborted by user.",
        ),
        (
            "rescanblockchain aborted",
            Method::RescanBlockchain,
            -1,
            "Rescan aborted.",
        ),
    ];
    let mut h = synced("r8");
    for (case, m, code, msg) in cases {
        let ran = job(
            &mut h,
            JobKind::Run,
            &[Method::ListWallets, m],
            vec![Answer::result(json!([])), Answer::rpc_error(500, code, msg)],
        );
        let r = ran.results[1].as_ref().unwrap_err();
        assert_eq!(
            *r,
            Reply::CoreRefused {
                method: m,
                message: msg.into()
            },
            "{case}"
        );
        assert_eq!(
            r.text().unwrap(),
            format!("Bitcoin Core refused {}: {msg}", m.name()),
            "{case}"
        );
        assert_eq!(ran.ended(), Some(r), "{case}: the run ends");
        assert_eq!(*h.node.state(), NodeState::Synced, "{case}");
    }
    // A body that is not a JSON-RPC reply gives the HTTP status.
    let ran = job(
        &mut h,
        JobKind::Run,
        &[Method::ListWallets, Method::ImportDescriptors],
        vec![Answer::result(json!([])), Answer::raw(500, "oops")],
    );
    match ran.results[1].as_ref().unwrap_err() {
        Reply::CoreRefused { method, message } => {
            assert_eq!(*method, Method::ImportDescriptors);
            assert!(message.contains("500"), "{message}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn reply_r9_not_built() {
    let mut h = synced("r9");
    let ran = job(
        &mut h,
        JobKind::Build,
        &[
            Method::GetBlockchainInfo,
            Method::WalletCreateFundedPsbt,
            Method::DecodePsbt,
        ],
        vec![
            Answer::result(bci()),
            Answer::rpc_error(500, -4, "Insufficient funds"),
        ],
    );
    let r = ran.results[1].as_ref().unwrap_err();
    assert_eq!(
        *r,
        Reply::NotBuilt {
            message: "Insufficient funds".into()
        }
    );
    assert_eq!(
        r.text().unwrap(),
        "Bitcoin Core refused: Insufficient funds"
    );
    assert_eq!(ran.ended(), Some(r));
    assert_eq!(ran.sent, 2, "decodepsbt is not sent");
    assert_eq!(*h.node.state(), NodeState::Synced);
    // A body that is not a JSON-RPC reply: the HTTP status.
    let ran = job(
        &mut h,
        JobKind::Build,
        &[Method::GetBlockchainInfo, Method::WalletCreateFundedPsbt],
        vec![Answer::result(bci()), Answer::raw(500, "oops")],
    );
    match ran.results[1].as_ref().unwrap_err() {
        Reply::NotBuilt { message } => assert!(message.contains("500"), "{message}"),
        other => panic!("{other:?}"),
    }
}

/// C3b item 3 (G2-W7): a `gettransaction` that fails (an RPC error, here) is a row R10 reply to its caller, but it
/// does not end the job: the call after it is sent and answered.
#[test]
fn canvas_c3b_g2_w7_gettransaction_failure_does_not_end_job() {
    let mut h = synced("c3b-gt");
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &[
            Method::GetBlockchainInfo,
            Method::GetWalletInfo,
            Method::GetTransaction,
            Method::GetBalances,
        ],
        vec![
            Answer::result(bci()),
            Answer::result(json!({})),
            Answer::rpc_error(500, -5, "Invalid or non-wallet transaction id"),
            Answer::result(json!({})),
        ],
    );
    assert!(
        matches!(
            ran.results[2],
            Err(Reply::JobError {
                method: Method::GetTransaction,
                ..
            })
        ),
        "{:?}",
        ran.results[2]
    );
    assert_eq!(ran.ended(), None, "the job goes on");
    assert!(ran.results[3].is_ok(), "the next call is sent");
}

#[test]
fn reply_r10_job_error() {
    // (job, the calls before the failing one, the failing call).
    let cases: Vec<(&str, JobKind, Vec<Method>)> = vec![
        (
            "Check's tip read",
            JobKind::Check,
            vec![Method::GetBlockchainInfo],
        ),
        (
            "Mint's tip read",
            JobKind::Mint,
            vec![Method::GetBlockchainInfo],
        ),
        (
            "Balance getwalletinfo",
            JobKind::BalanceRead,
            BALANCE[..2].to_vec(),
        ),
        (
            "Balance listunspent",
            JobKind::BalanceRead,
            BALANCE[..3].to_vec(),
        ),
        (
            "Balance getbalances",
            JobKind::BalanceRead,
            BALANCE.to_vec(),
        ),
        (
            "Receive deriveaddresses",
            JobKind::ReceiveRead,
            vec![Method::GetBlockchainInfo, Method::DeriveAddresses],
        ),
        (
            "Receive getreceivedbyaddress",
            JobKind::ReceiveRead,
            vec![
                Method::GetBlockchainInfo,
                Method::DeriveAddresses,
                Method::GetReceivedByAddress,
            ],
        ),
        (
            "Build validateaddress",
            JobKind::Build,
            vec![Method::GetBlockchainInfo, Method::ValidateAddress],
        ),
        (
            "Build getaddressinfo",
            JobKind::Build,
            vec![Method::GetBlockchainInfo, Method::GetAddressInfo],
        ),
        (
            "Build listunspent",
            JobKind::Build,
            vec![Method::GetBlockchainInfo, Method::ListUnspent],
        ),
        (
            "Build decodepsbt",
            JobKind::Build,
            vec![Method::GetBlockchainInfo, Method::DecodePsbt],
        ),
    ];
    let mut h = synced("r10");
    for (case, kind, calls) in cases {
        let failing = *calls.last().unwrap();
        let mut answers: Vec<Answer> = calls[..calls.len() - 1]
            .iter()
            .map(|m| {
                if *m == Method::GetBlockchainInfo {
                    Answer::result(bci())
                } else {
                    Answer::result(json!([]))
                }
            })
            .collect();
        let (code, msg) = if failing == Method::GetReceivedByAddress {
            (-5, "Invalid Bitcoin address")
        } else {
            (-1, "something failed")
        };
        answers.push(Answer::rpc_error(500, code, msg));
        let mut all = calls.clone();
        all.push(Method::GetBalances);
        let ran = job(&mut h, kind, &all, answers);
        let r = ran.results[calls.len() - 1].as_ref().unwrap_err();
        match r {
            Reply::JobError { method, text } => {
                assert_eq!(*method, failing, "{case}");
                let lead = format!("Bitcoin Core answered {} with an error: ", failing.name());
                assert!(text.starts_with(&lead), "{case}: {text}");
                assert!(
                    text.contains(&code.to_string()) && text.contains(msg),
                    "{case}: {text}"
                );
            }
            other => panic!("{case}: {other:?}"),
        }
        assert_eq!(ran.ended(), Some(r), "{case}: the job ends");
        assert_eq!(ran.sent, calls.len(), "{case}: no call after the error");
        assert_eq!(*h.node.state(), NodeState::Synced, "{case}: Synced stays");
    }
    // A body that is not a JSON-RPC reply gives the HTTP status.
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![Answer::result(bci()), Answer::raw(500, "oops")],
    );
    match ran.results[1].as_ref().unwrap_err() {
        Reply::JobError { text, .. } => assert!(text.contains("500"), "{text}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(*h.node.state(), NodeState::Synced);
}

#[test]
fn reply_r14_tip_check() {
    let kinds = [
        (JobKind::Check, "Check"),
        (JobKind::Mint, "Mint"),
        (JobKind::BalanceRead, "Recheck balance"),
        (JobKind::ReceiveRead, "Recheck balance"),
        (JobKind::Build, "Build PSBT"),
    ];
    let mut h = synced("r14");
    let now = support::NOW;
    for (kind, button) in kinds {
        let failing = [
            (
                TipCheck::Network,
                bci_with(json!({"chain": "main"})),
                format!(
                    "This node is on main, not signet. Start it with -signet, then press {button}."
                ),
            ),
            (
                TipCheck::Syncing,
                bci_with(json!({"blocks": 10, "headers": 20})),
                format!(
                    "Your node is still syncing (block 10 of 20). Press {button} when it has caught up."
                ),
            ),
            (
                TipCheck::TipOld,
                bci_with(json!({"time": now - 7201})),
                format!(
                    "Your node's newest block is more than 2 hours old. Check its connection to peers, then press {button}."
                ),
            ),
        ];
        for (check, reply, text) in failing {
            let ran = job(
                &mut h,
                kind,
                &[Method::GetBlockchainInfo, Method::GetWalletInfo],
                vec![Answer::result(reply)],
            );
            let r = ran.results[0].as_ref().unwrap_err();
            assert_eq!(
                *r,
                Reply::TipCheckFailed {
                    check,
                    text: text.clone()
                },
                "{kind:?} {check:?}"
            );
            assert_eq!(r.text().unwrap(), text);
            assert_eq!(ran.sent, 1, "{kind:?} {check:?}: only the tip read");
            assert_eq!(ran.ended(), Some(r));
            assert_eq!(*h.node.state(), NodeState::Synced, "{kind:?} {check:?}");
        }
        // A tip exactly 2 hours old passes.
        let ran = job(
            &mut h,
            kind,
            &[Method::GetBlockchainInfo],
            vec![Answer::result(bci_with(json!({"time": now - 7200})))],
        );
        assert!(ran.results[0].is_ok(), "{kind:?}: exactly 2 hours");
    }
    // Check reads the tip only on its first call. The later result belongs to the caller.
    let later = job(
        &mut h,
        JobKind::Check,
        &[Method::GetBlockchainInfo, Method::GetBlockchainInfo],
        vec![
            Answer::result(bci_with(json!({"time": now}))),
            Answer::result(bci_with(json!({"chain": "main"}))),
        ],
    );
    assert_eq!(later.sent, 2);
    assert!(later.results.iter().all(Result::is_ok));
    // A run's first call is listwallets and gets no tip check.
    let ran = job(
        &mut h,
        JobKind::Run,
        &[Method::ListWallets, Method::GetBlockchainInfo],
        vec![
            Answer::result(json!([])),
            Answer::result(bci_with(json!({"chain": "main"}))),
        ],
    );
    assert!(ran.results.iter().all(|r| r.is_ok()), "a run: no tip check");
}

#[test]
fn reply_r11_result_used() {
    let mut h = synced("r11");
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![
            Answer::result(bci()),
            Answer::result(json!({"walletname": "w", "scanning": false})),
            Answer::result(json!([])),
            Answer::result(json!({"mine": {"trusted": 0.00010000}})),
        ],
    );
    assert!(ran.results.iter().all(|r| r.is_ok()));
    assert!(ran.results[1].as_ref().unwrap().contains("\"walletname\""));
    assert!(ran.results[3].as_ref().unwrap().contains("0.0001"));
    assert_eq!(ran.ended(), None);
    assert_eq!(*h.node.state(), NodeState::Synced);
}

#[test]
fn reply_first_matching_row() {
    let mut h = synced("first-row");
    // -35 (R6's error) to a run's importdescriptors: R8.
    let ran = job(
        &mut h,
        JobKind::Run,
        &[Method::ListWallets, Method::ImportDescriptors],
        vec![
            Answer::result(json!([])),
            Answer::rpc_error(500, -35, "Wallet \"w\" is already loaded."),
        ],
    );
    assert!(matches!(
        ran.results[1].as_ref().unwrap_err(),
        Reply::CoreRefused {
            method: Method::ImportDescriptors,
            ..
        }
    ));
    // ... and to a Balance read's getwalletinfo: R10.
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![
            Answer::result(bci()),
            Answer::rpc_error(500, -35, "Wallet \"w\" is already loaded."),
        ],
    );
    assert!(matches!(
        ran.results[1].as_ref().unwrap_err(),
        Reply::JobError {
            method: Method::GetWalletInfo,
            ..
        }
    ));
    // -18 to walletcreatefundedpsbt: R3, not R9.
    let ran = job(
        &mut h,
        JobKind::Build,
        &[Method::GetBlockchainInfo, Method::WalletCreateFundedPsbt],
        vec![
            Answer::result(bci()),
            Answer::rpc_error(500, -18, "Requested wallet does not exist or is not loaded"),
        ],
    );
    assert_eq!(*reason(ran.results[1].as_ref().unwrap_err()), Reason::U6);
    // HTTP 401 to walletcreatefundedpsbt: R1, not R9 (a fresh Connect first:
    // the -18 above left Node not reachable).
    let mut h = synced("first-row-401");
    let ran = job(
        &mut h,
        JobKind::Build,
        &[Method::GetBlockchainInfo, Method::WalletCreateFundedPsbt],
        vec![Answer::result(bci()), Answer::raw(401, "")],
    );
    assert!(matches!(
        reason(ran.results[1].as_ref().unwrap_err()),
        Reason::U5 { .. }
    ));
}

/// Added row (STOP 3a and 3c, PROVISIONAL,
/// `design/agent-reports/gui-d23-2-stops-decided.md`): rows R8, R9 and R10
/// write the HTTP status as `HTTP <status>` and an RPC error as its code, a
/// space, its message; a tip read whose result lacks a field is R10 at HTTP 200.
#[test]
fn stop_3_reply_detail_forms() {
    let mut h = synced("stop-3-forms");
    // R8, a body that is not a JSON-RPC reply.
    let ran = job(
        &mut h,
        JobKind::Run,
        &[Method::ListWallets, Method::ImportDescriptors],
        vec![Answer::result(json!([])), Answer::raw(500, "oops")],
    );
    assert_eq!(
        ran.results[1].as_ref().unwrap_err().text().unwrap(),
        "Bitcoin Core refused importdescriptors: HTTP 500"
    );
    // R9, a body that is not a JSON-RPC reply.
    let ran = job(
        &mut h,
        JobKind::Build,
        &[Method::GetBlockchainInfo, Method::WalletCreateFundedPsbt],
        vec![Answer::result(bci()), Answer::raw(500, "oops")],
    );
    assert_eq!(
        ran.results[1].as_ref().unwrap_err().text().unwrap(),
        "Bitcoin Core refused: HTTP 500"
    );
    // R10, an RPC error: its code, a space, its message.
    let ran = job(
        &mut h,
        JobKind::ReceiveRead,
        &[
            Method::GetBlockchainInfo,
            Method::DeriveAddresses,
            Method::GetReceivedByAddress,
        ],
        vec![
            Answer::result(bci()),
            Answer::result(json!([])),
            Answer::rpc_error(500, -5, "Invalid Bitcoin address"),
        ],
    );
    assert_eq!(
        ran.results[2].as_ref().unwrap_err().text().unwrap(),
        "Bitcoin Core answered getreceivedbyaddress with an error: -5 Invalid Bitcoin address."
    );
    // R10, a body that is not a JSON-RPC reply.
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![Answer::result(bci()), Answer::raw(500, "oops")],
    );
    assert_eq!(
        ran.results[1].as_ref().unwrap_err().text().unwrap(),
        "Bitcoin Core answered getwalletinfo with an error: HTTP 500."
    );
    // R10 at HTTP 200: a tip read whose result lacks `headers`.
    let mut no_headers = bci();
    no_headers.as_object_mut().unwrap().remove("headers");
    let ran = job(
        &mut h,
        JobKind::Check,
        &[Method::GetBlockchainInfo],
        vec![Answer::result(no_headers)],
    );
    assert_eq!(
        ran.results[0].as_ref().unwrap_err().text().unwrap(),
        "Bitcoin Core answered getblockchaininfo with an error: HTTP 200."
    );
    assert_eq!(*h.node.state(), NodeState::Synced);
}

/// Which errors say that the chain moved while it was read (SPEC_no_trace 4.1).
#[test]
fn nt_not_in_chain() {
    let rpc = |code, message: &str| Failure::Rpc {
        code,
        message: message.to_owned(),
    };
    for method in [Method::GetBlockHash, Method::GetDescriptorActivity] {
        for (code, message, moved) in [
            (-8, "Block is not in main chain", true),
            (-8, "Block height out of range", true),
            (-5, "Block not found", true),
            (-5, "Block is not in main chain", false),
            (-8, "Block not found", false),
            (-8, "Invalid parameter", false),
        ] {
            let failure = rpc(code, message);
            assert_eq!(
                reply::not_in_chain(method, &failure),
                moved,
                "{code} {message}"
            );
        }
        assert!(!reply::not_in_chain(method, &Failure::NoReply));
    }
    for method in [Method::GetBlockHeader, Method::GetTxOut] {
        assert!(!reply::not_in_chain(method, &rpc(-5, "Block not found")));
    }
}
