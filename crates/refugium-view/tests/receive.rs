//! Plan lane D23, D23-6, `receive.rs`: Receive (UI spec §12.2 "Receive") on
//! a scripted Core (plan "Test seams") and `api::address` (the real call, a
//! recording stand-in that runs it, or a constructed outcome): Receive's
//! first paragraph (RCV-0), items 1 to 4 (RCV-1 to RCV-4), Address ready
//! (RCV-5), "Shown until a payment" (RCV-7) and the open rows (RCV-8).
//! Each row's test is named exactly as the row.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod balance_support;
mod watch_support;

use std::path::PathBuf;
use std::time::Duration;

use balance_support::*;
use mr_codec::api::{
    ExportRequest, Io, Network as MrNetwork, Outcome, VerifyRequest, WatchDescriptor,
};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::ScriptedCore;
use refugium_node::job::JobKind;
use refugium_node::node::{Node, Tip};
use refugium_view::balance::{BalanceModel, FirstEpoch, ReceiveState, ReceiveView};
use refugium_view::mr_panel::{self, CallState, Mark};
use refugium_view::restore::policy::{policy_call, run_policy};
use refugium_view::restore::{RealApi, RestoreApi, RestoreModel, Step6State};
use serde_json::json;
use watch_support::*;

fn view(b: &BalanceModel, m: &RestoreModel, node: &Node) -> ReceiveView {
    b.receive(m, node, Duration::ZERO)
}

fn wd(label: &str, descriptor: &str, change: bool) -> WatchDescriptor {
    WatchDescriptor {
        label: label.to_owned(),
        descriptor: descriptor.to_owned(),
        change,
        discovery: false,
    }
}

/// A constructed setup of the restore set's set id with these descriptors,
/// checked and watched (an import, E13), Balance showing amounts.
fn watching_set(descs: Vec<WatchDescriptor>) -> (BalanceModel, RestoreModel, Node, ScriptedCore) {
    let (mut node, sc) = connected();
    let mut m = restore_set();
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
    script_empty_read(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert!(b.balance(&m, &node, Duration::ZERO).sums.is_some());
    (b, m, node, sc)
}

/// The `deriveaddresses` calls after event `skip`: (descriptor, range).
fn derived(sc: &ScriptedCore, skip: usize) -> Vec<(serde_json::Value, serde_json::Value)> {
    calls_with(sc, skip)
        .into_iter()
        .filter(|(_, m, _)| *m == Method::DeriveAddresses)
        .map(|(_, _, p)| (p[0].clone(), p[1].clone()))
        .collect()
}

// ---- RCV-1 ---------------------------------------------------------------------------

#[test]
fn receive_descriptor_r() {
    // R: the first `WatchDescriptor` (export order) whose label begins
    // `member (0, 0) ` and whose `change` is false (a multi-shape card has
    // one per shape: shape 0's is first, PMD-7a).
    let descs = vec![
        wd(
            "member (0, 1) [card 7cd98b1f]: chain 2, change chain 3; shape 0 (id 4452bccb)",
            "addr(tb1qmember01)#aaaaaaaa",
            false,
        ),
        wd("", "addr(tb1qmember01c)#aaaaaaab", true),
        wd(
            "member (0, 0) [card 7cd98b1f]: a change-chain entry",
            "addr(tb1qchange00)#aaaaaaac",
            true,
        ),
        wd(
            "member (0, 00) [card 7cd98b1f]: not member (0, 0)",
            "addr(tb1qnot00)#aaaaaaad",
            false,
        ),
        wd(
            "member (0, 0) [card 7cd98b1f]: chain 0, change chain 1; shape 0 (id 4452bccb)",
            "addr(tb1qshape0)#aaaaaaae",
            false,
        ),
        wd("", "addr(tb1qshape0c)#aaaaaaaf", true),
        wd(
            "member (0, 0) [card 7cd98b1f]: chain 0, change chain 1; shape 1 (id 99aa00bb)",
            "addr(tb1qshape1)#aaaaaaag",
            false,
        ),
        wd("", "addr(tb1qshape1c)#aaaaaaah", true),
    ];
    let (mut b, m, mut node, sc) = watching_set(descs);
    let n = sc.events().len();
    script_receive(&sc, TIP_HEIGHT, &["tb1qcore0".to_owned()], &["0.00000000"]);
    let api = Constructed::address("tb1qcore0");
    receive_read(&mut b, &m, &mut node, &sc, &api).unwrap();
    assert_eq!(
        derived(&sc, n),
        vec![(json!("addr(tb1qshape0)#aaaaaaae"), json!([0, 0]))],
        "R is shape 0's member (0, 0) receive descriptor"
    );
    assert_eq!(view(&b, &m, &node).state, ReceiveState::AddressReady);

    // No member (0, 0) receive descriptor: the state No member (0, 0), and
    // Receive stops with it: no Core call, no `api::address` call.
    let descs = vec![
        wd(
            "member (0, 1) [card 7cd98b1f]: chain 2, change chain 3",
            "addr(tb1qmember01)#aaaaaaaa",
            false,
        ),
        wd("", "addr(tb1qmember01c)#aaaaaaab", true),
        wd(
            "member (0, 0) [card 7cd98b1f]: a change-chain entry",
            "addr(tb1qchange00)#aaaaaaac",
            true,
        ),
    ];
    let (mut b, m, mut node, sc) = watching_set(descs);
    let n = sc.events().len();
    let api = Constructed::address("tb1qcore0");
    receive_read(&mut b, &m, &mut node, &sc, &api).unwrap();
    assert_eq!(sc.events().len(), n, "no Core call");
    assert_eq!(*api.calls.lock().unwrap(), 0, "no api::address call");
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::NoMember00);
    assert_eq!(r.lines, [NO_MEMBER_RH]);
    assert_eq!(r.address, None);
    assert_eq!(node.running(), None, "the job ended");
}

// ---- RCV-2 ---------------------------------------------------------------------------

#[test]
fn receive_smallest_unused_index() {
    let (mut b, m, mut node, sc) = amounts_a();
    let n = sc.events().len();
    let addresses: Vec<String> = (0..3).map(|i| addr(0, i)).collect();
    script_receive(
        &sc,
        TIP_HEIGHT,
        &addresses,
        &["0.00100000", "0.00050000", "0.00000000"],
    );
    receive_read(&mut b, &m, &mut node, &sc, &REAL).unwrap();
    let c = calls_with(&sc, n);
    let want: Vec<(Option<String>, Method, Vec<serde_json::Value>)> =
        std::iter::once((None, Method::GetBlockchainInfo, vec![]))
            .chain((0..3u32).flat_map(|i| {
                let a = &addresses[i as usize];
                [
                    (
                        None,
                        Method::DeriveAddresses,
                        vec![json!(d(0)), json!([i, i])],
                    ),
                    (
                        Some(N.to_owned()),
                        Method::GetReceivedByAddress,
                        vec![json!(a), json!(0)],
                    ),
                ]
            }))
            .collect();
    assert_eq!(
        c, want,
        "deriveaddresses at [i, i], getreceivedbyaddress minconf 0, until 0"
    );
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::AddressReady);
    assert_eq!(r.index, Some(2), "the smallest index with 0 received");
    assert_eq!(r.address, Some(addr(0, 2)));
}

#[test]
fn receive_no_unused_address() {
    let (mut b, m, mut node, sc) = amounts_a();
    let addresses: Vec<String> = (0..1000).map(|i| format!("tb1qused{i:04}")).collect();
    script_receive(&sc, TIP_HEIGHT, &addresses, &["0.00010000"; 1000]);
    let n = sc.events().len();
    let rec = Recording::default();
    receive_read(&mut b, &m, &mut node, &sc, &rec).unwrap();
    assert_eq!(methods_from(&sc, n).len(), 1 + 2000, "indices 0 to 999");
    assert_eq!(rec.count(), 0, "no api::address call");
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::NoUnusedAddress);
    assert_eq!(r.lines, [NO_UNUSED]);
    assert_eq!(r.address, None);
}

// ---- RCV-3 ---------------------------------------------------------------------------

