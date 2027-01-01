//! Receive offers only watched slot-zero wallets inside the hand-out horizon.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod balance_support;
mod send_support;
mod watch_support;
use mr_codec::api::WatchDescriptor;
use refugium_view::balance::{FirstEpoch, choice::*};
use refugium_view::epoch::{EpochValues, Kind};

#[test]
fn rc_choosable() {
    let desc = |k: usize, e: u64, slot: usize, change| WatchDescriptor {
        label: format!("member ({e}, {slot}) Savings; shape {k} (id 3f2a9c01)"),
        descriptor: String::new(),
        change,
        discovery: false,
    };
    let mut v = EpochValues {
        d: vec![FirstEpoch::Epoch(1)],
        o: vec![FirstEpoch::Epoch(1)],
        limit: vec![Some(2)],
        ..EpochValues::default()
    };
    let mut ds = vec![desc(0, 0, 0, false)];
    assert_eq!(choosable(&ds, &v, 0), [0]);
    ds.extend([
        desc(0, 3, 0, false),
        desc(0, 2, 0, false),
        desc(0, 1, 0, false),
        desc(0, 1, 0, false),
        desc(1, 4, 0, false),
        desc(0, 5, 1, false),
        desc(0, 6, 0, true),
    ]);
    assert_eq!(choosable(&ds, &v, 0), [0, 1, 2]);
    v.limit[0] = None;
    let listed = choosable(&ds, &v, 0);
    assert_eq!(listed, [0, 1, 2, 3]);
    assert_eq!(suggested(&listed, &v.d[0]), Some(1));
    assert_eq!(suggested(&listed, &FirstEpoch::Epoch(4)), None);
    v.d[0] = FirstEpoch::None;
    assert_eq!(choosable(&ds, &v, 0), listed);
    assert_eq!(suggested(&listed, &v.d[0]), None);
    v.d[0] = FirstEpoch::Refused("no answer".into());
    assert!(choosable(&ds, &v, 0).is_empty());
    assert!(choosable(&ds, &v, 1).is_empty());
}

#[test]
fn rc_needs_tick() {
    use FirstEpoch::{Epoch, Refused};
    let refused = Refused("no answer".into());
    for (e, o, kind, tick) in [
        (0, Epoch(1), Kind::Open, true),
        (0, Epoch(0), Kind::InsideLead, true),
        (1, refused.clone(), Kind::TakesDeposits, false),
        (2, refused.clone(), Kind::Later, false),
    ] {
        assert_eq!(receive_kind(e, &Epoch(1), &o), Some(kind));
        assert_eq!(needs_tick(kind), tick);
    }
    assert_eq!(receive_kind(0, &refused, &Epoch(1)), None);
}

#[test]
fn rc_receive_kind() {
    let refused = FirstEpoch::Refused("no answer".into());
    let d = FirstEpoch::Epoch(1);
    assert_eq!(
        [0, 1, 2].map(|e| receive_kind(e, &d, &refused)),
        [
            Some(Kind::Open),
            Some(Kind::TakesDeposits),
            Some(Kind::Later)
        ]
    );
    assert_eq!(receive_kind(1, &refused, &d), None);
}

#[test]
fn rc_deposit_wording() {
    use refugium_words::{variants, wallet};
    assert!(wallet::none_receivable("Savings").ends_with("so mr names none of them for deposits."));
    assert_eq!(
        wallet::your_coins_go_to_the_wallet("Epoch II"),
        "Your coins go to Epoch II, the wallet that suits a deposit today, with a later date."
    );
    assert!(
        variants::to_keep_these_coins_closed_to("Epoch II")
            .ends_with("the epoch that suits a deposit today.")
    );
    assert!(refugium_view::texts::FW_ITEMS.contains(&"Receive. Pick a wallet, and Refugium opens it. If one is marked Suggested, it suits a deposit today."));
}

