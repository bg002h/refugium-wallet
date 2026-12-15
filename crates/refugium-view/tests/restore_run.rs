//! Plan lane D23, D23-5, `restore_run.rs`: UI spec §12.1's table "Step 6's
//! run state", one test per row (E1 to E9, E11 to E14, E18, E20, E22 to E26,
//! E29, E30, E33, E34), the session facts and two journeys. Each test sets
//! the row's Before, applies its Event, and asserts its After, its screen and
//! text, the session facts, and steps 5 and 6's results; one case per
//! alternative of its Before and Event, named in each assertion message, and
//! one case where its Before does not hold ("violated").
//!
//! Step 5 runs on a constructed outcome of the restore set (`SetApi`: the set
//! id and the export mr 922027fe gives; `restore_watch.rs` runs the real mr).
//! A Balance read, a Receive read and a Build are fake jobs here (their models
//! are D23-6's and D23-7's): their effect is asserted as the machine's output
//! value (`RestoreModel::amounts`).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod watch_support;

use std::time::Duration;

use refugium_node::core::{Failure, Method};
use refugium_node::fake::{Event, ScriptedCore};
use refugium_node::job::{JobKind, JobRun, RUN_WAITS_LINE};
use refugium_node::node::{Node, NodeState};
use refugium_node::reply::{Reason, Reply};
use refugium_view::create::CreateModel;
use refugium_view::mr_panel;
use refugium_view::restore::{self, Amounts, RestoreModel, Step5State, Step6State};
use serde_json::{Value, json};
use watch_support::*;

const Z: Duration = Duration::ZERO;

fn labels(s: &restore::Step6) -> Vec<&'static str> {
    s.actions.iter().map(|a| a.label).collect()
}

fn watch_action(m: &RestoreModel, node: &Node) -> restore::Action {
    let s = m.step6(node, Z);
    assert_eq!(s.state, Step6State::Ready);
    assert_eq!(labels(&s), ["Watch this Refugium"]);
    s.actions[0].clone()
}

fn imports(sc: &ScriptedCore) -> Vec<usize> {
    sc.events()
        .into_iter()
        .filter_map(|e| match e {
            Event::Call {
                method: Method::ImportDescriptors,
                params,
                ..
            } => params[0].as_array().map(Vec::len),
            _ => None,
        })
        .collect()
}

/// Steps 5 and 6's results are cleared, as row E1: no step 5 result, step 6
/// "Watch this Refugium" disabled, no kept results.
fn assert_cleared(case: &str, m: &RestoreModel, node: &Node) {
    let s5 = m.step5(node);
    assert_eq!(s5.state, Step5State::WaitsForCheck, "{case}: step 5");
    assert!(s5.panels.is_empty(), "{case}: step 5's panels");
    assert_eq!(s5.set_id, None, "{case}");
    assert!(m.kept(node).is_none(), "{case}: kept results");
    let w = watch_action(m, node);
    assert!(!w.gate.enabled, "{case}: Watch this Refugium");
}

/// The run's last call failed so.
fn fail_or_reply(sc: &ScriptedCore, method: Method, r: Result<Value, Failure>) {
    match r {
        Ok(v) => sc.reply(method, v),
        Err(f) => sc.fail(method, f),
    };
}