#[test]
fn receive_api_address_request() {
    let (mut m, mut node, sc) = watching_fast();
    // A Check at a tip of block 100 (row E4: the kept results stay) makes the
    // session tip 100.
    check_at(&mut m, &mut node, &sc, &SetApi::restore(), 100);
    assert_eq!(node.session_tip().map(|t| t.blocks), Some(100));
    let mut b = BalanceModel::new();
    script_read_a(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    let addresses: Vec<String> = (0..2).map(|i| addr(0, i)).collect();
    script_receive(&sc, TIP_HEIGHT, &addresses, &["0.00100000", "0.00000000"]);
    let rec = Recording::default();
    receive_read(&mut b, &m, &mut node, &sc, &rec).unwrap();
    let v = rec.0.lock().unwrap();
    assert_eq!(v.len(), 1);
    let r = &v[0];
    assert_eq!(r.card, [CARD]);
    assert_eq!(r.epoch, 0);
    assert_eq!(r.slot, 0);
    assert_eq!(r.shape, None);
    assert_eq!(r.index, 1);
    assert_eq!(r.keys, [format!("@0={PLATE0}"), format!("@1={PLATE1}")]);
    assert_eq!(r.keys_file, None);
    assert!(r.seeds_empty, "no seed");
    assert_eq!(
        (r.height, r.time),
        (324_700, 1_790_985_704),
        "this read's tip, not the session tip"
    );
    assert!(!r.accept_tip);
    assert!(!r.change);
    assert_eq!((r.min_lead, r.accept_deadline), (180, false), "SP-9 guards");
    assert!(!r.accept_tie_mismatch);
    assert!(!r.accept_unconfirmed_seeds);
    assert_eq!(
        r.seat_checks,
        [
            mr_codec::seatcheck::parse(SC0).unwrap(),
            mr_codec::seatcheck::parse(SC1).unwrap()
        ]
    );
    assert_eq!(r.min_deposit, None);
    assert!(!r.compromised);
    assert!(r.chain.is_empty());
    assert_eq!(r.kits_updated, None);
    assert_eq!(r.network, MrNetwork::Signet);
    drop(v);
    assert_eq!(
        node.session_tip(),
        Some(Tip {
            blocks: 324_700,
            mediantime: TIP_TIME
        }),
        "a Receive read's tip is the session tip after it"
    );
}

// ---- RCV-4, RCV-5 --------------------------------------------------------------------

#[test]
fn receive_address_ready() {
    let (b, m, node, _, a) = address_ready();
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::AddressReady);
    assert_eq!(r.address.as_deref(), Some(a.as_str()));
    assert_eq!(r.index, Some(0));
    let shown = r.shown.as_ref().expect("the panel");
    assert_eq!(shown.state(), CallState::Success);
    let lines = shown.panel().lines();
    let want = format!("address (receive, index 0, shape 0 (id 41a87051)): {a}");
    assert!(
        lines.iter().any(|l| l.text == want),
        "mr's address line: {lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.text == "warning: key @0 alone spends now" && l.mark == Mark::Warning),
        "mr's warning"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.text.starts_with("minimum sensible deposit")),
        "the deposit minimum"
    );
    assert_eq!(
        r.amber_block,
        [TRAILER, NO_SIGNER],
        "mr's trailer line verbatim, then ours"
    );
    assert_eq!(r.until, Some(SHOWN_UNTIL));
    assert!(r.lines.is_empty());
}

#[test]
fn receive_addresses_disagree() {
    // A fake Core address that differs from mr's.
    let (mut b, m, mut node, sc) = amounts_a();
    script_receive(&sc, TIP_HEIGHT, &[addr(0, 5)], &["0.00000000"]);
    receive_read(&mut b, &m, &mut node, &sc, &REAL).unwrap();
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::AddressesDisagree);
    assert_eq!(r.lines, [disagree_rh(0)]);
    assert_eq!(r.address, None, "no address");
    // No value with code 0 (FOLLOWUPS gui-plan-d23-r1 tests M-6, d24 tests M-5).
    let (mut b, m, mut node, sc) = amounts_a();
    script_receive(&sc, TIP_HEIGHT, &[addr(0, 0)], &["0.00000000"]);
    receive_read(&mut b, &m, &mut node, &sc, &Constructed::none()).unwrap();
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::AddressesDisagree, "code 0, no value");
    assert_eq!(r.lines, [disagree_rh(0)]);
    assert_eq!(r.address, None);
}

#[test]
fn receive_mr_refusal() {
    // The constellation exit codes (R12): 1 to 63 are refusals, decoded by
    // bits; 64 is usage; 101 (and any other code) internal.
    for (code, state) in [
        (1u8, CallState::Refused),
        (2, CallState::Refused),
        (3, CallState::Refused),
        (8, CallState::Refused),
        (64, CallState::Usage),
        (101, CallState::Internal),
    ] {
        let (mut b, m, mut node, sc) = amounts_a();
        script_receive(&sc, TIP_HEIGHT, &[addr(0, 0)], &["0.00000000"]);
        let api = Constructed::failing(code, "the card's slot 0 is closed");
        receive_read(&mut b, &m, &mut node, &sc, &api).unwrap();
        let r = view(&b, &m, &node);
        assert_eq!(r.state, ReceiveState::Refused(state), "code {code}");
        assert_eq!(r.address, None, "code {code}: no address");
        let shown = r.shown.as_ref().expect("the panel");
        let lead = match state {
            CallState::Refused => vec!["mr: the card's slot 0 is closed".to_owned()],
            CallState::Internal => vec![mr_panel::INTERNAL_TEXT.to_owned()],
            _ => vec![mr_panel::USAGE_TEXT.to_owned()],
        };
        assert_eq!(shown.lead(), lead.as_slice(), "code {code}: §4.1.1's lines");
        assert!(r.amber_block.is_empty(), "code {code}");
    }
}

#[test]
fn receive_not_tied_repeats_line() {
    // "Checked, not every seat tied" (S5-2) on the real mr.
    let (mut node, sc) = connected();
    let mut m = restore_set_untied();
    check(&mut m, &mut node, &sc);
    let s5 = m.step5(&node);
    assert_eq!(s5.state, refugium_view::restore::Step5State::NotEveryTied);
    let last = s5.panels[0].stdout.last().unwrap().clone();
    assert!(last.starts_with("verify: passed, but "), "{last}");
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    sc.clear();
    let mut b = BalanceModel::new();
    script_read_a(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();

    // (a) D23-6 STOP 1, BOUND (option A, the D23-6 STOPs decision): the
    // real mr 922027fe refuses the address of a seat it calls only filled
    // (code 1): item 4's §4.1.1 refusal state, mr's failure line first, no
    // address, and no repeated line (that belongs to Address ready alone).
    script_receive_at(&sc, 0);
    receive_read(&mut b, &m, &mut node, &sc, &REAL).unwrap();
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::Refused(CallState::Refused), "(a)");
    assert_eq!(r.address, None, "(a)");
    assert!(r.amber_block.is_empty(), "(a) {:?}", r.amber_block);
    let lead = r.shown.as_ref().unwrap().lead().to_vec();
    assert!(
        lead.len() == 1 && lead[0].starts_with("mr: seat @0: filled by plate 1, but nothing"),
        "(a) {lead:?}"
    );

    // (b) The spec's rule (MD23-10) on a constructed code-0 outcome after
    // the same S5-2 Check: the amber block also repeats verify's last line.
    script_receive_at(&sc, 0);
    receive_read(
        &mut b,
        &m,
        &mut node,
        &sc,
        &Constructed::address(&addr(0, 0)),
    )
    .unwrap();
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::AddressReady, "(b) {:?}", r.shown);
    assert_eq!(
        r.amber_block,
        [TRAILER.to_owned(), NO_SIGNER.to_owned(), last],
        "(b)"
    );

    // (c) Tied (S5-1): no repeated line.
    let (b, m, node, _, _) = address_ready();
    assert_eq!(view(&b, &m, &node).amber_block, [TRAILER, NO_SIGNER], "(c)");
}

/// The real check, with mr's lines for a plate at a seat no shape of the card
/// uses put before its last line.
struct StrayPlateApi;

const STRAY_PLATE: [&str; 3] = [
    "plate 3 → seat @2",
    "seat @2: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it",
    "seat @2 (letter C): sits in no shape of this card",
];

impl RestoreApi for StrayPlateApi {
    fn verify(&self, req: VerifyRequest, network: MrNetwork, io: &mut dyn Io) -> Outcome<()> {
        let mut o = RealApi.verify(req, network, io);
        let last = o.report.out.pop().expect("mr's last line");
        o.report.out.extend(STRAY_PLATE.map(str::to_owned));
        o.report.out.push(last);
        o
    }

