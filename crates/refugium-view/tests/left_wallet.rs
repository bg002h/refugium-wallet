//! A job belongs to the wallet it was started for. Each kind of job is started here, another
//! wallet is opened while it runs, and then the job ends: nothing of it shows in the wallet open
//! now or goes into its records, and the node is free again. Every kind has its control: the same
//! end counts when the wallet stayed open. (The wallet page's Continue has its row in
//! `screens_plan.rs`, a Mint with real files in `save_file.rs`, the windows in mr-gui.)
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod balance_support;
mod send_support;
mod watch_support;

use std::time::Duration;

use balance_support::*;
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::job::JobKind;
use refugium_node::node::Node;
use refugium_view::balance::BalanceModel;
use refugium_view::create::{self, CreateModel, PathLine};
use refugium_view::restore::{Amounts, RestoreModel, run_check, run_watch};
use refugium_view::saveload::format::Record;
use send_support::*;
use watch_support::*;

/// Another wallet's card over the restore set's two keys (`scan_public_kit.rs`).
const OTHER_CARD: &str =
    "mr1ppgqs30yd2rzqqgl74anyqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmkjra00f9wjrukv";

/// What the other wallet's file holds.
fn other() -> Vec<Record> {
    model(OTHER_CARD, &[], &[]).to_draft()
}

/// The other wallet is opened from its file, when `left`.
fn open_other(m: &mut RestoreModel, left: bool) {
    if left {
        assert!(m.from_draft(&other()));
    }
}

/// The wallet open now is the other one, as its file holds it, and nothing says it is watched.
fn untouched(what: &str, m: &RestoreModel, node: &Node) {
    assert_eq!(m.to_draft(), other(), "{what}: the open wallet's records");
    assert_ne!(m.amounts(node), Amounts::Watching, "{what}");
    assert_eq!(m.step5(node).set_id, None, "{what}");
    assert_eq!(node.running(), None, "{what}: the node is free");
}

#[test]
fn left_wallet_check() {
    for left in [false, true] {
        let (mut node, sc) = connected();
        let mut m = restore_set();
        let call = m.begin_check(&mut node).unwrap();
        open_other(&mut m, left);
        sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
        let done = run_check(call, &mut sc.clone(), &CLOCK, &SetApi::restore());
        m.finish_check(&mut node, done);
        if left {
            untouched("Check", &m, &node);
        } else {
            assert!(m.step5(&node).state.watchable());
        }
    }
}

/// The run's end: to Watching, or to the wallet-file screen (`screen`), which nobody can answer
/// once the wallet is left.
fn run(left: bool, screen: bool) -> (RestoreModel, Node, ScriptedCore) {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_fast(&mut m, &mut node, &sc);
    let call = m.begin_watch(&mut node).unwrap();
    open_other(&mut m, left);
    if screen {
        to_screen(&sc);
    } else {
        script_import_run(&sc);
    }
    let mut progress = Vec::new();
    let done = run_watch(call, &mut sc.clone(), &CLOCK, &mut |p| progress.push(p));
    for p in progress {
        m.run_progress(p, Duration::ZERO);
    }
    m.finish_run(&mut node, done);
    (m, node, sc)
}

#[test]
fn left_wallet_scan() {
    let (m, node, _) = run(false, false);
    assert_eq!(m.amounts(&node), Amounts::Watching);
    assert!(m.wallet_state().is_some_and(|w| w.birth.is_some()));
    let (m, node, _) = run(true, false);
    untouched("a scan", &m, &node);

    let (_, node, _) = run(false, true);
    assert_eq!(node.running(), Some(JobKind::Run), "it waits for an answer");
    let (m, node, _) = run(true, true);
    untouched("a run at the wallet-file screen", &m, &node);
}

/// The catch-up, the rescan and "Nothing is missing" change the held wallet's own state: a wallet
/// that is left by Create's finish (which holds Restore's fields) keeps its own too.
#[test]
fn left_wallet_scan_of_creates_finish() {
    use refugium_view::restore::HeldInputs;
    let (mut node, sc) = connected();
    let mut m = RestoreModel::new();
    assert!(m.from_draft(&other()));
    let finish = restore_set();
    let texts = |v: Vec<&refugium_view::field_guard::GuardedText>| -> Vec<String> {
        v.iter().map(|t| t.text().to_owned()).collect()
    };
    m.hold(HeldInputs {
        card: finish.card_values(),
        digest: String::new(),
        plates: texts(finish.plates()),
        seat_checks: texts(finish.seat_checks()),
        born: None,
    });
    check_fast(&mut m, &mut node, &sc);
    let call = m.begin_watch(&mut node).unwrap();
    // The header's Close ends Create's wallet while Bitcoin Core still scans for it.
    m.release_held();
    script_import_run(&sc);
    let done = run_watch(call, &mut sc.clone(), &CLOCK, &mut |_| {});
    m.finish_run(&mut node, done);
    untouched("the scan of Create's finish", &m, &node);
}