fn import_failed(sc: &ScriptedCore) {
    listed(sc);
    items_4_5(sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(
        Method::ImportDescriptors,
        json!([{ "success": false, "error": { "code": -5, "message": "no" } }]),
    );
}

fn refuse(code: i64, message: &str) -> Failure {
    Failure::Rpc {
        code,
        message: message.to_owned(),
    }
}

// ---- E1 ---------------------------------------------------------------------------

#[test]
fn run_e01_input_change_clears_results() {
    for case in ["a card line", "a plate entry", "a seat check"] {
        let (mut m, node, _sc) = watching_fast();
        match case {
            "a card line" => assert!(!m.edit_card(&CARD.to_uppercase())),
            "a plate entry" => assert!(!m.edit_plate(1, &format!("@1={}", PLATE1.to_uppercase()))),
            _ => assert!(!m.edit_seat_check(1, "")),
        }
        assert_cleared(case, &m, &node);
        assert_eq!(
            m.amounts(&node),
            Amounts::CheckAgain,
            "{case}: §12.2's check-again text"
        );
        assert_eq!(m.session_setup(), Some(SET_ID), "{case}: unchanged");
        assert!(m.scanned(&node), "{case}: \"scanned\" unchanged");
    }
    // Violated: a job runs, the fields are disabled (row E2).
    let (m, mut node, _sc) = watching_fast();
    let t = node.begin_job(JobKind::BalanceRead).unwrap();
    let g = m.inputs_gate(&node);
    assert!(!g.enabled, "violated: fields disabled while a job runs");
    assert_eq!(g.reason.as_deref(), Some(JobKind::BalanceRead.line()));
    node.abandon(t);
    assert!(m.kept(&node).is_some(), "violated: nothing cleared");
}

// ---- E2, E3 -----------------------------------------------------------------------

/// Steps 1 to 4 while `kind` runs: fields disabled, with `line`.
fn assert_open_disabled(case: &str, m: &mut RestoreModel, node: &Node, kind: JobKind, line: &str) {
    for n in 1..=4u8 {
        assert!(m.open_step(n), "{case}: the rail opens step {n}");
        assert_eq!(m.current_step(), n);
        let g = m.inputs_gate(node);
        assert!(!g.enabled, "{case}: step {n}'s fields");
        assert_eq!(g.reason.as_deref(), Some(line), "{case}: step {n}");
        assert!(!node.can_connect(), "{case}: step 1's Connect and Retry");
        assert_eq!(node.job_line(), Some(line), "{case}: step 1's fields");
        assert_eq!(node.running(), Some(kind), "{case}: the job runs on");
        // The flow's own Back to the same step.
        assert!(m.open_step(n + 1));
        assert!(m.back(), "{case}: Back from step {}", n + 1);
        assert_eq!(m.current_step(), n, "{case}: Back opens step {n}");
        assert!(!m.inputs_gate(node).enabled, "{case}: Back to step {n}");
        assert_eq!(node.running(), Some(kind));
    }
}

#[test]
fn run_e02_open_step_during_job_disabled() {
    let (mut m, mut node, sc) = watching_fast();
    let mut c = create_example();
    for kind in [
        JobKind::Check,
        JobKind::Run,
        JobKind::Mint,
        JobKind::BalanceRead,
        JobKind::ReceiveRead,
        JobKind::Build,
        JobKind::Connect,
    ] {
        let case = format!("{kind:?} runs");
        match kind {
            JobKind::Check => {
                let call = m.begin_check(&mut node).unwrap();
                assert_open_disabled(&case, &mut m, &node, kind, kind.line());
                sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
                let mut core = sc.clone();
                let done = big(|| restore::run_check(call, &mut core, &CLOCK, &SetApi::restore()));
                m.finish_check(&mut node, done);
                sc.clear();
            }
            JobKind::Run => {
                listed(&sc);
                let go = sc.hold();
                items_4_5(&sc, &desc_texts(&descriptors()));
                let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
                live.wait_call(&sc, Method::GetWalletInfo, &mut m, Z);
                assert_open_disabled(&case, &mut m, &node, kind, kind.line());
                go.send(()).unwrap();
                live.finish(&mut m, &mut node, Z);
                assert_eq!(
                    m.step6(&node, Z).state,
                    Step6State::Watching,
                    "{case}: unchanged"
                );
            }
            JobKind::Mint => {
                let call = c.begin_mint(&mut node).unwrap();
                assert_open_disabled(&case, &mut m, &node, kind, kind.line());
                call.abandon(&mut node);
            }
            JobKind::Connect => {
                let t = node.begin_connect(&resolve).unwrap();
                assert_open_disabled(&case, &mut m, &node, kind, kind.line());
                node.abandon(t);
            }
            _ => {
                let t = node.begin_job(kind).unwrap();
                assert_open_disabled(&case, &mut m, &node, kind, kind.line());
                node.abandon(t);
            }
        }
    }
    // A run waiting at item 3's screen: it waits for that screen's answer;
    // step 6 shows the screen again when opened.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    to_screen(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::WalletFile);
    let calls = sc.calls().len();
    // Nothing runs while it waits, so the Run's line says what the holder
    // does next (D24-E5, walk1 M-2).
    assert_open_disabled(
        "a run at item 3's screen",
        &mut m,
        &node,
        JobKind::Run,
        RUN_WAITS_LINE,
    );
    assert!(m.open_step(6));
    let s = m.step6(&node, Z);
    assert_eq!(s.state, Step6State::WalletFile, "the screen again");
    assert_eq!(s.lines, [WALLET_FILE, WALLET_FILE_NEXT]);
    assert_eq!(sc.calls().len(), calls, "no call while it waits");
    // Violated: no job runs (row E3): the fields are enabled.
    assert!(m.back_at_wallet_file(&mut node));
    assert_eq!(node.job_line(), None, "the run ended: no line");
    assert!(m.open_step(3));
    assert!(m.inputs_gate(&node).enabled, "violated: no job");
}

#[test]
fn run_e03_open_step_no_job() {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    for n in 1..=6u8 {
        assert!(m.open_step(n), "step {n}");
        assert_eq!(m.current_step(), n);
        assert!(m.inputs_gate(&node).enabled, "step {n}: fields enabled");
        assert!(node.can_connect(), "step {n}");
    }
    check_fast(&mut m, &mut node, &sc);
    // Step 6 with no run since step 5's results: "Watch this Refugium".
    assert!(m.open_step(6));
    let w = watch_action(&m, &node);
    assert!(w.gate.enabled, "no run yet: {:?}", w.gate.reason);
    // After a run: its state.
    import_failed(&sc);
    watch(&mut m, &mut node, &sc);
    assert!(m.open_step(2));
    assert!(m.open_step(6));
    let s = m.step6(&node, Z);
    assert_eq!(s.state, Step6State::ImportFailed, "the latest run's state");
    assert_eq!(labels(&s), ["Try again"]);
    // A new Check: no run has started since step 5's results.
    check_fast(&mut m, &mut node, &sc);
    assert!(m.open_step(6));
    let w = watch_action(&m, &node);
    assert!(w.gate.enabled, "after a new Check");
    // Violated: a job runs (row E2): disabled.
    let t = node.begin_job(JobKind::ReceiveRead).unwrap();
    assert!(!m.inputs_gate(&node).enabled, "violated");
    node.abandon(t);
}

// ---- E4, E5, E29 --------------------------------------------------------------------

#[test]
fn run_e04_check() {
    // Without earlier results.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    let call = m.begin_check(&mut node).unwrap();
    let s5 = m.step5(&node);
    assert_eq!(s5.state, Step5State::Working, "without: a Check running");
    assert_eq!(s5.text, Some(mr_panel::WORKING));
    assert!(!m.inputs_gate(&node).enabled, "without: row E2 meanwhile");
    sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
    let mut core = sc.clone();
    let done = big(|| restore::run_check(call, &mut core, &CLOCK, &SetApi::restore()));
    m.finish_check(&mut node, done);
    sc.clear();
    assert_eq!(m.step5(&node).state, Step5State::Checked, "without");
    assert!(m.kept(&node).is_none(), "without: no kept results");

    // With earlier results (kept results of 34 descriptors): this Check's
    // export gives 4. Step 5's results are replaced when it ends; the kept
    // results are unchanged until row E5.
    let (mut m, mut node, sc) = watching_fast();
    let call = m.begin_check(&mut node).unwrap();
    assert_eq!(m.step5(&node).state, Step5State::Working, "with");
    sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
    let mut core = sc.clone();
    let done = big(|| restore::run_check(call, &mut core, &CLOCK, &SetApi::restore().first(4)));
    m.finish_check(&mut node, done);
    sc.clear();
    let s5 = m.step5(&node);
    assert_eq!(s5.state, Step5State::Checked, "with");
    assert_eq!(
        m.kept(&node).unwrap().descriptors.len(),
        34,
        "with: kept results unchanged"
    );
    assert_eq!(
        m.amounts(&node),
        Amounts::Watching,
        "with: Balance keeps the kept results"
    );
    listed(&sc);
    items_4_5(&sc, &desc_texts(&descriptors()[..4]));
    watch(&mut m, &mut node, &sc);
    assert_eq!(
        m.kept(&node).unwrap().descriptors.len(),
        4,
        "row E5 replaces them"
    );

    // Violated: not Synced (Check disabled); a job runs (disabled).
    let (mut node, _sc) = connected();
    let m = restore_set();
    connect_not_reachable(&mut node);
    assert!(!m.check_gate(&node).enabled, "violated: not Synced");
    let (mut node, _sc) = connected();
    let t = node.begin_job(JobKind::Build).unwrap();
    let g = m.check_gate(&node);
    assert!(!g.enabled, "violated: a job runs");
    assert_eq!(g.reason.as_deref(), Some(JobKind::Build.line()));
    node.abandon(t);
}

#[test]
fn run_e05_watch_this_setup() {
    for (tied, api) in [
        ("Checked", SetApi::restore()),
        ("Checked, not every seat tied", SetApi::restore().untied()),
    ] {
        for setup in [
            "no session's setup yet",
            "step 5's set id is the session's setup",
        ] {
            let case = format!("{tied}, {setup}");
            let (mut node, sc) = connected();
            let mut m = restore_set();
            let first = setup != "no session's setup yet";
            if first {
                check_fast(&mut m, &mut node, &sc);
                script_import_run(&sc);
                watch(&mut m, &mut node, &sc);
                assert_eq!(m.session_setup(), Some(SET_ID));
            }
            check_other(&mut m, &mut node, &sc, &api);
            let want = if tied == "Checked" {
                Step5State::Checked
            } else {
                Step5State::NotEveryTied
            };
            assert_eq!(m.step5(&node).state, want, "{case}");
            let w = watch_action(&m, &node);
            assert!(w.gate.enabled, "{case}: {:?}", w.gate.reason);
            let before = sc.calls().len();
            let go = sc.hold();
            if first {
                script_watching_run(&sc);
            } else {
                script_rescan_run(&sc);
            }
            let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
            live.wait_call(&sc, Method::ListWallets, &mut m, Z);
            assert_eq!(
                node.running(),
                Some(JobKind::Run),
                "{case}: a run in progress"
            );
            assert_eq!(
                calls_from(&sc, before),
                [Method::ListWallets],
                "{case}: at item 2"
            );
            assert_eq!(m.step6(&node, Z).state, Step6State::InProgress, "{case}");
            let kept = m.kept(&node).expect("kept results");
            assert_eq!(kept.set_id, SET_ID, "{case}");
            assert_eq!(kept.wallet, N, "{case}: on the N step 5's set id names");
            assert_eq!(kept.descriptors, descriptors(), "{case}: step 5's results");
            go.send(()).unwrap();
            live.finish(&mut m, &mut node, Z);
            assert_eq!(m.step6(&node, Z).state, Step6State::Watching, "{case}");
            assert_eq!(m.session_setup(), Some(SET_ID), "{case}");
        }
    }
    // Violated: another set id (row E29); not Synced; a job runs; Nothing to watch.
    let (mut m, mut node, sc) = watching_fast();
    check_other(&mut m, &mut node, &sc, &SetApi::other(2));
    assert!(!m.watch_gate(&node).enabled, "violated: another set id");
    assert!(m.begin_watch(&mut node).is_err());
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    connect_not_reachable(&mut node);
    assert!(!m.watch_gate(&node).enabled, "violated: not Synced");
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    let t = node.begin_job(JobKind::BalanceRead).unwrap();
    let g = m.watch_gate(&node);
    assert!(!g.enabled, "violated: a job runs");
    assert_eq!(g.reason.as_deref(), Some(JobKind::BalanceRead.line()));
    node.abandon(t);
    check_at(&mut m, &mut node, &sc, &SetApi::other(0), TIP_HEIGHT);
    assert_eq!(m.step5(&node).state, Step5State::NothingToWatch);
    assert!(!m.watch_gate(&node).enabled, "violated: Nothing to watch");
}

#[test]
fn run_e29_other_setup() {
    for (case, api) in [
        ("Checked", SetApi::other(2)),
        ("Checked, not every seat tied", SetApi::other(2).untied()),
    ] {
        let (mut m, mut node, sc) = watching_fast();
        let kept = m.kept(&node).unwrap();
        check_other(&mut m, &mut node, &sc, &api);
        assert_eq!(
            m.step5(&node).set_id.as_deref(),
            Some(OTHER_ID),
            "{case}: step 5's results are this Check's"
        );
        let g = m.watch_gate(&node);
        assert!(!g.enabled, "{case}");
        assert_eq!(
            g.reason,
            Some(one_setup("2137a84b")),
            "{case}: the one-setup text"
        );
        let w = watch_action(&m, &node);
        assert_eq!(w.gate, g, "{case}: on step 6");
        assert!(m.begin_watch(&mut node).is_err(), "{case}: no run");
        assert_eq!(
            m.kept(&node),
            Some(kept.clone()),
            "{case}: they cannot become kept results"
        );
        assert_eq!(m.session_setup(), Some(SET_ID), "{case}");
    }
    // Violated: the same set id: enabled.
    let (mut m, mut node, sc) = watching_fast();
    check_fast(&mut m, &mut node, &sc);
    assert!(m.watch_gate(&node).enabled, "violated: the same set id");
}

// ---- E6 to E9, E30 ---------------------------------------------------------------------

#[test]
fn run_e06_try_again_retry_kept_results() {
    for case in ["Try again", "Retry", "Check again"] {
        let (mut node, sc) = connected();
        let mut m = restore_set();
        check_fast(&mut m, &mut node, &sc);
        match case {
            "Try again" => import_failed(&sc),
            "Retry" => {
                listed(&sc);
                sc.fail(Method::GetWalletInfo, refuse(-4, "Wallet already loading."));
            }
            _ => {
                listed(&sc);
                sc.reply(Method::GetWalletInfo, walletinfo(0));
                sc.reply(
                    Method::GetWalletInfo,
                    json!({ "walletname": N, "private_keys_enabled": false, "descriptors": true,
                            "txcount": 0, "scanning": { "duration": 5, "progress": 0.5 } }),
                );
            }
        }
        watch(&mut m, &mut node, &sc);
        let s = m.step6(&node, Z);
        assert_eq!(labels(&s), [case], "{case}");
        assert!(s.actions[0].gate.enabled, "{case}");
        // A newer Check whose export gives 4 descriptors: step 5's latest
        // results, not the kept results.
        check_other(&mut m, &mut node, &sc, &SetApi::restore().first(4));
        assert!(m.again_gate(&node).enabled, "{case}");
        let before = sc.calls().len();
        script_import_run(&sc);
        again(&mut m, &mut node, &sc);
        assert_eq!(
            calls_from(&sc, before)[0],
            Method::ListWallets,
            "{case}: from item 2"
        );
        assert_eq!(
            imports(&sc).last(),
            Some(&34),
            "{case}: the kept results' 34 descriptors"
        );
        assert_eq!(m.step6(&node, Z).state, Step6State::Watching, "{case}");
    }
    // Violated: no kept results (after row E1); a job runs.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    import_failed(&sc);
    watch(&mut m, &mut node, &sc);
    assert!(m.again_gate(&node).enabled);
    let t = node.begin_job(JobKind::ReceiveRead).unwrap();
    let g = m.again_gate(&node);
    assert!(!g.enabled, "violated: a job runs");
    assert_eq!(g.reason.as_deref(), Some(JobKind::ReceiveRead.line()));
    node.abandon(t);
    m.edit_seat_check(1, "");
    assert!(!m.again_gate(&node).enabled, "violated: no kept results");
    assert!(m.begin_again(&mut node).is_err());
}

#[test]
fn run_e07_create_the_wallet() {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    to_screen(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::WalletFile);
    assert_eq!(node.job_line(), Some(RUN_WAITS_LINE), "waiting (D24-E5)");
    let before = sc.calls().len();
    create(&sc);
    items_4_5(&sc, &[]);
    import_all(&sc, 34);
    // "Create the wallet": the run goes on, with the Run's own line.
    let live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_create_the_wallet(n));
    assert_eq!(node.job_line(), Some(JobKind::Run.line()), "going on");
    live.finish(&mut m, &mut node, Z);
    let calls = calls_from(&sc, before);
    assert_eq!(
        calls[..2],
        [Method::CreateWallet, Method::GetWalletInfo],
        "createwallet, then item 4"
    );
    assert_eq!(m.step6(&node, Z).state, Step6State::Watching);
    // The screen is not shown again this session.
    check_fast(&mut m, &mut node, &sc);
    to_screen(&sc);
    create(&sc);
    items_4_5(&sc, &desc_texts(&descriptors()));
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::Watching, "no screen");
    // Violated: not at item 3's screen.
    let mut core = sc.clone();
    assert!(
        m.create_the_wallet(&mut node, &mut core, &CLOCK, Z)
            .is_err(),
        "violated"
    );
}