    fn export(
        &self,
        req: ExportRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Vec<WatchDescriptor>> {
        RealApi.export(req, network, io)
    }
}

/// As (b) of `receive_not_tied_repeats_line`, where mr also compared a given
/// value with nothing: the amber block names it before verify's last line, a
/// stray plate and, on the real mr, another Refugium's seat check.
#[test]
fn receive_not_tied_names_what_was_not_compared() {
    let foreign = SC1.replace(SET_ID, "0000000000000000");
    let plates = [format!("@0={PLATE0}"), format!("@1={PLATE1}")];
    let rows: [(&dyn RestoreApi, &[&str], &[&str]); 2] = [
        (&StrayPlateApi, &[], &STRAY_PLATE),
        (
            &RealApi,
            &[&foreign],
            &["warning: `--seat-check` value 1 names no card given here, so it checks nothing"],
        ),
    ];
    for (api, checks, named) in rows {
        let (mut node, sc) = connected();
        let mut m = model(CARD, &[&plates[0], &plates[1]], checks);
        check_at(&mut m, &mut node, &sc, api, TIP_HEIGHT);
        let s5 = m.step5(&node);
        assert_eq!(s5.state, refugium_view::restore::Step5State::NotEveryTied);
        let last = s5.panels[0].stdout.last().unwrap().clone();
        script_import_run(&sc);
        watch(&mut m, &mut node, &sc);
        sc.clear();
        let mut b = BalanceModel::new();
        script_read_a(&sc);
        read(&mut b, &m, &mut node, &sc).unwrap();
        sc.clear();
        script_receive_at(&sc, 0);
        let address = Constructed::address(&addr(0, 0));
        receive_read(&mut b, &m, &mut node, &sc, &address).unwrap();
        let r = view(&b, &m, &node);
        assert_eq!(r.state, ReceiveState::AddressReady, "{:?}", r.shown);
        assert_eq!(
            r.amber_block,
            [&[TRAILER, NO_SIGNER], named, &[last.as_str()]].concat()
        );
    }
}

/// As (b) of `receive_not_tied_repeats_line`, after a Check that passed
/// without comparing everything (another Refugium's seat check): the address
/// shows, and the amber block repeats verify's last line after the line that
/// names the value, so "the lines above" is true there too.
#[test]
fn receive_not_everything_compared_repeats_line() {
    let foreign = SC1.replace(SET_ID, "0000000000000000");
    let (mut node, sc) = connected();
    let mut m = model(
        CARD,
        &[&format!("@0={PLATE0}"), &format!("@1={PLATE1}")],
        &[SC0, SC1, &foreign],
    );
    check(&mut m, &mut node, &sc);
    let s5 = m.step5(&node);
    assert_eq!(
        s5.state,
        refugium_view::restore::Step5State::NotEverythingCompared
    );
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    sc.clear();
    let mut b = BalanceModel::new();
    script_read_a(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    // The real mr gives the address: every seat is tied.
    script_receive_at(&sc, 0);
    receive_read(&mut b, &m, &mut node, &sc, &REAL).unwrap();
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::AddressReady, "{:?}", r.shown);
    assert_eq!(
        r.amber_block,
        [
            TRAILER,
            NO_SIGNER,
            "warning: `--seat-check` value 3 names no card given here, so it checks nothing",
            "verify: passed, but not everything you gave was compared: the lines above name what was not",
        ]
    );
}

/// The restore set as a card that carries its keys: mr passes plainly though no plate was given
/// for seat @1.
struct PlainPassApi;

impl RestoreApi for PlainPassApi {
    fn verify(&self, req: VerifyRequest, network: MrNetwork, io: &mut dyn Io) -> Outcome<()> {
        let mut o = SetApi::restore().verify(req, network, io);
        o.report.out.retain(|l| !l.starts_with("plate 2 "));
        o
    }