use refugium_view::wallet::{
    ChoiceInput, PickerRowKind as Row, ReceiveEntry, choice_text, picker::entry,
};
fn label(k: usize, e: u64, paths: &str) -> String {
    format!(
        "member ({e}, 0) [card 0af3092e]: chain 0, change chain 1; {paths}; shape {k} (id 41a87051)"
    )
}
fn pick(n: usize, end: u64, d: FirstEpoch, expanded: &[usize]) -> ReceiveEntry {
    let names = [(0, "Savings"), (1, "Family")];
    let mut ds = Vec::new();
    for k in 0..n {
        for e in 0..=end {
            let h = ["400,000", "912,560", "965,120", "1,017,680"][e as usize];
            ds.push(WatchDescriptor {
                label: label(k, e, &format!("@0 any time; @1 from height {h}")),
                change: false,
                descriptor: String::new(),
                discovery: false,
            });
        }
    }
    let v = EpochValues {
        blocks: 850000,
        mediantime: 1800000000,
        d: vec![d; n],
        o: vec![FirstEpoch::Epoch(1); n],
        limit: vec![Some(end); n],
        ..Default::default()
    };
    entry(&names[..n], &ds, &v, true, expanded)
}
fn rows(e: ReceiveEntry) -> Vec<refugium_view::wallet::PickerRow> {
    let ReceiveEntry::Pick(p) = e else {
        panic!("picker expected")
    };
    p.rows
}
#[test]
fn rc_picker_one_refuge() {
    let r = rows(pick(1, 3, FirstEpoch::Epoch(1), &[]));
    assert_eq!(
        r.iter()
            .map(|a| (a.kind, a.heading.as_str(), a.e))
            .collect::<Vec<_>>(),
        [
            (Row::Suggested, "Savings, Epoch I", 1),
            (Row::Other, "Savings, Origin", 0),
            (Row::Other, "Savings, Epoch II", 2),
            (Row::Other, "Savings, Epoch III", 3)
        ]
    );
    assert_eq!(r[0].tag, "Suggested");
    assert!(
        r.iter()
            .all(|a| a.enabled && a.refuge == "Savings" && a.k == 0)
    );
    assert!(
        r[0].label
            .starts_with("Savings, Epoch I, suggested: Deposits go to Epoch I")
    );
}
#[test]
fn rc_picker_two_refuges() {
    let r = rows(pick(2, 3, FirstEpoch::Epoch(1), &[]));
    assert_eq!(
        r.iter().map(|a| a.kind).collect::<Vec<_>>(),
        [Row::Suggested, Row::Toggle, Row::Suggested, Row::Toggle]
    );
    assert_eq!(r[1].label, "Other wallets of Savings");
    assert_eq!(r[3].label, "Other wallets of Family");
    let r = rows(pick(2, 3, FirstEpoch::Epoch(1), &[0]));
    assert_eq!(r[1].label, "Hide the other wallets of Savings");
    assert_eq!(r.len(), 7);
    assert!(r[2..5].iter().all(|a| a.kind == Row::Other && a.k == 0));
    assert_eq!((r[5].k, r[5].e, r[5].refuge.as_str()), (1, 1, "Family"));
}
#[test]
fn rc_picker_skipped() {
    assert!(matches!(
        pick(1, 0, FirstEpoch::Epoch(0), &[]),
        ReceiveEntry::Open { k: 0, e: 0, .. }
    ));
    assert_eq!(rows(pick(1, 0, FirstEpoch::None, &[])).len(), 2);
}
#[test]
fn rc_picker_none_suggested() {
    let r = rows(pick(1, 3, FirstEpoch::None, &[]));
    assert_eq!(
        r[0].text,
        "No wallet is suggested: mr names no epoch of Savings for deposits today."
    );
    assert_eq!(r[0].kind, Row::NoneSuggested);
    assert!(!r[0].enabled);
    assert_eq!(r.len(), 5);
    assert!(r[1..].iter().all(|a| a.enabled && a.kind == Row::Other));
}
#[test]
fn rc_picker_not_watched() {
    let r = rows(pick(1, 3, FirstEpoch::Epoch(4), &[]));
    assert_eq!(r.len(), 5);
    assert!(!r[0].enabled);
    assert!(r[0].text.starts_with("Epoch IV suits a deposit today"));
}
#[test]
fn rc_picker_d_refused() {
    let r = rows(pick(1, 3, FirstEpoch::Refused("no".into()), &[]));
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].kind, Row::Unknown);
    assert!(!r[0].enabled);
    assert!(r[0].text.contains("mr refused"));
}
fn sentence(e: u64, kind: Kind, paths: &str) -> String {
    choice_text(
        &ChoiceInput {
            descriptor: "",
            k: 0,
            refuge: "Savings",
            e,
            kind,
            suggested: kind == Kind::TakesDeposits,
            label: &label(0, e, paths),
            roles_known: true,
            blocks: 850000,
            mediantime: 1800000000,
            date_passed: false,
        },
        &|h| format!("block {h}"),
    )
}
#[test]
fn rc_choice_text_open() {
    assert_eq!(
        sentence(0, Kind::Open, "@0 any time; @1 from height 400,000"),
        "Origin opened to your heirs at block 400,000, and it stays open: coins sent here later are open to your heirs at once."
    );
}
#[test]
fn rc_choice_text_inside_lead() {
    let s = sentence(0, Kind::InsideLead, "@0 any time; @1 from height 860,000");
    assert!(
        s.starts_with("Origin opens to your heirs at block 860,000")
            && s.ends_with("inside your lead time."),
        "{s}"
    );
}
#[test]
fn rc_choice_text_inside_lead_wait() {
    let s = sentence(
        0,
        Kind::InsideLead,
        "@0 any time; @1 each UTXO's confirmation + 13,140 blocks; @2 from height 875,000",
    );
    assert!(s.contains("875,000")&&s.ends_with("inside your lead time. A deposit confirmed in the next block opens to your heirs at block 863141."),"{s}");
}
#[test]
fn rc_choice_text_later() {
    assert_eq!(
        sentence(2, Kind::Later, "@0 any time; @1 from height 965,120"),
        "Epoch II opens to your heirs at block 965120."
    );
}
#[test]
fn rc_choice_text_suggested() {
    assert_eq!(
        sentence(
            1,
            Kind::TakesDeposits,
            "@0 any time; @1 from height 912,560"
        ),
        "Deposits go to Epoch I, which opens to your heirs at block 912560."
    );
}
#[test]
fn rc_choice_text_wait() {
    let s = sentence(
        2,
        Kind::Later,
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks",
    );
    assert!(s.starts_with("Each deposit opens to your heirs"), "{s}");
}
#[test]
fn rc_choice_text_date_ahead() {
    assert_eq!(
        sentence(0, Kind::Open, "@0 any time; @1 from 2033-05-18"),
        "On 2033-05-18, your heirs can spend every coin in this wallet."
    );
}
#[test]
fn rc_choice_text_date_beside_floor() {
    assert_eq!(
        sentence(
            0,
            Kind::Open,
            "@0 any time; @1 from 2028-01-18; @2 each UTXO's confirmation + 65,535 blocks (409 to 501 days) and from 2030-01-18"
        ),
        "Each deposit opens to your heirs 65,535 blocks (409 to 501 days) after it arrives or on 2030-01-18, whichever comes later. Every deposit in this epoch is also open to your heirs from 2028-01-18."
    );
}
#[test]
fn rc_choice_text_no_date() {
    assert_eq!(
        sentence(0, Kind::Open, "@0 any time"),
        "mr does not name Origin for deposits today."
    );
    assert_eq!(sentence(0, Kind::Later, "@0 any time"), "");
}