#[test]
fn run_e08_back_at_wallet_file_screen() {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    to_screen(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::WalletFile);
    let events = sc.events().len();
    assert!(m.back_at_wallet_file(&mut node));
    assert_eq!(sc.events().len(), events, "no call, no wallet");
    assert_eq!(node.running(), None, "no run");
    let w = watch_action(&m, &node);
    assert!(w.gate.enabled, "Watch this Refugium again, enabled");
    assert_eq!(
        m.step5(&node).state,
        Step5State::Checked,
        "step 5's state stays"
    );
    assert!(m.kept(&node).is_none(), "no longer kept results");
    assert_eq!(m.amounts(&node), Amounts::CheckAgain);
    assert_eq!(m.session_setup(), None, "no session's setup");
    // Row E5 again shows the screen again: no wallet was created.
    to_screen(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::WalletFile);
    assert!(
        m.kept(&node).is_some(),
        "row E5 made them kept results again"
    );
    assert!(m.back_at_wallet_file(&mut node));
    // Violated: not at item 3's screen.
    assert!(!m.back_at_wallet_file(&mut node), "violated");
}

#[test]
fn run_e09_wallet_unusable() {
    for (case, keys, desc) in [
        ("private_keys_enabled true", true, true),
        ("descriptors false", false, false),
    ] {
        let (mut node, sc) = connected();
        let mut m = restore_set();
        check_fast(&mut m, &mut node, &sc);
        listed(&sc);
        sc.reply(
            Method::GetWalletInfo,
            json!({ "walletname": N, "private_keys_enabled": keys, "descriptors": desc,
                    "scanning": false, "txcount": 0 }),
        );
        watch(&mut m, &mut node, &sc);
        let s = m.step6(&node, Z);
        assert_eq!(s.state, Step6State::WalletUnusable, "{case}");
        assert_eq!(s.lines, [unusable(N)], "{case}");
        assert_eq!(node.running(), None, "{case}: no run");
        assert_eq!(
            m.step5(&node).state,
            Step5State::Checked,
            "{case}: unchanged"
        );
        assert!(m.kept(&node).is_some(), "{case}: unchanged");
        assert_eq!(
            m.amounts(&node),
            Amounts::RunEnded(Step6State::WalletUnusable),
            "{case}"
        );
    }
    // Violated: a usable wallet goes on to item 5.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    script_rescan_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::Watching, "violated");
}