    fn export(
        &self,
        req: ExportRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Vec<WatchDescriptor>> {
        SetApi::restore().export(req, network, io)
    }
}

/// The seats no key plate was compared for are named again beside the address: mr's plain pass
/// has no line of its own that would say so there.
#[test]
fn receive_names_the_seats_no_plate_was_compared_for() {
    let (mut node, sc) = connected();
    let mut m = model(CARD, &[&format!("@0={PLATE0}")], &[SC0, SC1]);
    check_at(&mut m, &mut node, &sc, &PlainPassApi, TIP_HEIGHT);
    let s5 = m.step5(&node);
    assert_eq!(
        s5.state,
        refugium_view::restore::Step5State::NotEverythingCompared
    );
    assert_eq!(s5.lines, Vec::<String>::new());
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    sc.clear();
    let mut b = BalanceModel::new();
    script_read_a(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    script_receive_at(&sc, 0);
    let address = Constructed::address(&addr(0, 0));
    receive_read(&mut b, &m, &mut node, &sc, &address).unwrap();
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::AddressReady, "{:?}", r.shown);
    assert_eq!(
        r.amber_block,
        [
            TRAILER,
            NO_SIGNER,
            "Not checked: the key plate of seat @1 (SEED P). No plate or key record of this seat was compared, so its plate can be wrong, unreadable or missing. Add it at step 3 of Restore and check again.",
        ]
    );
}

/// A key plate that was made for another wallet is named again beside the address, before mr's
/// lines.
#[test]
fn receive_names_the_plate_of_another_wallet() {
    let parts: Vec<&str> = PLATE1.split(' ').collect();
    let mut key = mk_codec::decode(&parts).unwrap();
    key.wallet_ties = vec![[0x5a, 1, 2, 3]];
    let other = format!("@1={}", mk_codec::encode(&key).unwrap().join(" "));
    let line = "Key plate 2 was made for another wallet. Its key may be in both wallets, or the plate may have been put in by mistake. Compare the first two addresses with ones you know.";
    for checks in [&[SC0, SC1][..], &[]] {
        let (mut node, sc) = connected();
        let mut m = model(CARD, &[&format!("@0={PLATE0}"), &other], checks);
        check_at(&mut m, &mut node, &sc, &RealApi, TIP_HEIGHT);
        let s5 = m.step5(&node);
        assert!(s5.state.amber(), "{:?}", s5.state);
        assert_eq!(s5.strays, [line]);
        script_import_run(&sc);
        watch(&mut m, &mut node, &sc);
        sc.clear();
        let mut b = BalanceModel::new();
        script_read_a(&sc);
        read(&mut b, &m, &mut node, &sc).unwrap();
        sc.clear();
        script_receive_at(&sc, 0);
        let address = Constructed::address(&addr(0, 0));
        receive_read(&mut b, &m, &mut node, &sc, &address).unwrap();
        let r = view(&b, &m, &node);
        assert_eq!(r.state, ReceiveState::AddressReady, "{:?}", r.shown);
        let lines: Vec<&str> = s5.lines.iter().map(String::as_str).collect();
        assert_eq!(
            r.amber_block,
            [&[TRAILER, NO_SIGNER, line], &lines[..]].concat()
        );
    }
}

/// The policy card says it too: it repeats what the Check said in amber, the seats' line first.
#[test]
fn policy_card_names_the_seats_no_plate_was_compared_for() {
    let (mut node, sc) = connected();
    let keys = [format!("@0={PLATE0}"), format!("@1={PLATE1}")];
    let mut m = model(CARD, &[&keys[0], &keys[1]], &[SC0, SC1]);
    check_at(&mut m, &mut node, &sc, &PlainPassApi, TIP_HEIGHT);
    let s5 = m.step5(&node);
    assert_eq!(s5.lines, Vec::<String>::new());
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    sc.clear();
    let mut b = BalanceModel::new();
    script_read_a(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    let call = policy_call(&m, &b, &node, (0, 0)).unwrap();
    let policy = run_policy(&call).unwrap();
    assert_eq!(
        policy.amber.first().map(String::as_str),
        Some(
            "Not checked: the key plate of seat @1 (SEED P). No plate or key record of this seat was compared, so its plate can be wrong, unreadable or missing. Add it at step 3 of Restore and check again."
        ),
        "{:?}",
        policy.amber
    );
}

// ---- RCV-7 ---------------------------------------------------------------------------

#[test]
fn receive_same_until_payment() {
    let (mut b, m, mut node, sc, a0) = address_ready();
    let r = view(&b, &m, &node);
    assert_eq!(r.until, Some(SHOWN_UNTIL));
    // Nothing reads by itself: no call in the next 6 seconds, none 61
    // minutes later.
    let n = sc.events().len();
    std::thread::sleep(Duration::from_secs(6));
    let later = b.receive(&m, &node, Duration::from_secs(61 * 60));
    let _ = b.receive_gate(&m, &node);
    assert_eq!(sc.events().len(), n, "a call with no press");
    assert_eq!(
        later.address.as_deref(),
        Some(a0.as_str()),
        "the address stays"
    );
    // A Balance Refresh is not a Receive read: the address stays.
    script_read_a(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert_eq!(view(&b, &m, &node).address.as_deref(), Some(a0.as_str()));
    // The next Receive read (its Refresh), once Core sees a payment to
    // index 0: index 1.
    script_receive(
        &sc,
        TIP_HEIGHT,
        &[addr(0, 0), addr(0, 1)],
        &["0.00100000", "0.00000000"],
    );
    receive_read(&mut b, &m, &mut node, &sc, &REAL).unwrap();
    let r = view(&b, &m, &node);
    assert_eq!(r.address, Some(addr(0, 1)));
    assert_eq!(r.index, Some(1));
}

// ---- RCV-8 ---------------------------------------------------------------------------

#[test]
fn receive_open_rows_never() {
    // The restore set's open rows: members (0, 15) and (0, 16) (descriptors
    // 30 and 32), "open: not for receiving".
    for i in [30, 32] {
        assert!(label(i).contains("open: not for receiving"), "{}", label(i));
    }
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read(
        &sc,
        TIP_HEIGHT,
        &unspent(&[
            utxo("0.00300000", 2, &[&d(30)]),
            utxo("0.00100000", 0, &[&d(33)]),
        ]),
        &balances("0.00300000", "0.00100000"),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    let s = b.balance(&m, &node, Duration::ZERO).sums.expect("amounts");
    let rows: Vec<(String, u64, u64)> = s
        .members
        .iter()
        .map(|r| (r.label.clone(), r.confirmed, r.unconfirmed))
        .collect();
    assert_eq!(
        rows,
        vec![(label(30), 300_000, 0), (label(32), 0, 100_000)],
        "watched and counted"
    );
    assert_eq!(s.core_line, None);
    // Never handed out: Receive's R is member (0, 0)'s.
    let n = sc.events().len();
    script_receive_at(&sc, 0);
    receive_read(&mut b, &m, &mut node, &sc, &REAL).unwrap();
    for (desc, _) in derived(&sc, n) {
        assert_eq!(desc, json!(d(0)));
    }
    assert_eq!(view(&b, &m, &node).address, Some(addr(0, 0)));
}

// ---- RCV-0 ---------------------------------------------------------------------------

#[test]
fn receive_shown_only_when() {
    // A Receive read runs on open and on Refresh only, its first call
    // `getblockchaininfo`.
    {
        let (mut b, m, mut node, sc) = amounts_a();
        let n = sc.events().len();
        script_receive_at(&sc, 0);
        let mut core = sc.clone();
        big(|| b.open_receive(&m, &mut node, &mut core, &CLOCK, &REAL)).unwrap();
        assert_eq!(
            methods_from(&sc, n).first(),
            Some(&Method::GetBlockchainInfo),
            "opening Receive reads; its first call"
        );
        assert_eq!(view(&b, &m, &node).address, Some(addr(0, 0)));
        let n = sc.events().len();
        script_receive_at(&sc, 0);
        receive_read(&mut b, &m, &mut node, &sc, &REAL).unwrap();
        assert_eq!(
            methods_from(&sc, n).first(),
            Some(&Method::GetBlockchainInfo),
            "Refresh reads; its first call"
        );
    }
    let cases: [&str; 10] = [
        "item 1: a Connect giving Node not reachable (check 2, row N3)",
        "item 2: a seat check changed (row E1)",
        "item 2: a Connect giving Synced (row E25)",
        "item 3: item 5c's first rescanblockchain held",
        "item 4: the run's item 4 getwalletinfo held",
        "item 5: the run ended by row E22",
        "item 6: Balance's Refresh finding scanning",
        "item 7: Balance's Refresh ended by row R10",
        "item 7: Balance's Refresh ended by row R14 (check 6)",
        "item 8: a run reaching Watching by row E12",
    ];
    for case in cases {
        let (mut b, mut m, mut node, sc, a) = address_ready();
        let mut held = None;
        match case {
            c if c.starts_with("item 1") => {
                let down = ScriptedCore::new().synced_failing(
                    NOW,
                    Method::GetNetworkInfo,
                    Failure::NoReply,
                );
                node.connect_with(&down.factory(), &CLOCK, &resolve)
                    .unwrap();
                assert_eq!(node.state().name(), "Node not reachable");
            }
            c if c.contains("E1)") => {
                m.edit_seat_check(1, "");
            }
            c if c.contains("E25") => reconnect(&mut node),
            c if c.starts_with("item 3") => {
                // A failed import clears "scanned" (row E14); the next run
                // gives the offer (item 5a), and "Rescan the chain" runs
                // item 5c (rescan ruling 2026-10-21).
                check_fast(&mut m, &mut node, &sc);
                listed(&sc);
                items_4_5(&sc, &desc_texts(&descriptors())[1..]);
                sc.reply(Method::GetWalletInfo, walletinfo(0));
                sc.reply(
                    Method::ImportDescriptors,
                    json!([{ "success": false, "error": { "code": -5, "message": "no" } }]),
                );
                watch(&mut m, &mut node, &sc);
                check_fast(&mut m, &mut node, &sc);
                script_watching_run(&sc);
                watch(&mut m, &mut node, &sc);
                assert_eq!(m.step6(&node, Duration::ZERO).lines, [OFFER], "{case}");
                listed(&sc);
                items_4_5(&sc, &desc_texts(&descriptors()));
                sc.reply(Method::GetWalletInfo, walletinfo(0));
                let go = sc.hold();
                sc.reply(Method::RescanBlockchain, rescan_ok());
                sc.reply(Method::GetWalletInfo, walletinfo(0));
                let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_rescan(n));
                live.wait_call(&sc, Method::RescanBlockchain, &mut m, Duration::ZERO);
                held = Some((go, live));
            }
            c if c.starts_with("item 4") => {
                check_fast(&mut m, &mut node, &sc);
                listed(&sc);
                let go = sc.hold();
                items_4_5(&sc, &desc_texts(&descriptors()));
                let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
                live.wait_call(&sc, Method::GetWalletInfo, &mut m, Duration::ZERO);
                held = Some((go, live));
            }
            c if c.starts_with("item 5") => {
                check_fast(&mut m, &mut node, &sc);
                sc.fail(Method::ListWallets, rpc(-4, "Wallet already loading."));
                watch(&mut m, &mut node, &sc);
            }
            c if c.starts_with("item 6") => {
                script_read_scanning(&sc, "0.4567");
                read(&mut b, &m, &mut node, &sc).unwrap();
            }
            c if c.contains("R10") => {
                sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
                sc.reply(Method::GetWalletInfo, walletinfo(0));
                sc.fail(Method::ListUnspent, rpc(-8, "Invalid parameter"));
                read(&mut b, &m, &mut node, &sc).unwrap();
            }
            c if c.contains("R14") => {
                sc.reply(
                    Method::GetBlockchainInfo,
                    chain_info("signet", 10, 20, NOW, TIP_TIME),
                );
                read(&mut b, &m, &mut node, &sc).unwrap();
            }
            _ => {
                check_fast(&mut m, &mut node, &sc);
                listed(&sc);
                items_4_5(&sc, &desc_texts(&descriptors()));
                watch(&mut m, &mut node, &sc);
                assert_eq!(
                    m.step6(&node, Duration::ZERO).state,
                    Step6State::Watching,
                    "{case}"
                );
            }
        }
        sc.clear();
        let item: u8 = case[5..6].parse().unwrap();
        let bv = b.balance(&m, &node, Duration::ZERO);
        assert_eq!(bv.item, Some(item), "{case}: Balance shows item {item}");
        let r = view(&b, &m, &node);
        assert_eq!(r.state, ReceiveState::BalanceText, "{case}");
        assert_eq!(
            r.lines, bv.lines,
            "{case}: Balance's text in place of the address"
        );
        assert_eq!(r.amber, bv.amber, "{case}");
        assert_eq!(r.address, None, "{case}: no address");
        assert!(
            !r.lines.iter().chain(&r.amber_block).any(|l| l.contains(&a)),
            "{case}: the earlier address is not on screen"
        );
        // Opening Receive, or its Refresh, makes no call of a Receive read.
        let n = sc.events().len();
        let rec = Recording::default();
        let mut core = sc.clone();
        let opened = big(|| b.open_receive(&m, &mut node, &mut core, &CLOCK, &rec));
        assert!(opened.is_err(), "{case}: Receive read not started");
        assert!(
            !b.receive_gate(&m, &node).enabled,
            "{case}: Refresh disabled"
        );
        let after = methods_from(&sc, n);
        assert!(
            !after.contains(&Method::DeriveAddresses)
                && !after.contains(&Method::GetReceivedByAddress),
            "{case}: {after:?}"
        );
        assert!(after.is_empty(), "{case}: no call at all: {after:?}");
        assert_eq!(rec.count(), 0, "{case}: no api::address call");
        if let Some((go, live)) = held {
            go.send(()).unwrap();
            live.finish(&mut m, &mut node, Duration::ZERO);
        }
    }

    // While another job runs: opening makes no call; Refresh disabled with
    // that job's line.
    for kind in [
        JobKind::Connect,
        JobKind::Check,
        JobKind::Run,
        JobKind::Mint,
        JobKind::BalanceRead,
        JobKind::Build,
    ] {
        let (mut b, m, mut node, sc, _) = address_ready();
        let t = if kind == JobKind::Connect {
            node.begin_connect(&|| PathBuf::from("/nonexistent/signet/.cookie"))
                .unwrap()
        } else {
            node.begin_job(kind).unwrap()
        };
        let n = sc.events().len();
        let rec = Recording::default();
        let mut core = sc.clone();
        assert!(
            big(|| b.open_receive(&m, &mut node, &mut core, &CLOCK, &rec)).is_err(),
            "{kind:?}"
        );
        assert_eq!(sc.events().len(), n, "{kind:?}: opening made a call");
        assert_eq!(rec.count(), 0);
        let g = b.receive_gate(&m, &node);
        assert!(!g.enabled, "{kind:?}");
        assert_eq!(g.reason.as_deref(), Some(kind.line()), "{kind:?}");
        node.abandon(t);
    }
}

// ---- D23-6 STOP 2 (option A, ratified, Brian 2026-10-21 ratification batch:
// `gui-d23-6-provisional-stops`) ------------------------------------------------

/// An address read before the latest run reached Watching is not shown when
/// Balance shows amounts again: Receive shows no address until its next
/// read (D23-6 STOP 2, option A).
#[test]
fn stop_2_address_not_kept_across_runs() {
    for case in [
        "a new run by row E12",
        "a Connect (E25), then a run by item 5b (E12; rescan ruling 2026-10-21)",
    ] {
        let (mut b, mut m, mut node, sc, a) = address_ready();
        if case.contains("E25") {
            reconnect(&mut node);
            check_fast(&mut m, &mut node, &sc);
            script_watching_run(&sc);
        } else {
            check_fast(&mut m, &mut node, &sc);
            script_watching_run(&sc);
        }
        watch(&mut m, &mut node, &sc);
        sc.clear();
        assert_eq!(
            m.step6(&node, Duration::ZERO).state,
            Step6State::Watching,
            "{case}"
        );
        script_read_a(&sc);
        read(&mut b, &m, &mut node, &sc).unwrap();
        sc.clear();
        assert!(
            b.balance(&m, &node, Duration::ZERO).sums.is_some(),
            "{case}: amounts again"
        );
        let r = view(&b, &m, &node);
        assert_eq!(r.state, ReceiveState::Waiting, "{case}");
        assert_eq!(r.address, None, "{case}: the earlier address is not shown");
        assert!(r.refresh.enabled, "{case}: Refresh reads");
        // Opening Receive reads again.
        script_receive_at(&sc, 0);
        receive_read(&mut b, &m, &mut node, &sc, &REAL).unwrap();
        assert_eq!(
            view(&b, &m, &node).address.as_deref(),
            Some(a.as_str()),
            "{case}"
        );
    }
}

// ---- receive-refusal-printed-command-fails (FOLLOWUPS, Important) -------------------
//
// The Receive read asks `first_receivable_epoch` for refuge k at `min_lead` 180 at its own tip
// before `api::address`: when the tip has moved past e's deadline since the Balance read, mr's
// hand-out refusal (whose `mr current … --lead L` fails as printed) never shows.

fn refuge0(m: &RestoreModel, node: &Node) -> String {
    m.kept(node).unwrap().refuges[0].clone()
}

#[test]
fn receive_first_epoch_asked_at_the_reads_tip() {
    // Same epoch: unchanged (Address ready), after one `first_receivable_epoch` for refuge 0 at
    // this read's tip (not the Balance read's) and `min_lead` 180.
    let (mut b, m, mut node, sc) = amounts_a();
    script_receive(&sc, TIP_HEIGHT + 7, &[addr(0, 0)], &["0.00000000"]);
    let api = AskingFirst::over(Constructed::address(&addr(0, 0)));
    receive_read(&mut b, &m, &mut node, &sc, &api).unwrap();
    assert_eq!(
        *api.asked.lock().unwrap(),
        [(
            vec![CARD.to_owned()],
            None,
            324_707,
            1_790_985_704,
            false,
            180,
            MrNetwork::Signet
        )]
    );
    assert_eq!(*api.inner.calls.lock().unwrap(), 1, "api::address called");
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::AddressReady);
    assert_eq!(r.address, Some(addr(0, 0)));
}

#[test]
fn receive_epoch_moved_not_deposit_epoch() {
    // The tip moved past epoch 0's deadline since the Balance read: mr's first receivable epoch is
    // now 1. No address search, no `api::address` call (so no hand-out refusal); T-RS-13 instead.
    let (mut b, m, mut node, sc) = amounts_a();
    let n = sc.events().len();
    script_receive(&sc, TIP_HEIGHT, &[addr(0, 0)], &["0.00000000"]);
    let api = Constructed::failing(1, "a refusal whose `--lead L` fails as printed")
        .first(FirstEpoch::Epoch(1));
    receive_read(&mut b, &m, &mut node, &sc, &api).unwrap();
    assert_eq!(*api.calls.lock().unwrap(), 0, "no api::address call");
    assert_eq!(
        methods_from(&sc, n),
        [Method::GetBlockchainInfo],
        "the tip only"
    );
    let refuge = refuge0(&m, &node);
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::NeedsTick);
    assert!(r.lines.is_empty());

    assert_eq!((r.address, r.shown, r.index), (None, None, None));
    assert!(r.amber_block.is_empty());
    assert_eq!(r.wallet, Some((0, 0)));
    assert_eq!(node.running(), None, "the job ended");

    // A following Balance read (the same answer) brings the wallet screen to d(0) = 1: Receive off
    // on wallet (0, 0) until the holder ticks, with no unwatched shortcut.
    sc.clear();
    script_read_a(&sc);
    let mut core = sc.clone();
    b.read(&m, &mut node, &mut core, &CLOCK, AT, &api).unwrap();
    let a = b.wallet_actions(&m, &node, 0, 0, &refuge);
    let rc = a.controls.iter().find(|c| c.label == "Receive").unwrap();
    assert!(!rc.enabled);
    assert_eq!(rc.line, refugium_words::wallet::RECEIVE_NEEDS_TICK);
    assert!(rc.open_epoch.is_none());
}

#[test]
fn receive_epoch_moved_none_receivable() {
    let (mut b, m, mut node, sc) = amounts_a();
    let n = sc.events().len();
    script_receive(&sc, TIP_HEIGHT, &[addr(0, 0)], &["0.00000000"]);
    let api = Constructed::address(&addr(0, 0)).first(FirstEpoch::None);
    receive_read(&mut b, &m, &mut node, &sc, &api).unwrap();
    assert_eq!(*api.calls.lock().unwrap(), 0, "no api::address call");
    assert_eq!(methods_from(&sc, n), [Method::GetBlockchainInfo]);
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::NeedsTick);
    assert!(r.lines.is_empty());
    assert_eq!((r.address, r.shown), (None, None));
}

#[test]
fn receive_first_epoch_refused_shows_mr_line() {
    // `first_receivable_epoch` refused: T-WS-19, then mr's own failure line (it is that call's,
    // never the hand-out's `mr current … --lead L` line).
    let (mut b, m, mut node, sc) = amounts_a();
    script_receive(&sc, TIP_HEIGHT, &[addr(0, 0)], &["0.00000000"]);
    let line = "mr: the tip is below the card's anchor".to_owned();
    let api = Constructed::address(&addr(0, 0)).first(FirstEpoch::Refused(line.clone()));
    receive_read(&mut b, &m, &mut node, &sc, &api).unwrap();
    assert_eq!(*api.calls.lock().unwrap(), 0, "no api::address call");
    let refuge = refuge0(&m, &node);
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::DepositRefused);
    assert_eq!(
        r.lines,
        [refugium_view::wallet::texts::d_unknown(&refuge), line]
    );
    assert_eq!((r.address, r.shown), (None, None));
}