use refugium_view::wallet::{Actions, ActionsInput, actions};
fn card(e: u64, d: FirstEpoch, o: u64, limit: u64, ack: Option<Kind>) -> Actions {
    let kind = receive_kind(e, &d, &FirstEpoch::Epoch(o));
    let listed: Vec<_> = (0..=limit).collect();
    actions(&ActionsInput {
        locked_send: None,
        never_opens: false,
        refuge: "Savings",
        e,
        no_read: None,
        reading: None,
        descriptor: "wsh()",
        confirmed_coins: false,
        d: &d,
        independent_path_open: false,
        kind,
        target_listed: false,
        target_pending: false,
        no_any_time_text: "",
        suggested: suggested(&listed, &d),
        receive_listed: listed.contains(&e),
        receive_kind: kind,
        receive_ack: ack.is_some() && ack == kind,
        needs_tick_read: false,
    })
}
#[test]
fn rc_actions_suggested() {
    let r = &card(1, FirstEpoch::Epoch(1), 1, 3, None).controls[0];
    assert!(r.enabled && r.open_epoch.is_none() && r.note.is_none());
}
#[test]
fn rc_actions_later() {
    let r = &card(2, FirstEpoch::Epoch(1), 1, 3, None).controls[0];
    assert!(r.enabled);
    assert_eq!(r.open_epoch, Some(("Open Epoch I".into(), 1)));
    assert_eq!(
        r.note.as_deref(),
        Some("Epoch II is a later epoch than Epoch I, the wallet suggested for deposits now.")
    );
}
#[test]
fn rc_actions_suggested_not_listed() {
    let r = &card(0, FirstEpoch::Epoch(4), 1, 3, Some(Kind::Open)).controls[0];
    assert!(r.enabled && r.open_epoch.is_none() && r.note.is_none());
}
#[test]
fn rc_actions_open() {
    for ack in [None, Some(Kind::Open), Some(Kind::InsideLead)] {
        let r = &card(0, FirstEpoch::Epoch(1), 1, 3, ack).controls[0];
        assert_eq!(r.open_epoch, Some(("Open Epoch I".into(), 1)));
        assert_eq!(r.enabled, ack == Some(Kind::Open));
        if !r.enabled {
            assert_eq!(
                r.line,
                "Receive turns on when the box under Receive here is ticked."
            );
        }
    }
}
#[test]
fn rc_actions_beyond() {
    let r = &card(3, FirstEpoch::Epoch(1), 1, 2, None).controls[0];
    assert!(!r.enabled && r.line.starts_with("Epoch III is too far ahead"));
}
#[test]
fn rc_actions_none_suggested() {
    let a = card(0, FirstEpoch::None, 3, 3, Some(Kind::Open));
    assert!(a.controls[0].enabled);
    assert!(a.controls.iter().any(|r| r.label == "Move forward"
        && !r.enabled
        && r.line.ends_with("so mr names none of them for deposits.")));
}