#[test]
fn left_wallet_balance_read() {
    for left in [false, true] {
        let (mut m, mut node, sc) = watching_fast();
        let mut b = BalanceModel::new();
        let call = b.begin_read(&m, &mut node).unwrap();
        open_other(&mut m, left);
        script_read_a(&sc);
        let api = Constructed::none();
        let done = refugium_view::balance::run_read(call, &mut sc.clone(), &CLOCK, &api);
        b.finish_read(&mut node, done, AT);
        assert_eq!(b.balance(&m, &node, Duration::ZERO).sums.is_some(), !left);
        assert_eq!(b.grid_read(&m, &node).is_some(), !left);
        if left {
            untouched("a balance read", &m, &node);
        }
    }
}

#[test]
fn left_wallet_receive() {
    for left in [false, true] {
        let (mut b, mut m, mut node, sc) = amounts_a();
        let call = b.begin_receive(&m, &mut node).unwrap();
        open_other(&mut m, left);
        script_receive_at(&sc, 0);
        let done =
            big(|| refugium_view::balance::run_receive(call, &mut sc.clone(), &CLOCK, &REAL));
        b.finish_receive(&m, &mut node, done);
        let shown = b.receive(&m, &node, Duration::ZERO).address;
        assert_eq!(shown.is_some(), !left, "{shown:?}");
        if left {
            untouched("Receive", &m, &node);
        }
    }
}

/// Send's Build; an Heir Send is the same job with another signer chosen.
#[test]
fn left_wallet_build() {
    for left in [false, true] {
        let (mut s, b, mut m, mut node, sc) = send_ready();
        script_build(&sc);
        let call = s.begin_build(&b, &m, &mut node).unwrap();
        open_other(&mut m, left);
        let api = change_api();
        let done = big(|| refugium_view::send::run_build(call, &mut sc.clone(), &CLOCK, &api));
        s.finish_build(&mut node, done);
        let v = view(&s, &b, &m, &node);
        assert_eq!(v.review.is_some(), !left);
        let dir = std::env::temp_dir().join(format!("left-build-{}-{left}", std::process::id()));
        let saved = s.save(&b, &m, &node, &dir, false);
        assert_eq!(dir.exists(), !left, "{saved:?}");
        let _ = std::fs::remove_file(&dir);
        if left {
            untouched("Build PSBT", &m, &node);
        }
    }
}

/// Create's own jobs: the Mint, and the path line. Two saved drafts, opened one after the other
/// and not edited, are two wallets.
#[test]
fn left_wallet_create() {
    let draft = |second: &str| {
        let mut m = create_example();
        let p = m.people();
        m.set_person_name(p[1], second);
        m.to_draft()
    };
    let (a, b) = (draft("Ben"), draft("Dan"));
    let opened = |draft: &[u8]| {
        let mut m = CreateModel::new();
        m.set_now(NOW);
        assert!(m.from_draft(draft));
        m
    };
    for left in [false, true] {
        let (mut node, sc) = connected();
        let mut m = opened(&a);
        let mint = m.begin_mint(&mut node).unwrap();
        if left {
            m = opened(&b);
        }
        let wallet = m.wallet().clone();
        sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
        let done =
            big(|| create::run_mint(mint, &mut sc.clone(), &CLOCK, &MintApi("d4b55973d663a7a1")));
        m.finish_mint(&mut node, done);
        assert_eq!(m.minted().is_some(), !left, "a card of another wallet");
        assert_eq!(*m.wallet(), wallet, "a Mint opens no wallet");
        assert!(!left || m.to_draft() == b, "the open wallet's draft");
        assert_eq!(node.running(), None);

        let mut m = opened(&a);
        assert!(m.open_step(m.seat_step()));
        let path = m.path_call(&node).unwrap();
        if left {
            m = opened(&b);
            assert!(m.open_step(m.seat_step()));
        }
        let done = big(|| create::run_path_call(path, &create::RealApi));
        m.finish_path_call(done);
        let shown = matches!(m.path_line(&node), PathLine::Paths { .. });
        assert_eq!(shown, !left, "{:?}", m.path_line(&node));
    }
}