// ---- receive-race whole-diff review M1: Brian's ruling of 2026-11-28, option (a) ----------
//
// A Receive read whose d(k), asked at its own tip, is not the held d(k) asks o(k) at that same
// tip and holds the new d, o and tip, as a Continue does (SP-7): the actions card, the panel and
// T-WS-17 agree at once, with no Recheck balance read in between.

/// The two `first_receivable_epoch` requests a moved d gives: d at `min_lead` 180, then o at 0,
/// both for refuge 0 at height `h` and the scripted mediantime.
fn asked_d_then_o(h: u32) -> Vec<FirstAsked> {
    [180, 0]
        .into_iter()
        .map(|lead| {
            (
                vec![CARD.to_owned()],
                None,
                h,
                TIP_TIME as u32,
                false,
                lead,
                MrNetwork::Signet,
            )
        })
        .collect()
}

#[test]
fn receive_epoch_moved_card_follows_at_once() {
    let (mut b, m, mut node, sc) = amounts_a();
    let refuge = refuge0(&m, &node);
    let before = b.wallet_actions(&m, &node, 0, 0, &refuge);
    let rc = before
        .controls
        .iter()
        .find(|c| c.label == "Receive")
        .unwrap();
    assert!(rc.enabled, "the held d(0) = 0: Receive on");
    script_receive(&sc, TIP_HEIGHT + 7, &[addr(0, 0)], &["0.00000000"]);
    let api = AskingFirst::over(
        Constructed::address(&addr(0, 0))
            .first(FirstEpoch::Epoch(1))
            .opened(FirstEpoch::Epoch(1)),
    );
    receive_read(&mut b, &m, &mut node, &sc, &api).unwrap();
    assert_eq!(
        *api.asked.lock().unwrap(),
        asked_d_then_o(TIP_HEIGHT as u32 + 7),
        "o is asked at the Receive read's tip, after d"
    );
    assert_eq!(*api.inner.calls.lock().unwrap(), 0, "no api::address call");
    let v = b.epoch_values(&m, &node).unwrap();
    assert_eq!(
        (v.d.clone(), v.o.clone(), v.blocks, v.mediantime),
        (
            vec![FirstEpoch::Epoch(1)],
            vec![FirstEpoch::Epoch(1)],
            TIP_HEIGHT + 7,
            TIP_TIME
        ),
        "the held d, o and tip are the Receive read's"
    );
    let r = view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::NeedsTick);
    // No Recheck balance read: the card already agrees with the panel.
    let a = b.wallet_actions(&m, &node, 0, 0, &refuge);
    let rc = a.controls.iter().find(|c| c.label == "Receive").unwrap();
    assert!(!rc.enabled, "Receive off for the old epoch");
    assert_eq!(
        rc.line,
        refugium_words::wallet::receive_kind_changed("Origin")
    );
    assert!(rc.open_epoch.is_none());
    assert!(r.lines.is_empty());
}