use balance_support::*;
use mr_codec::api::{AddressRequest, FirstReceivableEpochRequest, Io, Network, Outcome};
use refugium_node::{core::Method, fake::ScriptedCore, node::Node};
use refugium_view::{
    balance::{AddressApi, BalanceModel, ReceiveStart, ReceiveState, ReceiveView},
    restore::RestoreModel,
};
use std::{sync::Mutex, time::Duration};
use watch_support::*;

struct Api {
    d: FirstEpoch,
    o: u64,
    target: u64,
    deadline: bool,
    leads: Mutex<Vec<u32>>,
    inner: Constructed,
}
impl Api {
    fn new(d: u64, o: u64, target: u64, deadline: bool) -> Self {
        Self {
            d: FirstEpoch::Epoch(d),
            o,
            target,
            deadline,
            leads: Mutex::default(),
            inner: Constructed::address(&addr(0, 0)),
        }
    }
}
impl AddressApi for Api {
    fn first_receivable_epoch(
        &self,
        req: FirstReceivableEpochRequest,
        _: Network,
        _: &mut dyn Io,
    ) -> FirstEpoch {
        self.leads.lock().unwrap().push(req.min_lead);
        if req.min_lead == 0 {
            FirstEpoch::Epoch(self.o)
        } else {
            self.d.clone()
        }
    }
    fn address(&self, req: AddressRequest, n: Network, io: &mut dyn Io) -> Outcome<Option<String>> {
        assert_eq!(
            (req.epoch, req.slot, req.shape, req.index),
            (self.target, 0, None, 0)
        );
        assert_eq!(req.guards.min_lead, 180);
        assert_eq!(req.guards.accept_deadline, self.deadline);
        assert!(!req.guards.beyond_horizon);
        self.inner.address(req, n, io)
    }
}
struct Session {
    b: BalanceModel,
    m: RestoreModel,
    node: Node,
    sc: ScriptedCore,
}
impl Session {
    fn new(d: u64, o: u64) -> Self {
        use refugium_view::saveload::format::{
            KIND_CARD_DIGEST, KIND_CARD_TEXT, KIND_KIT_NOTES, KIND_NETWORK, KIND_PLATE,
            KIND_SEAT_CHECK, Record,
        };
        let rec = |kind, tier, text: &str| Record {
            kind,
            tier,
            data: text.as_bytes().to_vec(),
        };
        let mut m = RestoreModel::new();
        assert!(m.from_setup(&[
            rec(KIND_CARD_TEXT, 2, CARD),
            rec(KIND_CARD_DIGEST, 2, ""),
            rec(KIND_NETWORK, 2, "signet"),
            rec(KIND_PLATE, 1, &format!("@0={PLATE0}")),
            rec(KIND_PLATE, 1, &format!("@1={PLATE1}")),
            rec(KIND_SEAT_CHECK, 1, SC0),
            rec(KIND_SEAT_CHECK, 1, SC1),
            rec(
                KIND_KIT_NOTES,
                2,
                "  refuge 0 \"Savings\" (shape 0, id 3f2a9c01): 1 spending path"
            )
        ]));
        let ds = (0..=3)
            .flat_map(|e| {
                let h = ["400,000", "912,560", "965,120", "1,017,680"][e as usize];
                [
                    send_support::wd(
                        &label(0, e, &format!("@0 any time; @1 from height {h}")),
                        &format!("wsh(wallet{e})#aaaaaaaa"),
                        false,
                    ),
                    send_support::wd("", &format!("wsh(change{e})#aaaaaaaa"), true),
                ]
            })
            .collect();
        let (_, b, m, node, sc) = send_support::watching_set_in(m, ds, &[]);
        let mut s = Self { b, m, node, sc };
        s.balance(d, o);
        s
    }
    fn balance(&mut self, d: u64, o: u64) {
        self.sc.clear();
        script_read(
            &self.sc,
            850000,
            &unspent(&[]),
            &balances("0.00000000", "0.00000000"),
        );
        self.b
            .read(
                &self.m,
                &mut self.node,
                &mut self.sc.clone(),
                &CLOCK,
                AT,
                &Api::new(d, o, 0, false),
            )
            .unwrap();
    }
    fn get(&mut self, api: &Api) -> ReceiveView {
        self.sc.clear();
        script_receive(&self.sc, 850000, &[addr(0, 0)], &["0.00000000"]);
        receive_read_wallet(
            &mut self.b,
            &self.m,
            &mut self.node,
            &self.sc,
            api,
            (0, api.target),
            ReceiveStart::ShowNext,
        )
        .unwrap();
        let r = self.b.receive(&self.m, &self.node, Duration::ZERO);
        if r.address.is_some() {
            assert_eq!(r.address, Some(addr(0, 0)));
            assert_eq!(r.wallet, Some((0, api.target)));
            let calls = calls_with(&self.sc, 0);
            let derive = calls
                .iter()
                .find(|(_, m, _)| *m == Method::DeriveAddresses)
                .unwrap();
            assert_eq!(derive.2[0], format!("wsh(wallet{})#aaaaaaaa", api.target));
        }
        r
    }
    fn denied(&mut self, api: &Api) {
        let start = self.sc.events().len();
        let r = self.get(api);
        assert_eq!(r.state, ReceiveState::NeedsTick);
        assert!(r.address.is_none() && r.lines.is_empty());
        assert_eq!(*api.inner.calls.lock().unwrap(), 0);
        assert_eq!(methods_from(&self.sc, start), [Method::GetBlockchainInfo]);
        let a = self
            .b
            .wallet_actions(&self.m, &self.node, 0, api.target, "Savings");
        assert!(
            !a.controls[0].enabled && a.controls[0].line.starts_with("No address was given:"),
            "{a:?}"
        );
        assert_eq!(self.b.receive_ack(), None);
    }
}
#[test]
fn rc_read_later() {
    let api = Api::new(1, 1, 2, false);
    assert_eq!(
        Session::new(1, 1).get(&api).state,
        ReceiveState::AddressReady
    );
    assert_eq!(*api.leads.lock().unwrap(), [180]);
}
fn consent(o: u64, kind: Kind) {
    let mut s = Session::new(1, o);
    s.b.set_receive_ack(Some((0, 0, kind)));
    let api = Api::new(1, o, 0, true);
    assert_eq!(s.get(&api).state, ReceiveState::AddressReady);
    assert_eq!(*api.leads.lock().unwrap(), [180, 0]);
}
#[test]
fn rc_read_open() {
    consent(1, Kind::Open);
}
#[test]
fn rc_read_inside_lead() {
    consent(0, Kind::InsideLead);
}
#[test]
fn rc_read_wrong_ack() {
    let mut s = Session::new(1, 1);
    s.b.set_receive_ack(Some((0, 0, Kind::InsideLead)));
    s.denied(&Api::new(1, 1, 0, true));
}
#[test]
fn rc_read_moved_on() {
    let mut s = Session::new(1, 1);
    s.denied(&Api::new(2, 1, 1, true));
    assert_eq!(
        s.b.epoch_values(&s.m, &s.node).unwrap().d[0],
        FirstEpoch::Epoch(2)
    );
    s.b.set_receive_ack(Some((0, 1, Kind::InsideLead)));
    assert_eq!(
        s.get(&Api::new(2, 1, 1, true)).state,
        ReceiveState::AddressReady
    );
}
#[test]
fn rc_read_o_moved() {
    let mut s = Session::new(2, 0);
    s.b.set_receive_ack(Some((0, 0, Kind::InsideLead)));
    s.denied(&Api::new(2, 1, 0, true));
    let v = s.b.epoch_values(&s.m, &s.node).unwrap();
    assert_eq!(
        (v.o[0].clone(), v.blocks, v.kind(0, 0)),
        (FirstEpoch::Epoch(1), 850000, Some(Kind::Open))
    );
    s.b.set_receive_ack(Some((0, 0, Kind::Open)));
    assert_eq!(
        s.get(&Api::new(2, 1, 0, true)).state,
        ReceiveState::AddressReady
    );
}
#[test]
fn rc_read_moved_back() {
    assert_eq!(
        Session::new(2, 1).get(&Api::new(1, 1, 2, false)).state,
        ReceiveState::AddressReady
    );
}
#[test]
fn rc_read_d_refused() {
    let mut api = Api::new(1, 1, 1, false);
    api.d = FirstEpoch::Refused("mr: refused".into());
    let r = Session::new(1, 1).get(&api);
    assert_eq!(r.state, ReceiveState::DepositRefused);
    assert_eq!(r.lines.last().unwrap(), "mr: refused");
    assert_eq!(*api.inner.calls.lock().unwrap(), 0);
}
#[test]
fn rc_read_addresses_disagree() {
    let mut api = Api::new(1, 1, 2, false);
    api.inner = Constructed::address(&addr(0, 1));
    let r = Session::new(1, 1).get(&api);
    assert_eq!(r.state, ReceiveState::AddressesDisagree);
    assert!(r.address.is_none());
    assert!(
        r.lines.join(" ").contains("Savings, Epoch II"),
        "{:?}",
        r.lines
    );
}
#[test]
fn rc_tick_goes() {
    let mut s = Session::new(1, 1);
    let ack = Some((0, 0, Kind::Open));
    s.b.set_receive_ack(ack);
    s.b.keep_receive_for(Some((0, 1)));
    s.b.keep_receive_for(Some((0, 0)));
    assert_eq!(s.b.receive_ack(), None);
    s.b.set_receive_ack(ack);
    s.balance(1, 0);
    assert_eq!(s.b.receive_ack(), None);
    s.b.set_receive_ack(Some((0, 0, Kind::InsideLead)));
    s.sc.clear();
    check_fast(&mut s.m, &mut s.node, &s.sc);
    watched(&mut s.m, &mut s.node);
    s.balance(1, 0);
    assert_eq!(s.b.receive_ack(), None);
}