#[test]
fn run_e30_scanning() {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    listed(&sc);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(
        Method::GetWalletInfo,
        json!({ "walletname": N, "private_keys_enabled": false, "descriptors": true,
                "txcount": 0, "scanning": { "duration": 30, "progress": 0.2 } }),
    );
    watch(&mut m, &mut node, &sc);
    let s = m.step6(&node, Z);
    assert_eq!(s.state, Step6State::Scanning);
    assert_eq!(s.lines, [scanning(20)]);
    assert_eq!(labels(&s), ["Check again"]);
    assert_eq!(node.running(), None, "no run: nothing waits for the scan");
    assert_eq!(sc.calls().last(), Some(&Method::GetWalletInfo));
    assert!(m.kept(&node).is_some(), "unchanged");
    // Violated: `scanning` false, item 5 goes on.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    script_rescan_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert!(sc.calls().contains(&Method::ListDescriptors), "violated");
}

// ---- E11 to E14 --------------------------------------------------------------------------

/// A run on N holding every descriptor, "scanned" not held: Watching with the
/// rescan offer and no `rescanblockchain` (item 5a, row E11; rescan ruling
/// 2026-10-21).
fn assert_offers(case: &str, m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    assert!(!m.scanned(node), "{case}: \"scanned\" does not hold");
    assert!(m.watch_gate(node).enabled, "{case}");
    let before = sc.calls().len();
    script_watching_run(sc);
    watch(m, node, sc);
    assert!(
        !calls_from(sc, before).contains(&Method::RescanBlockchain),
        "{case}: no rescan by itself"
    );
    let s = m.step6(node, Z);
    assert_eq!(s.state, Step6State::Watching, "{case}");
    assert_eq!(s.lines, [OFFER], "{case}: the offer");
    assert!(s.amber, "{case}: in amber");
    assert_eq!(labels(&s), ["Rescan the chain"], "{case}");
    assert!(s.continue_enabled, "{case}: Continue enabled");
    assert_eq!(m.amounts(node), Amounts::Watching, "{case}");
    assert_eq!(m.session_setup(), Some(SET_ID), "{case}");
    assert!(!m.scanned(node), "{case}: unchanged");
}

#[test]
fn run_e11_offer_no_rescan() {
    // "scanned" not held at session start (a wallet from an earlier session).
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    assert_offers("session start", &mut m, &mut node, &sc);

    // After row E14 cleared it (an import that failed; its descriptors were added).
    let (mut m, mut node, sc) = watching_fast();
    check_fast(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &desc_texts(&descriptors())[1..]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(
        Method::ImportDescriptors,
        json!([{ "success": false, "error": { "code": -1, "message": "Rescan aborted by user." } }]),
    );
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::ImportFailed);
    check_fast(&mut m, &mut node, &sc);
    assert_offers("after row E14", &mut m, &mut node, &sc);

    // Violated: "scanned" held (row E12), also after row E18 then Retry
    // (rescan ruling 2026-10-21: row E18 leaves it).
    for case in ["held", "after row E18"] {
        let (mut m, mut node, sc) = watching_fast();
        if case == "after row E18" {
            fake_job(
                &mut node,
                &sc,
                JobKind::BalanceRead,
                Method::GetBlockchainInfo,
                Err(Failure::NoReply),
            )
            .unwrap_err();
            reconnect(&mut node);
        }
        check_fast(&mut m, &mut node, &sc);
        script_watching_run(&sc);
        watch(&mut m, &mut node, &sc);
        assert!(
            !sc.calls().contains(&Method::RescanBlockchain),
            "violated, {case}"
        );
        assert!(
            m.step6(&node, Z).lines.is_empty(),
            "violated, {case}: no offer"
        );
    }
}

#[test]
fn run_e12_watching_scanned() {
    let (mut m, mut node, sc) = watching_fast();
    check_fast(&mut m, &mut node, &sc);
    let before = sc.calls().len();
    script_watching_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(
        calls_from(&sc, before),
        [
            Method::ListWallets,
            Method::GetWalletInfo,
            Method::GetWalletInfo,
            Method::ListDescriptors
        ],
        "no rescanblockchain"
    );
    let s = m.step6(&node, Z);
    assert_eq!(s.state, Step6State::Watching);
    assert!(s.continue_enabled);
    assert!(m.scanned(&node));
    assert!(s.lines.is_empty(), "no offer");
    assert!(s.actions.is_empty(), "no button");
    // Violated: not held (a new session): row E11 offers; still no rescan.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    script_watching_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert!(!sc.calls().contains(&Method::RescanBlockchain), "violated");
    assert_eq!(m.step6(&node, Z).lines, [OFFER], "violated: the offer");
}

#[test]
fn run_e13_end_without_error() {
    for case in [
        "an import (items 6 and 7)",
        "item 5c's pass (items 5c and 7)",
    ] {
        let (mut node, sc) = connected();
        let mut m = restore_set();
        check_fast(&mut m, &mut node, &sc);
        if case.starts_with("an import") {
            script_import_run(&sc);
            watch(&mut m, &mut node, &sc);
        } else {
            // The offer (row E11), then "Rescan the chain" (rows E35, E36).
            script_watching_run(&sc);
            watch(&mut m, &mut node, &sc);
            script_rescan_run(&sc);
            rescan_now(&mut m, &mut node, &sc);
        }
        let s = m.step6(&node, Z);
        assert_eq!(s.state, Step6State::Watching, "{case}");
        assert!(m.scanned(&node), "{case}: \"scanned\" set");
        assert_eq!(
            m.step5(&node).state,
            Step5State::Checked,
            "{case}: unchanged"
        );
        assert!(m.kept(&node).is_some(), "{case}");
        assert_eq!(m.amounts(&node), Amounts::Watching, "{case}");
        assert_eq!(node.running(), None, "{case}: no run");
    }
    // Violated: an error ends it (row E22): no Watching, "scanned" not set.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    script_watching_run(&sc);
    watch(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &desc_texts(&descriptors()));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.fail(Method::RescanBlockchain, refuse(-1, "Rescan aborted."));
    rescan_now(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::CoreRefused, "violated");
    assert!(!m.scanned(&node), "violated");
}