#[test]
fn receive_epoch_unmoved_changes_nothing_held() {
    let (mut b, m, mut node, sc) = amounts_a();
    let held = b.epoch_values(&m, &node).unwrap().clone();
    assert_eq!(held.d, vec![FirstEpoch::Epoch(0)]);
    script_receive(&sc, TIP_HEIGHT + 7, &[addr(0, 0)], &["0.00000000"]);
    let api = AskingFirst::over(Constructed::address(&addr(0, 0)).opened(FirstEpoch::Epoch(5)));
    receive_read(&mut b, &m, &mut node, &sc, &api).unwrap();
    assert_eq!(
        api.asked.lock().unwrap().len(),
        1,
        "d only: o is not asked when d did not move"
    );
    assert_eq!(view(&b, &m, &node).state, ReceiveState::AddressReady);
    assert_eq!(
        b.epoch_values(&m, &node),
        Some(&held),
        "d, o and the tip stay the Recheck balance read's"
    );
}

#[test]
fn receive_epoch_moved_refusals_hold_one_tip() {
    // A refusal of d or of o at the Receive read's tip is held with the other value and the tip of
    // that same read, never beside the Recheck balance read's (no mixed values); the panel keeps
    // its texts and the card fails closed.
    let line = "mr: the tip is below the card's anchor".to_owned();
    let o_line = "mr: o refused".to_owned();
    for (case, d, o) in [
        (
            "o refused",
            FirstEpoch::Epoch(1),
            FirstEpoch::Refused(o_line.clone()),
        ),
        (
            "d refused",
            FirstEpoch::Refused(line.clone()),
            FirstEpoch::Epoch(1),
        ),
        (
            "both refused",
            FirstEpoch::Refused(line.clone()),
            FirstEpoch::Refused(o_line.clone()),
        ),
        ("d none", FirstEpoch::None, FirstEpoch::Epoch(1)),
    ] {
        let (mut b, m, mut node, sc) = amounts_a();
        let refuge = refuge0(&m, &node);
        script_receive(&sc, TIP_HEIGHT + 7, &[addr(0, 0)], &["0.00000000"]);
        let api = AskingFirst::over(
            Constructed::address(&addr(0, 0))
                .first(d.clone())
                .opened(o.clone()),
        );
        receive_read(&mut b, &m, &mut node, &sc, &api).unwrap();
        assert_eq!(
            *api.asked.lock().unwrap(),
            asked_d_then_o(TIP_HEIGHT as u32 + 7),
            "{case}"
        );
        let v = b.epoch_values(&m, &node).unwrap();
        assert_eq!(
            (v.d.clone(), v.o.clone(), v.blocks, v.mediantime),
            (vec![d.clone()], vec![o.clone()], TIP_HEIGHT + 7, TIP_TIME),
            "{case}"
        );
        let r = view(&b, &m, &node);
        if let FirstEpoch::Refused(l) = &d {
            assert_eq!(r.state, ReceiveState::DepositRefused);
            assert_eq!(
                r.lines,
                [refugium_view::wallet::texts::d_unknown(&refuge), l.clone()]
            );
        } else {
            assert_eq!(r.state, ReceiveState::NeedsTick);
            assert!(r.lines.is_empty());
        }
        let a = b.wallet_actions(&m, &node, 0, 0, &refuge);
        let rc = a.controls.iter().find(|c| c.label == "Receive").unwrap();
        assert!(!rc.enabled, "{case}: Receive off");
        if matches!(d, FirstEpoch::Refused(_)) {
            assert_eq!(rc.line, r.lines[0]);
        } else {
            assert_eq!(
                rc.line,
                refugium_words::wallet::receive_kind_changed("Origin")
            );
        }
        if let FirstEpoch::Refused(l) = &d {
            assert_eq!(b.wallet_refusal(&m, &node, 0).as_ref(), Some(l), "{case}");
        }
    }
}

#[test]
fn receive_epoch_moved_then_back_to_e_hands_out_and_holds() {
    // The held d(0) is 1 (a Recheck balance read before the tip went back); at the Receive read's
    // own tip d(0) = 0 = e: the address is handed out and the new d, o and tip are held.
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read_a(&sc);
    let first = Constructed::none().first(FirstEpoch::Epoch(1));
    b.read(&m, &mut node, &mut sc.clone(), &CLOCK, AT, &first)
        .unwrap();
    sc.clear();
    assert_eq!(
        b.epoch_values(&m, &node).unwrap().d,
        vec![FirstEpoch::Epoch(1)]
    );
    script_receive_at(&sc, 0);
    let api = AskingFirst::over(Constructed::address(&addr(0, 0)).opened(FirstEpoch::Epoch(0)));
    receive_read(&mut b, &m, &mut node, &sc, &api).unwrap();
    assert_eq!(view(&b, &m, &node).state, ReceiveState::AddressReady);
    assert_eq!(api.asked.lock().unwrap().len(), 2, "d moved: o asked too");
    let v = b.epoch_values(&m, &node).unwrap();
    assert_eq!(
        (v.d.clone(), v.o.clone()),
        (vec![FirstEpoch::Epoch(0)], vec![FirstEpoch::Epoch(0)])
    );
    let refuge = refuge0(&m, &node);
    let a = b.wallet_actions(&m, &node, 0, 0, &refuge);
    assert!(
        a.controls
            .iter()
            .find(|c| c.label == "Receive")
            .unwrap()
            .enabled
    );
}