/// The signing-device panel and its first address: another wallet over the same card (its own
/// file) starts with the panel closed, and the address read for the wallet before it is not shown.
#[test]
fn left_wallet_device_address() {
    use refugium_view::create::walk_address::run_walk_address;
    for left in [false, true] {
        let (mut node, sc) = connected();
        let mut m = restore_set();
        check(&mut m, &mut node, &sc);
        m.device_epoch_refresh(&node);
        m.device_open();
        let press = |m: &mut RestoreModel, node: &Node, label: &str| {
            let v = m.device_view(node).unwrap();
            let i = v.buttons.iter().position(|b| b == label).unwrap();
            m.device_press(node, i, NOW);
        };
        m.device_press(&node, 1, NOW);
        m.device_edit("5d388376");
        press(&mut m, &node, "Check");
        press(&mut m, &node, "Done");
        let call = m.begin_device_address(&mut node).expect("an address job");
        if left {
            assert!(m.from_draft(&restore_set().to_draft()));
        }
        sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
        sc.reply(Method::DeriveAddresses, serde_json::json!([addr(0, 0)]));
        let done = big(|| {
            let api = refugium_view::restore::RealApi;
            run_walk_address(call, &mut sc.clone(), &CLOCK, &REAL, &api)
        });
        m.finish_device_address(&mut node, done);
        assert_eq!(node.running(), None);
        let shown = format!("{:?}", m.device_view(&node));
        assert_eq!(shown.contains(&addr(0, 0)), !left, "{shown}");
        assert!(m.device_offer().is_some(), "the wallet has a device setup");
        assert_eq!(m.device_view(&node).is_none(), left, "{shown}");
        assert_eq!(m.device_offer().unwrap().open, !left);
    }
}

/// A Mint that is stopped frees the node at once; its end, later, neither frees the job that runs
/// then nor moves the node's tip.
#[test]
fn left_wallet_stopped_mint_ends_later() {
    let (mut node, sc) = connected();
    let mut m = create_example();
    let old = m.begin_mint(&mut node).unwrap();
    assert!(node.stop_mint());
    assert_eq!(node.running(), None);
    assert!(!node.stop_mint(), "none runs");

    // The wallet opened next starts its own Mint.
    let mut m = create_example();
    let own = m.begin_mint(&mut node).unwrap();
    let tip = node.session_tip();
    sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
    let done = big(|| create::run_mint(old, &mut sc.clone(), &CLOCK, &MintApi("d4b55973d663a7a1")));
    m.finish_mint(&mut node, done);
    assert!(m.minted().is_none());
    assert_eq!(node.running(), Some(JobKind::Mint), "its own still runs");
    assert_eq!(node.session_tip(), tip);

    sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
    let done = big(|| create::run_mint(own, &mut sc.clone(), &CLOCK, &MintApi("d4b55973d663a7a1")));
    m.finish_mint(&mut node, done);
    assert!(m.minted().is_some());
    assert_eq!(node.running(), None);
}

/// The same file closed and opened again while a job runs is another opening: the result of the
/// first is not the second's, whether it is good or an error, and the second can start its own.
#[test]
fn deep_read_the_same_file_opened_twice() {
    for fails in [false, true] {
        let (mut node, sc) = connected();
        let mut m = restore_set();
        let file = m.to_draft();
        let call = m.begin_check(&mut node).unwrap();
        m.clear();
        assert!(m.from_draft(&file));
        if fails {
            sc.fail(
                Method::GetBlockchainInfo,
                refugium_node::core::Failure::NoReply,
            );
        } else {
            sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
        }
        let done = run_check(call, &mut sc.clone(), &CLOCK, &SetApi::restore());
        m.finish_check(&mut node, done);
        assert_eq!(m.to_draft(), file, "fails {fails}");
        assert_eq!(m.step5(&node).set_id, None, "fails {fails}");
        assert_eq!(node.running(), None, "fails {fails}");
    }

    // The scan, and then the second opening's own.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    let file = m.to_draft();
    check_fast(&mut m, &mut node, &sc);
    let call = m.begin_watch(&mut node).unwrap();
    m.clear();
    assert!(m.from_draft(&file));
    script_import_run(&sc);
    let done = run_watch(call, &mut sc.clone(), &CLOCK, &mut |_| {});
    m.finish_run(&mut node, done);
    assert_eq!(m.to_draft(), file);
    assert_ne!(m.amounts(&node), Amounts::Watching);
    assert_eq!(node.running(), None);
    sc.clear();
    check_fast(&mut m, &mut node, &sc);
    let call = m.begin_watch(&mut node).unwrap();
    script_import_run(&sc);
    let done = run_watch(call, &mut sc.clone(), &CLOCK, &mut |_| {});
    m.finish_run(&mut node, done);
    assert_eq!(m.amounts(&node), Amounts::Watching, "its own scan counts");
}