#[test]
fn run_e14_import_failed() {
    let (mut m, mut node, sc) = watching_fast();
    assert!(m.scanned(&node));
    check_fast(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &desc_texts(&descriptors())[1..]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(
        Method::ImportDescriptors,
        json!([{ "success": false, "error": { "code": -5, "message": "no" } }]),
    );
    watch(&mut m, &mut node, &sc);
    let s = m.step6(&node, Z);
    assert_eq!(s.state, Step6State::ImportFailed);
    assert_eq!(s.lines, [IMPORT_FAILED, "no"]);
    assert_eq!(labels(&s), ["Try again"]);
    assert!(!m.scanned(&node), "\"scanned\" stays cleared");
    assert!(m.kept(&node).is_some(), "unchanged");
    assert_eq!(
        m.amounts(&node),
        Amounts::RunEnded(Step6State::ImportFailed)
    );
    // Violated: every entry `success` true: Watching.
    let (mut m, mut node, sc) = watching_fast();
    check_fast(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &desc_texts(&descriptors())[1..]);
    import_all(&sc, 1);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::Watching, "violated");
}

// ---- E18 ---------------------------------------------------------------------------------

fn reply_rows() -> [(&'static str, Failure, Reason); 6] {
    [
        (
            "R1",
            Failure::Http { status: 401 },
            Reason::U5 {
                path: resolve(),
                port: 38332,
            },
        ),
        (
            "R2",
            refuse(-28, "Loading banlist…"),
            Reason::U4 {
                message: "Loading banlist…".to_owned(),
            },
        ),
        (
            "R3",
            refuse(-18, "Requested wallet does not exist or is not loaded"),
            Reason::U6,
        ),
        ("R4", Failure::NoReply, Reason::U2 { port: 38332 }),
        (
            "R12",
            Failure::CookieMissing,
            Reason::U1 { path: resolve() },
        ),
        ("R13", Failure::CookieChanged, Reason::U7),
    ]
}

fn assert_e18(
    case: &str,
    m: &RestoreModel,
    c: &CreateModel,
    node: &Node,
    reason: &Reason,
    scanned: bool,
) {
    assert_eq!(
        node.state(),
        &NodeState::NotReachable(reason.clone()),
        "{case}"
    );
    assert_eq!(node.running(), None, "{case}: the job has ended");
    // Rescan ruling 2026-10-21: row E18 leaves "scanned"; a run's import
    // has cleared it when it started.
    assert_eq!(m.scanned(node), scanned, "{case}: \"scanned\"");
    assert_eq!(
        m.session_setup(),
        Some(SET_ID),
        "{case}: the session's setup unchanged"
    );
    assert_cleared(case, m, node);
    assert_ne!(m.step6(node, Z).state, Step6State::Watching, "{case}");
    assert_eq!(m.amounts(node), Amounts::NodeText(reason.text()), "{case}");
    assert!(c.minted().is_some(), "{case}: a Minted card stays");
}

#[test]
fn run_e18_node_not_reachable() {
    for job in [
        JobKind::Check,
        JobKind::Run,
        JobKind::Mint,
        JobKind::BalanceRead,
        JobKind::ReceiveRead,
        JobKind::Build,
    ] {
        for (row, failure, reason) in reply_rows() {
            let case = format!("{job:?}, row {row}");
            let (mut m, mut node, sc) = watching_fast();
            let mut c = create_example();
            mint(&mut c, &mut node, &sc, "aaaaaaaaaaaaaaaa");
            assert!(m.scanned(&node));
            match job {
                JobKind::Check => {
                    sc.fail(Method::GetBlockchainInfo, failure);
                    let mut core = sc.clone();
                    big(|| m.check(&mut node, &mut core, &CLOCK, &SetApi::restore())).unwrap();
                    assert_eq!(
                        m.step5(&node).interrupted,
                        None,
                        "{case}: a Check gives none"
                    );
                }
                JobKind::Run => {
                    // Its item 2 call, before item 6 would clear "scanned".
                    sc.fail(Method::ListWallets, failure);
                    watch(&mut m, &mut node, &sc);
                }
                JobKind::Mint => {
                    sc.fail(Method::GetBlockchainInfo, failure);
                    let mut core = sc.clone();
                    big(|| c.mint(&mut node, &mut core, &CLOCK, &MintApi("bbbbbbbbbbbbbbbb")))
                        .unwrap();
                    assert_eq!(
                        c.minted().map(|v| v.set_id.as_str()),
                        Some("aaaaaaaaaaaaaaaa"),
                        "{case}"
                    );
                }
                _ => {
                    fake_job(&mut node, &sc, job, Method::GetBlockchainInfo, Err(failure))
                        .unwrap_err();
                }
            }
            sc.clear();
            assert_e18(&case, &m, &c, &node, &reason, true);
        }
    }
    // A run's cookie read after item 7 (rows R12 and R13): item 6 has
    // already cleared "scanned", so it is not set and there is no Watching.
    for (row, failure, reason) in [
        (
            "R12",
            Failure::CookieMissing,
            Reason::U1 { path: resolve() },
        ),
        ("R13", Failure::CookieChanged, Reason::U7),
    ] {
        let case = format!("a run's cookie read after item 7, row {row}");
        let (mut m, mut node, sc) = watching_fast();
        let mut c = create_example();
        mint(&mut c, &mut node, &sc, "aaaaaaaaaaaaaaaa");
        check_fast(&mut m, &mut node, &sc);
        listed(&sc);
        items_4_5(&sc, &desc_texts(&descriptors())[1..]);
        import_all_to_cookie(&sc, 1);
        sc.cookie_check(Err(failure));
        watch(&mut m, &mut node, &sc);
        assert_e18(&case, &m, &c, &node, &reason, false);
    }
    // Violated: a Connect's check 2 gets no reply: the checks table (row N3)
    // gives Node not reachable, and row E25 clears.
    let (mut m, mut node, _sc) = watching_fast();
    let sc = ScriptedCore::new();
    sc.cookie("__cookie__:bbbb");
    node.connect_with(&sc.factory(), &CLOCK, &resolve).unwrap();
    assert_eq!(
        node.state(),
        &NodeState::NotReachable(Reason::U2 { port: 38332 }),
        "violated"
    );
    assert!(m.scanned(&node), "violated: row E25 leaves \"scanned\"");
    assert!(m.kept(&node).is_none(), "violated: row E25");
    assert!(m.open_step(5));
}

// ---- E20, E22, E23 --------------------------------------------------------------------------

#[test]
fn run_e20_r6_loaded() {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    let before = sc.calls().len();
    sc.reply(Method::ListWallets, json!([]));
    sc.reply(Method::ListWalletDir, json!({ "wallets": [{ "name": N }] }));
    sc.fail(
        Method::LoadWallet,
        refuse(-35, &format!("Wallet \"{N}\" is already loaded.")),
    );
    items_4_5(&sc, &desc_texts(&descriptors()));
    watch(&mut m, &mut node, &sc);
    assert_eq!(
        calls_from(&sc, before)[2..4],
        [Method::LoadWallet, Method::GetWalletInfo],
        "-35: item 4 next"
    );
    assert_eq!(m.step6(&node, Z).state, Step6State::Watching);
    // Violated: -35 to importdescriptors is row R8: Core refused (row E22).
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.fail(Method::ImportDescriptors, refuse(-35, "x"));
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::CoreRefused, "violated");
}