// ---- RW-2 group D: the walk's limit pins Receive to index 0 (spec 3.3.8; PLAN line 377) ----

/// A Receive read with index 0 paid and index 1 unpaid; `pinned` is the walk's limit.
fn paid_zero_read(pinned: bool) -> (ReceiveView, usize) {
    let (mut b, m, mut node, sc) = amounts_a();
    let n = sc.events().len();
    script_receive(
        &sc,
        TIP_HEIGHT,
        &[addr(0, 0), addr(0, 1)],
        &["0.00100000", "0.00000000"],
    );
    let mut core = sc.clone();
    let mut call = b
        .begin_receive_wallet(
            &m,
            &mut node,
            0,
            0,
            refugium_view::balance::ReceiveStart::ShowNext,
        )
        .unwrap();
    if pinned {
        call.pin_first();
    }
    let done = big(|| refugium_view::balance::run_receive(call, &mut core, &CLOCK, &REAL));
    b.finish_receive(&m, &mut node, done);
    (view(&b, &m, &node), calls_with(&sc, n).len())
}

#[test]
fn receive_pinned_read_stops_at_index_zero() {
    let (free, _) = paid_zero_read(false);
    assert_eq!(
        free.index,
        Some(1),
        "without the limit: the next unused index"
    );
    let (pinned, calls) = paid_zero_read(true);
    assert_eq!(pinned.state, ReceiveState::AddressReady);
    assert_eq!(pinned.index, Some(0), "index 0 only while the limit holds");
    assert_eq!(pinned.address, Some(addr(0, 0)));
    assert_eq!(
        calls, 2,
        "one tip read and one derivation; no payment search"
    );
}

/// A saved finished setup of `card` with the given walk records (none, or one or both).
fn saved_item(card: &[String], walk: &[(u16, Vec<u8>)]) -> refugium_view::saveload::format::Body {
    use refugium_view::saveload::format::{Body, Item, KIND_CARD_TEXT, KIND_CREATE_DRAFT, Record};
    let rec = |kind: u16, data: Vec<u8>| Record {
        kind,
        tier: 2,
        data,
    };
    let mut records = vec![
        rec(KIND_CARD_TEXT, card.join("\n").into_bytes()),
        rec(KIND_CREATE_DRAFT, b"{}".to_vec()),
    ];
    records.extend(walk.iter().map(|(k, d)| rec(*k, d.clone())));
    Body {
        items: vec![Item {
            id: [7; 16],
            kind: 3,
            saved_at: 1,
            records,
        }],
    }
}

fn two_seed_walk() -> refugium_view::create::walk::Walk {
    use mr_codec::paths::Quorum;
    use refugium_view::create::walk::{Walk, WalkInput, WalkPath, WalkRefuge, WalkSeed};
    let seed = |letter: char| WalkSeed {
        letter,
        person: "Ann".to_owned(),
        label: format!("Seed {letter}"),
        fp: "0123abcd".to_owned(),
        root: None,
        brought: false,
        passphrase: false,
        device: String::new(),
    };
    Walk::new(WalkInput {
        seeds: vec![seed('A'), seed('B')],
        refuges: vec![WalkRefuge {
            name: "Savings".to_owned(),
            epoch: 0,
            seat_letters: vec!['A', 'B'],
            first_address: "tb1qexample".to_owned(),
            paths: vec![WalkPath {
                quorum: Quorum::Sets(vec![[0u8, 1].into()]),
                keys: [0u8, 1].into(),
                locked: false,
            }],
        }],
        hot: None,
        phone_label: None,
        connected: false,
        skip: false,
        network: "signet".to_owned(),
        words_qr: false,
        unchecked_warn: false,
    })
}

#[test]
fn receive_limit_of_a_saved_item_follows_its_walk() {
    use refugium_view::balance::receive_limit;
    use refugium_view::create::walk::RcvCondition;
    use refugium_view::saveload::format::{KIND_WALK_INPUT, KIND_WALK_RECORD};
    let card = vec!["mr1qcard".to_owned()];
    let mut w = two_seed_walk();
    let bytes = |w: &refugium_view::create::walk::Walk| {
        vec![
            (KIND_WALK_INPUT, w.input().to_bytes()),
            (KIND_WALK_RECORD, w.record().to_bytes()),
        ]
    };
    let n = receive_limit(&saved_item(&card, &bytes(&w)), &card, 0, 0).expect("limited");
    assert_eq!(n.condition, RcvCondition::None);
    assert!(
        n.text
            .starts_with("Only the first address is shown: no signing device")
    );
    assert!(w.answer_fp('A', true).is_none());
    assert!(w.answer_addr('A', 0, true).is_some());
    let n = receive_limit(&saved_item(&card, &bytes(&w)), &card, 0, 0).expect("one of two");
    assert_eq!(n.condition, RcvCondition::Part);
    assert!(w.answer_fp('B', true).is_none());
    assert!(w.answer_addr('B', 0, true).is_some());
    assert!(
        receive_limit(&saved_item(&card, &bytes(&w)), &card, 0, 0).is_none(),
        "lifted"
    );
    // Another card, or a refuge the walk does not hold, is not this item's.
    let other = vec!["mr1qother".to_owned()];
    assert!(receive_limit(&saved_item(&card, &bytes(&two_seed_walk())), &other, 0, 0).is_none());
    let n = receive_limit(&saved_item(&card, &bytes(&two_seed_walk())), &card, 5, 0)
        .expect("a refuge the walk lacks fails closed");
    assert_eq!(n.condition, RcvCondition::None);
}

#[test]
fn receive_limit_fails_closed_on_an_unreadable_walk() {
    use refugium_view::balance::receive_limit;
    use refugium_view::create::walk::RcvCondition;
    use refugium_view::saveload::format::{KIND_WALK_INPUT, KIND_WALK_RECORD};
    let card = vec!["mr1qcard".to_owned()];
    let bad = saved_item(
        &card,
        &[
            (KIND_WALK_INPUT, b"x".to_vec()),
            (KIND_WALK_RECORD, b"y".to_vec()),
        ],
    );
    assert_eq!(
        receive_limit(&bad, &card, 0, 0).unwrap().condition,
        RcvCondition::None
    );
    let half = saved_item(
        &card,
        &[(KIND_WALK_INPUT, two_seed_walk().input().to_bytes())],
    );
    assert_eq!(
        receive_limit(&half, &card, 0, 0).unwrap().condition,
        RcvCondition::None
    );
    assert!(
        receive_limit(&saved_item(&card, &[]), &card, 0, 0).is_none(),
        "an item with no walk at all is one made before the walk existed"
    );
}

/// Review (a): the limit is checked against (k, e). A walk lifted at epoch 0 does not lift
/// Receive of the wallet at another epoch: index 0 only, OP-RCV-EPOCH.
#[test]
fn receive_limit_checks_the_wallet_epoch() {
    use refugium_view::balance::receive_limit;
    use refugium_view::create::walk::RcvCondition;
    use refugium_view::saveload::format::{KIND_WALK_INPUT, KIND_WALK_RECORD};
    let card = vec!["mr1qcard".to_owned()];
    let mut w = two_seed_walk();
    for l in ['A', 'B'] {
        assert!(w.answer_fp(l, true).is_none());
        assert!(w.answer_addr(l, 0, true).is_some());
    }
    let body = saved_item(
        &card,
        &[
            (KIND_WALK_INPUT, w.input().to_bytes()),
            (KIND_WALK_RECORD, w.record().to_bytes()),
        ],
    );
    assert!(
        receive_limit(&body, &card, 0, 0).is_none(),
        "lifted at its own epoch"
    );
    let n = receive_limit(&body, &card, 0, 1).expect("another epoch is registered on its own");
    assert_eq!(n.condition, RcvCondition::OtherWallet);
}