#[test]
fn rc_recheck_drops_the_line() {
    let mut s = Session::new(1, 1);
    s.denied(&Api::new(1, 1, 0, true));
    s.balance(1, 1);
    let a = s.b.wallet_actions(&s.m, &s.node, 0, 0, "Savings");
    assert_eq!(
        a.controls[0].line,
        refugium_words::wallet::RECEIVE_NEEDS_TICK
    );
    assert_eq!(
        s.b.receive(&s.m, &s.node, Duration::ZERO).state,
        ReceiveState::Waiting
    );
}
#[test]
fn rc_recheck_keeps() {
    let mut s = Session::new(1, 1);
    s.b.set_receive_ack(Some((0, 0, Kind::Open)));
    assert!(s.get(&Api::new(1, 1, 0, true)).address.is_some());
    for o in [1, 0] {
        s.b.set_chain(s.b.chain_wallet(&s.m, &s.node));
        s.balance(1, o);
        assert_eq!(
            s.b.chain_follow_up(&s.m, &s.node),
            (o == 1).then_some((0, 0))
        );
        if o == 1 {
            assert!(s.get(&Api::new(1, 1, 0, true)).address.is_some());
        }
    }
    assert_eq!(s.b.receive_ack(), None);
    assert_eq!(s.b.receive(&s.m, &s.node, Duration::ZERO).address, None);
}