#[test]
fn run_e22_r8_core_refused() {
    for (method, failure) in [
        (Method::ListWallets, refuse(-1, "listwallets failed")),
        (Method::LoadWallet, refuse(-4, "Wallet already loading.")),
        (
            Method::ImportDescriptors,
            refuse(
                -4,
                "Wallet is currently rescanning. Abort existing rescan or wait.",
            ),
        ),
        (Method::RescanBlockchain, refuse(-1, "Rescan aborted.")),
    ] {
        let case = format!("row R8 to {}", method.name());
        let (mut node, sc) = connected();
        let mut m = restore_set();
        check_fast(&mut m, &mut node, &sc);
        let message = match &failure {
            Failure::Rpc { message, .. } => message.clone(),
            _ => unreachable!(),
        };
        match method {
            Method::ListWallets => sc.fail(Method::ListWallets, failure),
            Method::LoadWallet => {
                sc.reply(Method::ListWallets, json!([]));
                sc.reply(Method::ListWalletDir, json!({ "wallets": [{ "name": N }] }));
                sc.fail(Method::LoadWallet, failure)
            }
            Method::ImportDescriptors => {
                listed(&sc);
                items_4_5(&sc, &[]);
                sc.reply(Method::GetWalletInfo, walletinfo(0));
                sc.fail(Method::ImportDescriptors, failure)
            }
            _ => {
                // Item 5c's rescan: the offer first, then "Rescan the
                // chain" (rescan ruling 2026-10-21).
                script_watching_run(&sc);
                watch(&mut m, &mut node, &sc);
                listed(&sc);
                items_4_5(&sc, &desc_texts(&descriptors()));
                sc.reply(Method::GetWalletInfo, walletinfo(0));
                sc.fail(Method::RescanBlockchain, failure)
            }
        };
        if method == Method::RescanBlockchain {
            rescan_now(&mut m, &mut node, &sc);
        } else {
            watch(&mut m, &mut node, &sc);
        }
        let s = m.step6(&node, secs(600));
        assert_eq!(s.state, Step6State::CoreRefused, "{case}");
        assert_eq!(
            s.lines,
            [format!("Bitcoin Core refused {}: {message}", method.name())],
            "{case}"
        );
        assert_eq!(labels(&s), ["Retry"], "{case}");
        assert!(
            s.elapsed.is_empty(),
            "{case}: the elapsed-time display stops"
        );
        assert_eq!(node.running(), None, "{case}: no run");
        assert_eq!(node.state(), &NodeState::Synced, "{case}");
        assert!(m.kept(&node).is_some(), "{case}: kept; Retry uses them");
        assert_eq!(sc.calls().last(), Some(&method), "{case}: no further call");
    }
    // Violated: an R8-class error to a Check's tip read is row R10 (row E24).
    let (mut node, sc) = connected();
    let mut m = restore_set();
    sc.fail(Method::GetBlockchainInfo, refuse(-1, "x"));
    let mut core = sc.clone();
    big(|| m.check(&mut node, &mut core, &CLOCK, &SetApi::restore())).unwrap();
    assert_eq!(node.state(), &NodeState::Synced, "violated");
    assert!(
        m.step5(&node).interrupted.is_some(),
        "violated: row R10's text"
    );
}

#[test]
fn run_e23_r11_result_used() {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    let before = sc.calls().len();
    listed(&sc);
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(1));
    sc.reply(Method::ImportDescriptors, import_ok(34));
    sc.reply(Method::GetWalletInfo, walletinfo(2));
    sc.reply(Method::RescanBlockchain, rescan_ok());
    sc.reply(Method::GetWalletInfo, walletinfo(2));
    observe_empty(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(
        calls_from(&sc, before),
        [
            Method::ListWallets,
            Method::GetWalletInfo,
            Method::GetWalletInfo,
            Method::ListDescriptors,
            Method::GetBlockHash,
            Method::GetBlockHeader,
            Method::GetWalletInfo,
            Method::ImportDescriptors,
            Method::GetWalletInfo,
            Method::RescanBlockchain,
            Method::GetWalletInfo,
            Method::GetBlockchainInfo,
            Method::ListSinceBlock,
            Method::GetBlockHash,
            Method::GetBlockHeader,
        ],
        "each item's reply used once, the next item runs"
    );
    assert_eq!(m.step6(&node, Z).state, Step6State::Watching);
    // Violated: row R11 to a non-run job (row E26): the job's own.
    let (m, mut node, sc) = watching_fast();
    fake_job(
        &mut node,
        &sc,
        JobKind::BalanceRead,
        Method::GetBlockchainInfo,
        Ok(tip_reply(TIP_HEIGHT, TIP_TIME)),
    )
    .unwrap();
    assert_eq!(m.step6(&node, Z).state, Step6State::Watching, "violated");
}

// ---- E24, E34, E33 ---------------------------------------------------------------------------

/// The tip-reading jobs other than a run, each with its first call failing so.
fn tip_job_fails(
    job: JobKind,
    m: &mut RestoreModel,
    c: &mut CreateModel,
    node: &mut Node,
    sc: &ScriptedCore,
    reply: Result<Value, Failure>,
    api: &SetApi,
) -> String {
    fail_or_reply(sc, Method::GetBlockchainInfo, reply);
    let text = match job {
        JobKind::Check => {
            let mut core = sc.clone();
            big(|| m.check(node, &mut core, &CLOCK, api)).unwrap();
            m.step5(node).interrupted.expect("the row's text").text
        }
        JobKind::Mint => {
            let mut core = sc.clone();
            big(|| c.mint(node, &mut core, &CLOCK, &MintApi("bbbbbbbbbbbbbbbb"))).unwrap();
            c.job_text().expect("the row's text").to_owned()
        }
        _ => {
            let t = node.begin_job(job).unwrap();
            let mut core = sc.clone();
            let mut run = JobRun::new(&t, &mut core, &CLOCK);
            let r = run.call(None, Method::GetBlockchainInfo, vec![]);
            let end = run.end();
            node.finish_job(t, end);
            r.unwrap_err().text().unwrap()
        }
    };
    sc.clear();
    text
}

fn assert_job_ended_synced(
    case: &str,
    job: JobKind,
    m: &RestoreModel,
    c: &CreateModel,
    node: &Node,
) {
    assert_eq!(
        node.state(),
        &NodeState::Synced,
        "{case}: the node state stays Synced"
    );
    assert_eq!(node.running(), None, "{case}: the job has ended");
    match job {
        JobKind::Check => assert!(m.check_gate(node).enabled, "{case}: Check enabled again"),
        JobKind::Mint => assert!(c.mint_gate(node).enabled, "{case}: Mint enabled again"),
        _ => {}
    }
    assert!(m.scanned(node), "{case}: unchanged");
    assert!(m.kept(node).is_some(), "{case}: unchanged");
    assert_eq!(m.session_setup(), Some(SET_ID), "{case}");
    assert_eq!(m.amounts(node), Amounts::Watching, "{case}");
}