/// Review (b): an item that holds walk records but whose card or draft record is missing or
/// duplicated limits Receive (closed) instead of being skipped.
#[test]
fn receive_limit_item_with_walk_but_broken_card_records_fails_closed() {
    use refugium_view::balance::receive_limit;
    use refugium_view::create::walk::RcvCondition;
    use refugium_view::saveload::format::{
        KIND_CARD_TEXT, KIND_CREATE_DRAFT, KIND_WALK_INPUT, KIND_WALK_RECORD,
    };
    let card = vec!["mr1qcard".to_owned()];
    let w = two_seed_walk();
    let walk = [
        (KIND_WALK_INPUT, w.input().to_bytes()),
        (KIND_WALK_RECORD, w.record().to_bytes()),
    ];
    let mut dup_card = saved_item(&card, &walk);
    let again = dup_card.items[0].records[0].clone();
    dup_card.items[0].records.push(again);
    let mut no_draft = saved_item(&card, &walk);
    no_draft.items[0]
        .records
        .retain(|r| r.kind != KIND_CREATE_DRAFT);
    let mut no_card = saved_item(&card, &walk);
    no_card.items[0]
        .records
        .retain(|r| r.kind != KIND_CARD_TEXT);
    for (what, body) in [
        ("duplicated card", dup_card),
        ("no draft", no_draft),
        ("no card", no_card),
    ] {
        let n = receive_limit(&body, &card, 0, 0).unwrap_or_else(|| panic!("{what}: not closed"));
        assert_eq!(n.condition, RcvCondition::None, "{what}");
    }
}

#[test]
fn receive_limit_legacy_note_kept() {
    assert!(
        refugium_view::balance::receive_limit(
            &saved_item(&["mr1qcard".to_owned()], &[]),
            &["mr1qcard".to_owned()],
            0,
            0
        )
        .is_none(),
        "an item with no walk at all is one made before the walk existed"
    );
}

fn count_device(w: &mut refugium_view::create::walk::Walk, letter: char) {
    assert!(w.answer_fp(letter, true).is_none());
    assert!(w.answer_addr(letter, 0, true).is_some());
}
fn lifted_at(epoch: u64) -> refugium_view::create::walk::Walk {
    let mut w = two_seed_walk();
    w.set_epoch(0, epoch);
    w.set_first_address(0, "tb1qexample");
    count_device(&mut w, 'A');
    count_device(&mut w, 'B');
    w
}
#[test]
fn rc_limit_not_lifted() {
    use refugium_view::create::walk::RcvCondition;
    let mut w = two_seed_walk();
    let n = w.limit_note(0, 1).unwrap();
    assert_eq!(n.condition, RcvCondition::None);
    assert!(n.text.contains("Savings"));
    count_device(&mut w, 'A');
    let n = w.limit_note(0, 1).unwrap();
    assert_eq!(n.condition, RcvCondition::Part);
    assert!(n.text.contains('B'), "{}", n.text);
}
#[test]
fn rc_limit_other_wallet() {
    use refugium_view::create::walk::RcvCondition;
    let w = lifted_at(0);
    let n = w.limit_note(0, 1).unwrap();
    assert_eq!(n.condition, RcvCondition::OtherWallet);
    assert!(
        n.text.contains("Origin of Savings, not with Epoch I"),
        "{}",
        n.text
    );
    assert!(n.skip_note.is_none() && n.unchecked_note.is_none());
    assert!(w.limit_note(0, 0).is_none());
}
#[test]
fn rc_limit_old_counts_survive_a_move() {
    use refugium_view::create::walk::RcvCondition;
    let mut w = lifted_at(0);
    w.set_epoch(0, 1);
    assert!(w.limit_note(0, 0).is_none());
    assert_eq!(w.limit_note(0, 1).unwrap().condition, RcvCondition::Epoch);
    assert_eq!(w.limit_note(0, 2).unwrap().condition, RcvCondition::None);
    assert!(
        w.limit_note(0, 2)
            .unwrap()
            .text
            .contains("checked with an earlier wallet of Savings")
    );
}
#[test]
fn rc_limit_two_epochs_counted() {
    use refugium_view::create::walk::{RcvCondition, Walk};
    // A device stores its last comparison per refuge. Separate signing paths
    // let the walk retain real comparisons for both epochs at the same time.
    let mut input = two_seed_walk().input().clone();
    input.refuges[0].paths[0].quorum =
        mr_codec::paths::Quorum::Sets(vec![[0u8].into(), [1u8].into()]);
    let mut w = Walk::new(input);
    count_device(&mut w, 'A');
    w.set_epoch(0, 1);
    w.set_first_address(0, "tb1qsecond");
    count_device(&mut w, 'B');
    assert!(w.limit_note(0, 0).is_none());
    assert!(w.limit_note(0, 1).is_none());
    assert_eq!(
        w.limit_note(0, 2).unwrap().condition,
        RcvCondition::OtherWallet
    );
}
fn pair_limit(
    second: &refugium_view::create::walk::Walk,
    reverse: bool,
) -> Option<refugium_view::create::walk::ReceiveNote> {
    use refugium_view::saveload::format::{KIND_WALK_INPUT, KIND_WALK_RECORD};
    let card = vec!["mr1qcard".to_owned()];
    let item = |w: &refugium_view::create::walk::Walk| {
        saved_item(
            &card,
            &[
                (KIND_WALK_INPUT, w.input().to_bytes()),
                (KIND_WALK_RECORD, w.record().to_bytes()),
            ],
        )
    };
    let mut body = item(&lifted_at(0));
    body.items.extend(item(second).items);
    body.items[1].id = [8; 16];
    if reverse {
        body.items.reverse();
    }
    refugium_view::balance::receive_limit(&body, &card, 0, 1)
}
#[test]
fn rc_limit_two_items() {
    use refugium_view::create::walk::RcvCondition;
    let mut w = two_seed_walk();
    count_device(&mut w, 'A');
    for reverse in [false, true] {
        assert_eq!(
            pair_limit(&w, reverse).unwrap().condition,
            RcvCondition::Part
        );
    }
}
#[test]
fn rc_limit_two_items_same_epoch() {
    for reverse in [false, true] {
        assert!(pair_limit(&lifted_at(1), reverse).is_none());
    }
}

#[path = "regtest_support/cards.rs"]
mod skp_cards;

#[test]
fn skp_receive_one_holder() {
    use refugium_view::epoch::Kind;
    use refugium_view::wallet::{ChoiceInput, choice_text, wallet_descriptor};
    let made = skp_cards::mint(
        "wsh(or_i(pk(@0),and_v(v:multi(2,@1,@2),older(52560))))",
        3,
        324700,
        1_790_985_704,
        skp_cards::Delta::None,
    );
    let req = mr_codec::api::ExportRequest {
        card: made.card.split_whitespace().map(str::to_owned).collect(),
        keys: mr_codec::api::KeyRequest {
            keys: mr_codec::api::record_plates(
                made.card.split_whitespace().map(str::to_owned).collect(),
                (0..3).map(skp_cards::record).collect(),
                MrNetwork::Signet,
                mr_codec::api::PlateUse::Cut,
            )
            .unwrap(),
            ..Default::default()
        },
        height: Some(324700),
        time: Some(1_790_985_704),
        ..Default::default()
    };
    let before = mr_codec::api::export(
        req,
        MrNetwork::Signet,
        &mut mr_codec::api::ScriptedIo::new(""),
    )
    .result
    .ok()
    .unwrap()
    .1;
    let choice = |ds: &[WatchDescriptor]| {
        let d = wallet_descriptor(ds, 0, 0).unwrap();
        let text = choice_text(
            &ChoiceInput {
                k: 0,
                e: 0,
                kind: Kind::TakesDeposits,
                refuge: "Savings",
                suggested: true,
                label: &d.label,
                descriptor: &d.descriptor,
                roles_known: false,
                blocks: 324700,
                mediantime: 1_790_985_704,
                date_passed: false,
            },
            &|n| n.to_string(),
        );
        let address = mr_codec::export::addresses(&d.descriptor, [0, 0], MrNetwork::Signet)
            .unwrap()
            .remove(0);
        (d.label.clone(), text, address)
    };
    let original = choice(&before);
    assert!(
        original.1.contains("52,560") || original.1.contains("52560"),
        "{}",
        original.1
    );
    for reverse in [false, true] {
        let mut plates = made.plates.iter().map(String::as_str).collect::<Vec<_>>();
        if reverse {
            plates.reverse();
        }
        let mut m = watch_support::model(&made.card, &plates, &[]);
        let (mut node, sc) = watch_support::connected();
        watch_support::check(&mut m, &mut node, &sc);
        sc.reply(Method::ListWallets, serde_json::json!([made.wallet()]));
        watch_support::items_4_5(&sc, &[]);
        watch_support::import_all(&sc, 2);
        watch_support::watch(&mut m, &mut node, &sc);
        let shown = m.step6(&node, Duration::ZERO);
        assert_eq!(
            shown.state,
            refugium_view::restore::Step6State::Watching,
            "{:?}",
            shown.lines
        );
        assert_eq!(choice(&m.kept(&node).unwrap().descriptors), original);
    }
}