#[test]
fn rc_passed_floor_does_not_open_another_heirs_date() {
    let s = choice_text(
        &ChoiceInput {
            descriptor: "",
            k: 0,
            refuge: "Savings",
            e: 0,
            kind: Kind::Open,
            suggested: false,
            label: &label(
                0,
                0,
                "@0 any time; @1 each UTXO's confirmation + 13,140 blocks; @2 each UTXO's confirmation + 20,000 blocks and from height 364,700; @3 from height 464,700",
            ),
            roles_known: true,
            blocks: 364700,
            mediantime: 1800000000,
            date_passed: true,
        },
        &|h| format!("block {h}"),
    );
    assert!(s.contains("464,700") && s.contains("block 377841"), "{s}");
}

#[test]
fn rc_mixed_floors_keep_independent_height() {
    let s = sentence(
        0,
        Kind::Later,
        "@0 any time; @1 each UTXO's confirmation + 40,000 blocks; @2 from height 864,700; @3 each UTXO's confirmation + 41,000 blocks and from 2028-01-18",
    );
    assert!(
        s.contains("from height 864,700") && s.contains("40,000 blocks"),
        "{s}"
    );
}

#[test]
fn rc_keep_each_wait_with_its_own_floor() {
    for conditions in [
        "@1 from height 956764; @2 each UTXO's confirmation + 25256960 seconds; @3 from 2028-03-18 and each UTXO's confirmation + 2490 blocks",
        "@1 each UTXO's confirmation + 10,000 blocks and from 2030-01-01; @2 each UTXO's confirmation + 50,000 blocks and from 2027-01-01",
        "@1 each UTXO's confirmation + 1,036,800 seconds and from height 900,000; @2 from 2030-01-01",
    ] {
        for (kind, lead) in [
            (Kind::TakesDeposits, "Deposits go to Origin. "),
            (Kind::Later, ""),
        ] {
            assert_eq!(
                sentence(0, kind, &format!("@0 any time; {conditions}")),
                format!(
                    "{lead}Heir spending conditions: {}",
                    conditions.replace("; ", " or ")
                )
            );
        }
    }
}

#[test]
fn rc_short_sentence_preserves_one_opening() {
    for (paths, phrase) in [
        (
            "@0 any time; @1 from height 910000 and each UTXO's confirmation + 1000 blocks",
            "at block 910000",
        ),
        (
            "@0 any time; @1 from 2030-01-01 and each UTXO's confirmation + 1000 blocks; @2 from 2030-01-01 and each UTXO's confirmation + 345600 seconds",
            "on 2030-01-01, whichever comes later",
        ),
        (
            "@0 any time; @1 from height 910000; @2 from 2030-01-01",
            "at block 910000 or on 2030-01-01",
        ),
    ] {
        let s = sentence(0, Kind::Later, paths);
        assert!(s.contains(phrase), "{s}");
    }
}