#[test]
fn run_e24_r10_job_error() {
    for job in [
        JobKind::Check,
        JobKind::Mint,
        JobKind::BalanceRead,
        JobKind::ReceiveRead,
        JobKind::Build,
    ] {
        let case = format!("row R10 to {job:?}'s call");
        let (mut m, mut node, sc) = watching_fast();
        let mut c = create_example();
        mint(&mut c, &mut node, &sc, "aaaaaaaaaaaaaaaa");
        let text = tip_job_fails(
            job,
            &mut m,
            &mut c,
            &mut node,
            &sc,
            Err(refuse(-1, "boom")),
            &SetApi::other(2),
        );
        assert_eq!(
            text, "Bitcoin Core answered getblockchaininfo with an error: -1 boom.",
            "{case}"
        );
        assert_job_ended_synced(&case, job, &m, &c, &node);
        if job == JobKind::Check {
            // With earlier results: step 5's state and results from before
            // this Check; this Check's set id (another's) not shown.
            let s5 = m.step5(&node);
            assert_eq!(s5.state, Step5State::Checked, "{case}");
            assert_eq!(s5.set_id.as_deref(), Some(SET_ID), "{case}: from before");
            let i = s5.interrupted.unwrap();
            assert_eq!(
                i.verify.call,
                restore::Call::Verify,
                "{case}: verify's panel, then the text"
            );
            assert!(
                !s5.panels
                    .iter()
                    .any(|p| p.stdout.iter().any(|l| l.contains(OTHER_ID)))
            );
        }
    }
    // A Check without earlier results.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    let mut c = create_example();
    tip_job_fails(
        JobKind::Check,
        &mut m,
        &mut c,
        &mut node,
        &sc,
        Err(refuse(-1, "boom")),
        &SetApi::restore(),
    );
    let s5 = m.step5(&node);
    assert_eq!(
        s5.state,
        Step5State::WaitsForCheck,
        "without earlier results"
    );
    assert_eq!(s5.set_id, None, "this Check's Set id not shown");
    assert_eq!(s5.card_digest, None);
    assert!(s5.interrupted.is_some());
    // Violated: an R10-class error to a run's call is row R8 (row E22).
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    listed(&sc);
    sc.fail(Method::GetWalletInfo, refuse(-1, "boom"));
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::CoreRefused, "violated");
}

#[test]
fn run_e34_r14_tip_check() {
    for (job, button) in [
        (JobKind::Check, "Check"),
        (JobKind::Mint, "Mint"),
        (JobKind::BalanceRead, "Recheck balance"),
        (JobKind::ReceiveRead, "Recheck balance"),
        (JobKind::Build, "Build PSBT"),
    ] {
        for (check, reply, want) in [
            (
                "check 5",
                chain_info("test", TIP_HEIGHT, TIP_HEIGHT, NOW, TIP_TIME),
                format!(
                    "This node is on test, not signet. Start it with -signet, then press {button}."
                ),
            ),
            (
                "check 6",
                chain_info("signet", TIP_HEIGHT, TIP_HEIGHT + 100, NOW, TIP_TIME),
                format!(
                    "Your node is still syncing (block 324700 of 324800). Press {button} when it has caught up."
                ),
            ),
            (
                "check 7",
                chain_info("signet", TIP_HEIGHT, TIP_HEIGHT, NOW - 7_201, TIP_TIME),
                format!(
                    "Your node's newest block is more than 2 hours old. Check its connection to peers, then press {button}."
                ),
            ),
        ] {
            let case = format!("{job:?}, {check}");
            let (mut m, mut node, sc) = watching_fast();
            let mut c = create_example();
            mint(&mut c, &mut node, &sc, "aaaaaaaaaaaaaaaa");
            let text = tip_job_fails(
                job,
                &mut m,
                &mut c,
                &mut node,
                &sc,
                Ok(reply),
                &SetApi::restore(),
            );
            assert_eq!(text, want, "{case}");
            assert_job_ended_synced(&case, job, &m, &c, &node);
        }
    }
    // Violated: a tip exactly 2 hours old passes.
    let (mut m, mut node, sc) = watching_fast();
    sc.reply(
        Method::GetBlockchainInfo,
        chain_info("signet", TIP_HEIGHT, TIP_HEIGHT, NOW - 7_200, TIP_TIME),
    );
    let mut core = sc.clone();
    big(|| m.check(&mut node, &mut core, &CLOCK, &SetApi::restore())).unwrap();
    assert_eq!(m.step5(&node).interrupted, None, "violated: 2 hours passes");
    assert_eq!(m.step5(&node).state, Step5State::Checked);
}

/// A fake Build: its tip read passes, then `method` gets `failure`.
fn fake_build(node: &mut Node, sc: &ScriptedCore, method: Method, failure: Failure) -> Reply {
    let t = node.begin_job(JobKind::Build).unwrap();
    sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
    sc.fail(method, failure);
    let mut core = sc.clone();
    let mut run = JobRun::new(&t, &mut core, &CLOCK);
    run.call(None, Method::GetBlockchainInfo, vec![]).unwrap();
    let r = run.call(Some(N), method, vec![]).unwrap_err();
    let end = run.end();
    node.finish_job(t, end);
    sc.clear();
    r
}

#[test]
fn run_e33_r9_not_built() {
    let (m, mut node, sc) = watching_fast();
    let r = fake_build(
        &mut node,
        &sc,
        Method::WalletCreateFundedPsbt,
        refuse(-4, "Insufficient funds"),
    );
    assert_eq!(
        r,
        Reply::NotBuilt {
            message: "Insufficient funds".to_owned()
        }
    );
    assert_eq!(
        r.text().as_deref(),
        Some("Bitcoin Core refused: Insufficient funds")
    );
    assert_eq!(
        node.running(),
        None,
        "the Build ends: Build PSBT enabled again"
    );
    assert_eq!(node.state(), &NodeState::Synced);
    assert!(m.scanned(&node), "unchanged");
    assert!(m.kept(&node).is_some(), "unchanged");
    // Violated: an R9-class error to decodepsbt is row R10 (row E24).
    let (_m, mut node, sc) = watching_fast();
    let r = fake_build(
        &mut node,
        &sc,
        Method::DecodePsbt,
        refuse(-22, "TX decode failed"),
    );
    assert!(matches!(r, Reply::JobError { .. }), "violated: {r:?}");
}

// ---- E25, E26 ------------------------------------------------------------------------------

#[test]
fn run_e25_connect() {
    for way in ["the Node screen's Connect", "a node state's Retry"] {
        for gives in ["Synced", "Node not reachable"] {
            let case = format!("{way}, giving {gives}");
            let (mut m, mut node, _sc) = watching_fast();
            assert!(m.scanned(&node));
            assert!(m.open_step(5));
            if gives == "Synced" {
                reconnect(&mut node);
            } else {
                connect_not_reachable(&mut node);
            }
            assert!(
                m.scanned(&node),
                "{case}: \"scanned\" stays (rescan ruling 2026-10-21)"
            );
            assert_eq!(m.session_setup(), Some(SET_ID), "{case}: unchanged");
            assert_cleared(&case, &m, &node);
            if gives == "Synced" {
                assert_eq!(m.current_step(), 5, "{case}: the open step's own state");
                assert_eq!(
                    m.step5(&node).state,
                    Step5State::WaitsForCheck,
                    "{case}: waits for Check"
                );
                assert_eq!(
                    m.amounts(&node),
                    Amounts::CheckAgain,
                    "{case}: the check-again text"
                );
            } else {
                assert!(matches!(m.amounts(&node), Amounts::NodeText(_)), "{case}");
            }
        }
    }
    // Violated: a job runs: Connect and Retry disabled.
    let (_m, mut node, _sc) = watching_fast();
    let t = node.begin_job(JobKind::BalanceRead).unwrap();
    assert!(!node.can_connect(), "violated");
    assert!(node.begin_connect(&resolve).is_err(), "violated");
    node.abandon(t);
}

#[test]
fn run_e26_r11_no_run() {
    for job in [
        JobKind::Check,
        JobKind::Mint,
        JobKind::BalanceRead,
        JobKind::ReceiveRead,
        JobKind::Build,
    ] {
        let case = format!("row R11 to {job:?}'s call");
        let (mut m, mut node, sc) = watching_fast();
        let kept = m.kept(&node);
        let mut c = create_example();
        match job {
            JobKind::Check => {
                check_fast(&mut m, &mut node, &sc);
                assert_eq!(m.step5(&node).state, Step5State::Checked, "{case}: used");
            }
            JobKind::Mint => {
                mint(&mut c, &mut node, &sc, "aaaaaaaaaaaaaaaa");
            }
            _ => {
                fake_job(
                    &mut node,
                    &sc,
                    job,
                    Method::GetBlockchainInfo,
                    Ok(tip_reply(TIP_HEIGHT, TIP_TIME)),
                )
                .unwrap();
            }
        }
        assert!(m.scanned(&node), "{case}: \"scanned\" unchanged");
        assert_eq!(m.kept(&node), kept, "{case}: kept results unchanged");
        assert_eq!(
            m.amounts(&node),
            Amounts::Watching,
            "{case}: the latest run still Watching"
        );
    }
    // Violated: row R11 to a run's call (row E23): the run goes on.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    script_watching_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::Watching, "violated");
}

// ---- the session facts, one setup, journeys ------------------------------------------------

#[test]
fn run_facts_session() {
    // Not held at session start.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    assert!(!m.scanned(&node), "session start");
    assert_eq!(m.session_setup(), None, "session start");
    check_fast(&mut m, &mut node, &sc);
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert!(m.scanned(&node), "row E13 sets it");
    assert_eq!(m.session_setup(), Some(SET_ID), "the first run past item 4");

    // The session's setup is never cleared: rows E1, E8, E18, E25.
    for case in ["E1", "E8", "E18", "E25"] {
        let (mut m, mut node, sc) = watching_fast();
        match case {
            "E1" => {
                m.edit_seat_check(0, "");
            }
            "E8" => {
                check_fast(&mut m, &mut node, &sc);
                to_screen(&sc);
                watch(&mut m, &mut node, &sc);
                assert!(m.back_at_wallet_file(&mut node));
            }
            "E18" => {
                fake_job(
                    &mut node,
                    &sc,
                    JobKind::ReceiveRead,
                    Method::GetBlockchainInfo,
                    Err(Failure::NoReply),
                )
                .unwrap_err();
            }
            _ => reconnect(&mut node),
        }
        assert_eq!(m.session_setup(), Some(SET_ID), "row {case}");
    }

    // "scanned" cleared at item 6's first call, from "scanned" held; rows
    // E18 and E25 leave it (rescan ruling 2026-10-21).
    let (mut m, mut node, sc) = watching_fast();
    check_fast(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &desc_texts(&descriptors())[1..]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    let go = sc.hold();
    sc.reply(Method::ImportDescriptors, import_ok(1));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    observe_empty(&sc);
    let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
    live.wait_call(&sc, Method::ImportDescriptors, &mut m, Z);
    assert!(!m.scanned(&node), "item 6's first call");
    go.send(()).unwrap();
    live.finish(&mut m, &mut node, Z);
    assert!(m.scanned(&node), "set again by row E13");
    let (m, mut node, sc) = watching_fast();
    fake_job(
        &mut node,
        &sc,
        JobKind::Build,
        Method::GetBlockchainInfo,
        Err(Failure::CookieChanged),
    )
    .unwrap_err();
    assert!(m.scanned(&node), "row E18 leaves it");
    let (m, mut node, _sc) = watching_fast();
    reconnect(&mut node);
    assert!(m.scanned(&node), "row E25 leaves it");
    // One set of facts for the session: a Check of another setup changes neither.
    let (mut m, mut node, sc) = watching_fast();
    check_other(&mut m, &mut node, &sc, &SetApi::other(2));
    assert!(m.scanned(&node), "another setup's Check");
    assert_eq!(m.session_setup(), Some(SET_ID));
}

#[test]
fn run_one_setup_mint_free() {
    let (mut node, sc) = connected();
    let mut c = create_example();
    // A Mint (set id A) before any run: no session's setup.
    mint(&mut c, &mut node, &sc, "aaaaaaaaaaaaaaaa");
    let mut m = restore_set();
    assert_eq!(m.session_setup(), None, "a Mint sets none");
    // A Check and "Watch this Refugium" of set id B: allowed; B is the session's setup.
    check_fast(&mut m, &mut node, &sc);
    assert!(m.watch_gate(&node).enabled, "B allowed after a Mint of A");
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.session_setup(), Some(SET_ID));
    // A Mint of set id C: allowed; the session's setup stays B.
    assert!(c.mint_gate(&node).enabled, "Mint allowed");
    mint(&mut c, &mut node, &sc, "cccccccccccccccc");
    assert_eq!(m.session_setup(), Some(SET_ID), "stays B");
    assert_eq!(m.step6(&node, Z).state, Step6State::Watching);
}

#[test]
fn run_journey_seat_checks_then_restart() {
    // "Checked, not every seat tied", "Watch this Refugium", Watching (row E13).
    let (mut node, sc) = connected();
    let mut m = restore_set_untied();
    check_other(&mut m, &mut node, &sc, &SetApi::restore().untied());
    assert_eq!(m.step5(&node).state, Step5State::NotEveryTied);
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert!(m.scanned(&node));
    // Seat checks added (row E1, which leaves "scanned").
    for s in [SC0, SC1] {
        let i = m.add_seat_check();
        m.edit_seat_check(i, s);
    }
    assert!(m.kept(&node).is_none(), "E1");
    assert!(m.scanned(&node), "E1 leaves it");
    // Core restarts before Check: the Check's tip read meets row R13 (E18).
    sc.fail(Method::GetBlockchainInfo, Failure::CookieChanged);
    let mut core = sc.clone();
    big(|| m.check(&mut node, &mut core, &CLOCK, &SetApi::restore())).unwrap();
    sc.clear();
    assert_eq!(node.state(), &NodeState::NotReachable(Reason::U7));
    assert!(m.scanned(&node), "E18 leaves it (rescan ruling 2026-10-21)");
    // Retry, Check and "Watch this Refugium": Watching, no rescan, no offer
    // (item 5b, row E12).
    reconnect(&mut node);
    check_fast(&mut m, &mut node, &sc);
    assert_eq!(m.step5(&node).state, Step5State::Checked);
    let before = sc.calls().len();
    script_watching_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert!(
        !calls_from(&sc, before).contains(&Method::RescanBlockchain),
        "JR-21: no rescan"
    );
    let s = m.step6(&node, Z);
    assert_eq!(s.state, Step6State::Watching, "JR-21");
    assert!(s.lines.is_empty(), "JR-21: no offer");
}

#[test]
fn run_journey_seat_checks_same_setup() {
    let (mut node, sc) = connected();
    let mut m = restore_set_untied();
    check_other(&mut m, &mut node, &sc, &SetApi::restore().untied());
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::Watching);
    for s in [SC0, SC1] {
        let i = m.add_seat_check();
        m.edit_seat_check(i, s);
    }
    check_fast(&mut m, &mut node, &sc);
    assert_eq!(
        m.step5(&node).set_id.as_deref(),
        Some(SET_ID),
        "the same set id"
    );
    assert!(m.watch_gate(&node).enabled, "row E5");
    let before = sc.calls().len();
    script_watching_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Z).state, Step6State::Watching, "row E12");
    let calls = calls_from(&sc, before);
    assert!(!calls.contains(&Method::RescanBlockchain), "no rescan");
    assert!(
        !calls.contains(&Method::ImportDescriptors),
        "nothing missing"
    );
    assert!(m.scanned(&node));
}
