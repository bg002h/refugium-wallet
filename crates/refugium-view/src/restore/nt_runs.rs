//! SPEC_no_trace 6.2: step 6's run on a node with a chain, and what it leaves in the model.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::atomic::Ordering;
use std::time::Duration;

use mr_codec::api::{
    ExportRequest, Io, Network as MrNetwork, Outcome, Report, VerifyRequest, WatchDescriptor,
};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::{FakeEvent, ScriptedCore};
use refugium_node::node::{Clock, Network, Node, NodeState};
use serde_json::json;

use super::run::{RunCall, RunDone, StartPlan, run_watch};
use super::state::{StateBirth, WalletState};
use super::texts::*;
use super::*;
use crate::local::ItemKey;
use crate::local::record::MOST_COINS;
use crate::local::tests::{
    self as rig, NAME, chain_text, chains, coins, receive, top, watch as described,
};

const CARD: &str = "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
const OTHER_CARD: &str =
    "mr1ppgpq30yd2rzsggl74anyqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmkg9yptw4vm6mac";
const PLATE: &str = "mk1pppf4dpqpcq42f5mzjdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7rpmzutcucy57627 mk1pppf4dppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5s56ks9yxxaz0jljm740axm";
const SET_ID: &str = "52f7710efc8c50c5";
/// The last block's time in every chain here, and this computer's clock a little later.
const TIP_TIME: u64 = 1_790_985_704;
const NOW: u64 = TIP_TIME + 296;

struct FixedClock;
impl Clock for FixedClock {
    fn now(&self) -> u64 {
        NOW
    }
}

/// A Check that passes with these descriptors.
struct Api(Vec<WatchDescriptor>);

impl RestoreApi for Api {
    fn verify(&self, _: VerifyRequest, _: MrNetwork, _: &mut dyn Io) -> Outcome<()> {
        let mut report = Report::default();
        report.out = vec![
            format!("set id: {SET_ID}"),
            "card digest: 1122334455667788".to_owned(),
            "plate 1 → seat @0".to_owned(),
            "verify: passed".to_owned(),
        ];
        Outcome {
            report,
            result: Ok((0, ())),
        }
    }
    fn export(
        &self,
        _: ExportRequest,
        _: MrNetwork,
        _: &mut dyn Io,
    ) -> Outcome<Vec<WatchDescriptor>> {
        Outcome {
            report: Report::default(),
            result: Ok((0, self.0.clone())),
        }
    }
}

/// Restore, the node its jobs lock, and the chain Bitcoin Core answers from.
struct Rig {
    m: RestoreModel,
    node: Node,
    chain: rig::Node,
    texts: Vec<String>,
}

fn tip_reply(tip: u64) -> serde_json::Value {
    json!({
        "chain": "signet", "blocks": tip, "headers": tip, "time": NOW,
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        "signet_challenge": "512103ad",
    })
}

impl Rig {
    /// Checked, with the node's last block at `tip`.
    fn new(tip: u64, events: Vec<FakeEvent>, texts: &[String]) -> Rig {
        let mut r = Rig {
            m: RestoreModel::new(),
            node: Node::new(Network::signet(), "/nonexistent/.cookie".into()),
            chain: rig::Node::new(tip, events),
            texts: texts.to_vec(),
        };
        r.chain.sc.cookie("__cookie__:aaaa");
        r.connect(tip);
        r.fields();
        r.check();
        r
    }

    fn connect(&mut self, tip: u64) {
        let sc = ScriptedCore::new().synced_but(NOW, Method::GetBlockchainInfo, tip_reply(tip));
        let path = || "/nonexistent/.cookie".into();
        (self.node.connect_with(&sc.factory(), &FixedClock, &path)).unwrap();
        assert_eq!(self.node.state(), &NodeState::Synced);
    }

    fn fields(&mut self) {
        assert!(!self.m.edit_card(CARD));
        let i = self.m.add_plate();
        assert!(!self.m.edit_plate(i, &format!("@0={PLATE}")));
    }

    fn check(&mut self) {
        let tip = self.chain.chain().tip;
        let mut core = ScriptedCore::new();
        core.cookie("__cookie__:aaaa");
        core.reply(Method::GetBlockchainInfo, tip_reply(tip));
        let api = Api(described(&self.texts));
        let (m, node) = (&mut self.m, &mut self.node);
        std::thread::scope(|s| {
            std::thread::Builder::new()
                .stack_size(mr_codec::par::STACK_BYTES)
                .spawn_scoped(s, || m.check(node, &mut core, &FixedClock, &api))
                .unwrap()
                .join()
                .unwrap()
        })
        .unwrap();
        assert!(self.m.step5(&self.node).state.watchable());
    }

    fn run(&mut self, call: RunCall) {
        let mut core = self.chain.clone();
        (self.m).drive(&mut self.node, call, &mut core, &FixedClock, Duration::ZERO);
    }

    fn watch(&mut self) {
        let call = self.m.begin_watch(&mut self.node).unwrap();
        self.run(call);
    }

    fn go_on(&mut self) {
        let call = self.m.begin_again(&mut self.node).unwrap();
        self.run(call);
    }

    /// Run `call`, and press Cancel while Core answers for its batch number `batch`; with 0, just
    /// before the first one.
    fn run_stopped(&mut self, call: RunCall, batch: usize) {
        let cancel = call.cancel.clone();
        let (at, call_no) = match batch {
            0 => (Method::GetBlockchainInfo, 1),
            n => (Method::GetDescriptorActivity, n),
        };
        self.chain.before(move |n, method, _| {
            if method == at && n == call_no {
                cancel.store(true, Ordering::SeqCst);
            }
        });
        self.run(call);
        self.chain.before(|_, _, _| {});
    }

    fn watch_stopped(&mut self, batch: usize) {
        let call = self.m.begin_watch(&mut self.node).unwrap();
        self.run_stopped(call, batch);
    }

    /// The save file is closed and opened again, in a new run of the program: what Restore kept
    /// there, the wallet state and `record`.
    fn reopened(self, record: Option<Vec<u8>>) -> Rig {
        let draft = self.m.to_draft();
        let tip = self.chain.chain().tip;
        let events = self.chain.chain().events;
        let mut r = Rig {
            m: RestoreModel::new(),
            node: Node::new(Network::signet(), "/nonexistent/.cookie".into()),
            chain: rig::Node::new(tip, events),
            texts: self.texts,
        };
        r.chain.sc.cookie("__cookie__:aaaa");
        r.connect(tip);
        assert!(r.m.from_draft(&draft));
        r.m.set_held(record, Some(item(1)));
        r.check();
        r
    }

    fn step(&self) -> Step6 {
        self.m.step6(&self.node, Duration::ZERO)
    }

    fn from(&self) -> u64 {
        self.m.local_wallet().state().unwrap().from
    }

    fn record(&self) -> Option<Vec<u8>> {
        self.m.local_wallet().due(None)
    }

    fn state(&self) -> WalletState {
        self.m.wallet_state().unwrap().clone()
    }

    /// `scan_from`, the missing-payments line's state, and the birth's height and `fixed`.
    fn told(&self) -> (Option<u64>, Option<String>, Option<(u64, bool)>) {
        let w = self.state();
        (w.scan_from, w.missing, w.birth.map(|b| (b.height, b.fixed)))
    }

    /// The first height of each `getdescriptoractivity` that had blocks.
    fn first_asked(&self) -> Option<u64> {
        let asked = self.chain.asked();
        asked.iter().find_map(|(ends, _, _)| ends.map(|(a, _)| a))
    }
}

fn item(n: u8) -> ItemKey {
    (format!("/nonexistent/{n}").into(), [n; 16])
}

fn open() -> Option<String> {
    Some("open".to_owned())
}

fn code_1(height: u64) -> String {
    format!("wallet birth: signet {height} 2026-10-02 Ann")
}

fn labels(s: &Step6) -> Vec<&'static str> {
    s.actions.iter().map(|a| a.label).collect()
}

// 2026-10-02, 00:00 UTC, is 144.2 blocks before the last one: H of that date is tip - 145.

/// Without a birth and without a month: the floor.
#[test]
fn nt_run_starts_at_the_floor() {
    let c = chains(0..2);
    // Below signet's floor of 300,000 the floor is 0: the birth is observed, no line shows.
    let mut r = Rig::new(3_000, vec![], &c);
    r.watch();
    assert_eq!(r.step().state, Step6State::Watching);
    assert_eq!((r.from(), r.first_asked()), (1, Some(1)));
    assert_eq!(r.told(), (Some(0), None, Some((2_856, false))));
    assert_eq!(r.m.missing_line(&r.node), None);
    // A payment fixes it.
    let mut r = Rig::new(3_000, vec![receive(Some(2_500), 1, 9_000, &c[0], 0)], &c);
    r.watch();
    assert_eq!(r.told(), (Some(0), None, Some((2_356, true))));
    // Above it: 300,000, which is the floor, so no line shows either.
    let mut r = Rig::new(300_500, vec![], &c);
    r.watch();
    assert_eq!(r.first_asked(), Some(300_000));
    assert_eq!(r.told(), (Some(300_000), None, Some((300_356, false))));
}

/// Code 1's birth, and a month.
#[test]
fn nt_run_starts_at_a_birth_or_month() {
    let c = chains(0..2);
    for (height, from) in [(2_000, 1_856), (2_900, 2_711), (100, 1)] {
        let mut r = Rig::new(3_000, vec![], &c);
        r.m.birth_line = Some(code_1(height));
        r.watch();
        assert_eq!(r.from(), from, "{height}");
        let start = if from == 1 { 0 } else { from };
        let missing = open().filter(|_| start > 0);
        // No payment: the birth rolls on to 144 blocks before the last one.
        let birth = height.max(2_856);
        assert_eq!(r.told(), (Some(start), missing, Some((birth, false))));
        assert_eq!(r.state().birth.unwrap().name, "Ann");
    }
    // October, so the first of September: 4,608.2 blocks before the last one.
    let mut r = Rig::new(6_000, vec![], &c);
    r.m.set_month(10, "2026");
    r.watch();
    assert_eq!((r.from(), r.first_asked()), (1_247, Some(1_247)));
    assert_eq!(r.told(), (Some(1_247), open(), None));
    assert!(r.m.missing_line(&r.node).is_some());
}

/// A card made in this sitting: 144 blocks before the approval, and no wallet state.
#[test]
fn nt_run_starts_for_a_born_card() {
    let mut r = Rig::new(3_000, vec![], &chains(0..2));
    let mut call = r.m.begin_watch(&mut r.node).unwrap();
    call.scan_from = Some(2_800);
    call.plan = StartPlan::Whole;
    r.run(call);
    assert_eq!((r.from(), r.first_asked()), (2_800, Some(2_800)));
    assert_eq!(r.m.wallet_state(), None);
    assert_eq!(r.step().state, Step6State::Watching);
}

/// A month before the chain began, stopped once: "Go on" asks for the next block.
#[test]
fn nt_run_starts_once() {
    let mut r = Rig::new(3_000, vec![], &chains(0..2));
    r.m.set_month(10, "2026");
    r.watch_stopped(3);
    assert_eq!(r.step().lines, [stopped_text(300)]);
    assert_eq!(labels(&r.step()), [GO_ON_LABEL]);
    let before = r.chain.asked().len();
    r.go_on();
    assert_eq!(r.chain.asked()[before].0, Some((301, 400)));
    assert_eq!(r.step().state, Step6State::Watching);
}

/// What the holder said and the birth that was seen stay.
#[test]
fn nt_run_starts_and_keeps_the_state() {
    let c = chains(0..2);
    let mut r = Rig::new(6_000, vec![receive(Some(5_000), 1, 9_000, &c[0], 0)], &c);
    let birth = StateBirth {
        chain: "signet".to_owned(),
        height: 1_300,
        date: "2026-09-02".to_owned(),
        name: "Ann".to_owned(),
        fixed: true,
    };
    let held = WalletState {
        birth: Some(birth.clone()),
        scan_from: Some(4_856),
        missing: Some("dismissed".to_owned()),
        seats: vec![json!({"letter": "A"})],
    };
    r.m.wallet_state = Some(held.clone());
    r.m.set_month(10, "2026");
    // No code 1, so the month counts: 1,247, before the recorded start.
    r.watch();
    let now = r.state();
    assert_eq!(now.scan_from, Some(1_247));
    assert_eq!((now.birth, now.missing), (Some(birth), held.missing));
    assert_eq!(now.seats, held.seats);
}

/// A month typed after a reading: an earlier one starts over, a later one does not.
#[test]
fn nt_run_starts_over_for_an_earlier_month() {
    let c = chains(0..2);
    let events = vec![receive(Some(4_000), 1, 9_000, &c[0], 0)];
    let mut r = Rig::new(17_000, events, &c);
    // The first of August, July and June: 9,072.2 blocks before the last one, and 4,464 more each.
    r.m.set_month(9, "2026");
    r.watch();
    assert_eq!((r.from(), coins(r.m.local_wallet()).len()), (7_783, 0));
    let asked = r.chain.asked().len();
    r.m.set_month(10, "2026");
    r.watch();
    assert_eq!(r.from(), 7_783);
    assert_eq!(r.chain.asked().len(), asked + 1, "the mempool alone");
    r.m.set_month(8, "2026");
    r.watch();
    assert_eq!((r.from(), coins(r.m.local_wallet()).len()), (3_319, 1));
    assert_eq!(r.told(), (Some(3_319), open(), None));
}

/// A record that starts after the wallet state's first block.
#[test]
fn nt_run_starts_at_the_earlier_record() {
    let c = chains(0..2);
    let events = vec![receive(Some(1_500), 1, 9_000, &c[0], 0)];
    let mut r = Rig::new(6_000, events, &c);
    r.m.birth_line = Some(code_1(5_144));
    r.watch();
    assert_eq!(r.from(), 5_000);
    let record = r.record();
    r.m.wallet_state.as_mut().unwrap().scan_from = Some(1_000);
    let mut r = r.reopened(record);
    r.watch();
    assert_eq!((r.from(), r.first_asked()), (1_000, Some(1_000)));
    assert_eq!(coins(r.m.local_wallet()).len(), 1);
    // The run after it goes on from the last block read.
    let asked = r.chain.asked().len();
    r.watch();
    assert_eq!(
        r.chain.asked()[asked..],
        [(None, r.chain.asked()[asked].1, true)]
    );
}

/// "Read the chain again" and "Scan again from block".
#[test]
fn nt_run_starts_again() {
    let c = chains(0..2);
    let mut r = Rig::new(3_000, vec![receive(Some(2_950), 1, 9_000, &c[0], 0)], &c);
    r.m.birth_line = Some(code_1(2_000));
    r.watch();
    assert_eq!(r.told(), (Some(1_856), open(), Some((2_806, true))));
    let asked = r.chain.asked().len();
    let call = r.m.begin_read_again(&mut r.node).unwrap();
    r.run(call);
    assert_eq!(r.chain.asked()[asked].0, Some((1_856, 1_955)));
    // The line stays: that reading did not start at the floor.
    assert_eq!(r.told(), (Some(1_856), open(), Some((2_806, true))));
    let asked = r.chain.asked().len();
    let call = r.m.begin_scan_again_from_floor(&mut r.node).unwrap();
    r.run(call);
    assert_eq!(r.chain.asked()[asked].0, Some((1, 100)));
    let rescanned = Some("rescanned".to_owned());
    assert_eq!(r.told(), (Some(1_856), rescanned, Some((2_806, true))));
    assert_eq!(r.m.missing_line(&r.node), None);
}

/// "Read the chain again" stopped before its first batch, and an earlier month typed: it counts.
#[test]
fn nt_run_starts_at_a_month_typed_after_a_stop() {
    let mut r = Rig::new(12_000, vec![], &chains(0..2));
    r.m.set_month(10, "2026");
    r.watch();
    let call = r.m.begin_read_again(&mut r.node).unwrap();
    r.run_stopped(call, 0);
    assert_eq!(r.step().lines, [STOPPED_BEFORE_THE_FIRST_BLOCK]);
    r.m.set_month(9, "2026");
    r.watch();
    assert_eq!(r.from(), 2_783);
}

/// The wallet state was saved while the first reading ran, its record was not.
#[test]
fn nt_run_starts_at_the_recorded_block() {
    let mut r = Rig::new(6_000, vec![], &chains(0..2));
    r.m.set_month(10, "2026");
    r.watch_stopped(2);
    let mut r = r.reopened(None);
    r.watch();
    assert_eq!((r.from(), r.first_asked()), (1_247, Some(1_247)));
    assert_eq!(r.told().0, Some(1_247));
}

/// Code 1 with an earlier birth starts over; the birth that the reading itself saw does not.
#[test]
fn nt_run_starts_over_for_an_earlier_birth() {
    let c = chains(0..2);
    for (earlier, kept) in [(500, true), (500, false), (1_756, true), (1_756, false)] {
        let mut r = Rig::new(3_000, vec![], &c);
        r.m.birth_line = Some(code_1(2_000));
        r.watch();
        assert_eq!(r.from(), 1_856);
        let record = r.record().filter(|_| kept);
        let mut r = r.reopened(record);
        r.m.birth_line = Some(code_1(earlier));
        r.watch();
        assert_eq!(r.from(), earlier - 144);
        assert_eq!(r.told().0, Some(earlier - 144));
        // Saved, and opened again without what was read.
        let mut r = r.reopened(None);
        r.watch();
        assert_eq!(r.from(), earlier - 144);
    }
    // The first payment is in the first 144 blocks read: its birth is before them.
    let events = vec![receive(Some(1_900), 1, 9_000, &c[0], 0)];
    let mut r = Rig::new(3_000, events, &c);
    r.m.birth_line = Some(code_1(2_000));
    r.watch();
    assert_eq!(r.told().2, Some((1_756, true)));
    let record = r.record();
    let mut r = r.reopened(record);
    r.watch();
    assert_eq!((r.from(), r.first_asked()), (1_856, None));
}

/// The wallet state of one card does not start another card's reading.
#[test]
fn nt_run_starts_of_two_cards() {
    let c = chains(0..2);
    let mut r = Rig::new(6_000, vec![receive(Some(5_500), 1, 9_000, &c[0], 0)], &c);
    r.m.birth_line = Some(code_1(2_000));
    r.watch();
    let first = r.state();
    assert_eq!(first.scan_from, Some(1_856));
    let mut r = r.reopened(None);
    assert!(!r.m.edit_card(OTHER_CARD));
    assert!(r.m.month_prompt().is_some());
    assert_eq!(r.m.wallet_state(), None);
    r.check();
    r.watch();
    assert_eq!(
        (r.from(), r.told()),
        (1, (Some(0), None, Some((5_356, true))))
    );
    assert_eq!(r.state().birth.unwrap().name, NAME);
    // The first card typed back, before any Check, and in upper case.
    let r2 = {
        let mut m = RestoreModel::new();
        assert!(m.from_draft(&{
            let mut k = Rig::new(6_000, vec![], &c);
            k.m.wallet_state = Some(first.clone());
            k.m.to_draft()
        }));
        assert!(!m.edit_card(OTHER_CARD));
        assert!(!m.edit_card(&CARD.to_uppercase()));
        m
    };
    assert_eq!(r2.wallet_state(), Some(&first));
}

/// A first reading stopped once: what "Go on" makes of it.
#[test]
fn nt_stopped_then_done() {
    let c = chains(0..2);
    let events = vec![receive(Some(2_400), 1, 9_000, &c[0], 0)];
    let done = (Some(1_856), open(), Some((2_256, true)));
    let mut r = Rig::new(3_000, events.clone(), &c);
    r.m.birth_line = Some(code_1(2_000));
    r.watch_stopped(2);
    assert_eq!(r.step().lines, [stopped_text(2_055)]);
    assert_eq!(r.told(), (Some(1_856), open(), Some((2_000, false))));
    assert_eq!(r.m.missing_line(&r.node), None);
    r.go_on();
    assert_eq!(r.told(), done);
    assert!(r.m.missing_line(&r.node).is_some());

    // The same with the file closed and opened in between.
    let mut r = Rig::new(3_000, events, &c);
    r.m.birth_line = Some(code_1(2_000));
    r.watch_stopped(2);
    let record = r.record();
    assert!(record.is_some());
    let mut r = r.reopened(record);
    r.watch();
    assert_eq!(r.first_asked(), Some(2_056));
    assert_eq!(r.told(), done);
    assert!(r.m.missing_line(&r.node).is_some());
}

/// A reading that a button started, stopped.
#[test]
fn nt_stopped_then_done_again() {
    let c = chains(0..2);
    let mut r = Rig::new(3_000, vec![], &c);
    r.watch();
    let call = r.m.begin_read_again(&mut r.node).unwrap();
    r.run_stopped(call, 0);
    let asked = r.chain.asked().len();
    r.go_on();
    assert_eq!(r.chain.asked()[asked].0, Some((1, 100)));
    assert_eq!(r.told(), (Some(0), None, Some((2_856, false))));

    // "Scan again from block": the line goes at the end, the fixed birth moves no later.
    let events = vec![receive(Some(2_950), 1, 9_000, &c[0], 0)];
    let mut r = Rig::new(3_000, events, &c);
    r.m.birth_line = Some(code_1(2_000));
    r.watch();
    r.m.wallet_state
        .as_mut()
        .unwrap()
        .birth
        .as_mut()
        .unwrap()
        .height = 1_900;
    let call = r.m.begin_scan_again_from_floor(&mut r.node).unwrap();
    r.run_stopped(call, 4);
    assert_eq!(r.step().lines, [stopped_text(400)]);
    assert_eq!(r.told().1, open());
    r.go_on();
    let rescanned = Some("rescanned".to_owned());
    assert_eq!(r.told(), (Some(1_856), rescanned, Some((1_900, true))));
}

/// Core restarted right after the last block: the next run makes the observation.
#[test]
fn nt_stopped_then_done_after_a_restart() {
    let mut r = Rig::new(3_000, vec![], &chains(0..2));
    r.chain.sc.cookie_check(Err(Failure::CookieChanged));
    r.watch();
    assert_eq!(r.told().2, None);
    assert_eq!(r.step().state, Step6State::Ready);
    r.connect(3_000);
    r.check();
    r.watch();
    assert_eq!(r.told().2, Some((2_856, false)));
}

/// "Nothing is missing".
#[test]
fn nt_nothing_is_missing() {
    let c = chains(0..2);
    let mut r = Rig::new(3_000, vec![], &c);
    r.m.birth_line = Some(code_1(2_000));
    r.watch();
    assert!(r.m.missing_line(&r.node).is_some());
    r.chain.change(|c| c.tip = 3_150);
    let event = receive(Some(3_100), 1, 9_000, &c[0], 0);
    r.chain.change(|c| c.events.push(event));
    let mut core = r.chain.clone();
    (r.m)
        .nothing_is_missing(&mut r.node, &mut core, &FixedClock, Duration::ZERO)
        .unwrap();
    let dismissed = Some("dismissed".to_owned());
    assert_eq!(
        r.told(),
        (Some(1_856), dismissed.clone(), Some((2_956, true)))
    );
    assert_eq!(top(r.m.local_wallet()), Some(3_150));
    let s = r.step();
    assert_eq!(
        (s.state, s.found),
        (Step6State::Watching, Some(holds_text(1)))
    );
    assert_eq!(r.m.missing_line(&r.node), None);

    // A first reading that has not ended: the line goes, no birth is set.
    let mut r = Rig::new(3_000, vec![], &c);
    r.m.set_month(10, "2026");
    r.watch_stopped(2);
    r.m.wallet_state.as_mut().unwrap().missing = open();
    let asked = r.chain.asked().len();
    let call = r.m.begin_nothing_is_missing(&mut r.node).unwrap();
    r.run(call);
    assert_eq!(r.told(), (Some(0), dismissed, None));
    assert_eq!(r.chain.asked().len(), asked);
    assert_eq!(r.step().state, Step6State::Stopped);

    // No kept results: no job.
    assert!(!r.m.edit_card(""));
    r.m.wallet_state = Some(WalletState::default());
    assert!(r.m.begin_nothing_is_missing(&mut r.node).is_err());
    assert_eq!(r.told().1, Some("dismissed".to_owned()));
}

/// Bitcoin Core works out another address.
#[test]
fn nt_derive_mismatch() {
    let c = chains(0..2);
    let mut good = Rig::new(3_000, vec![], &c);
    good.watch();
    let record = good.record();
    let mut r = good.reopened(record);
    r.chain
        .change(|c| c.derive = std::sync::Arc::new(|_, _| "tb1qother".to_owned()));
    for _ in 0..2 {
        r.watch();
        let s = r.step();
        assert_eq!(s.state, Step6State::AddressMismatch);
        assert_eq!(s.lines, [ADDRESS_MISMATCH_TEXT]);
        assert!(s.actions.is_empty() && !s.continue_enabled);
        assert_eq!(r.chain.asked(), []);
        assert!(r.m.watch_gate(&r.node).enabled);
        assert!(!r.m.again_gate(&r.node).enabled);
    }
}

/// The steps of a run, as step 6 shows them.
#[test]
fn nt_step6_states() {
    let c = chains(0..2);
    let mut r = Rig::new(3_000, vec![], &c);
    assert_eq!(labels(&r.step()), [WATCH_LABEL]);
    let call = r.m.begin_watch(&mut r.node).unwrap();
    let s = r.step();
    assert_eq!(s.state, Step6State::InProgress);
    assert_eq!(s.lines, [JobKind::Run.line()]);
    assert_eq!(labels(&s), [CANCEL_LABEL]);
    r.m.run_progress(Progress::Deriving, Duration::ZERO);
    assert_eq!(r.step().lines, [DERIVING_TEXT]);
    let at = |height| Progress::Block { height, tip: 3_000 };
    r.m.run_progress(at(1_234), Duration::from_secs(5));
    // The scripts worked out between two batches do not take the line away.
    r.m.run_progress(Progress::Deriving, Duration::from_secs(6));
    let s = r.m.step6(&r.node, Duration::from_secs(125));
    let line = "Block 1,234 of 3,000.";
    assert_eq!(s.lines, [READING_TEXT.to_owned(), line.to_owned()]);
    assert_eq!(s.elapsed, [ELAPSED_LEAD, "Elapsed: 0 h 02 min"]);
    // Cancel can be pressed once.
    assert!(s.actions[0].gate.enabled);
    assert!(r.m.cancel_run());
    assert!(!r.step().actions[0].gate.enabled);
    assert!(!r.m.cancel_run());
    r.run(call);
    let s = r.step();
    assert_eq!(s.state, Step6State::Stopped);
    assert_eq!(s.lines, [STOPPED_BEFORE_THE_FIRST_BLOCK]);
    assert_eq!(labels(&s), [GO_ON_LABEL]);
    r.go_on();
    let s = r.step();
    assert_eq!(s.state, Step6State::Watching);
    assert_eq!(s.lines, [READ_AGAIN_NOTE]);
    assert_eq!(s.found, Some(holds_text(0)));
    assert_eq!(labels(&s), [READ_AGAIN_LABEL]);
    assert!(s.actions[0].gate.enabled && s.continue_enabled);
    // More payments than the record holds.
    let state = r.m.local_wallet().state().unwrap();
    let coin = |n: usize| {
        let at = (rig::txid(n as u64), 0);
        let coin = crate::local::Coin {
            sats: 1,
            chain: 0,
            index: 0,
            height: 5,
            time: 5,
            coinbase: None,
            spent: None,
        };
        (at, coin)
    };
    for (count, lines) in [
        (MOST_COINS, vec![READ_AGAIN_NOTE]),
        (MOST_COINS + 1, vec![TOO_MANY_PAYMENTS, READ_AGAIN_NOTE]),
    ] {
        let mut full = state.clone();
        full.coins = (0..count).map(coin).collect();
        r.m.local_wallet().put(full);
        assert_eq!(r.step().lines, lines);
    }
}

/// The reading cannot go on, or Core refuses.
#[test]
fn nt_step6_states_refused() {
    let c = chains(0..2);
    // The chain changes at every batch.
    let mut r = Rig::new(3_000, vec![], &c);
    let mut mark = 0xa0;
    r.chain.before(move |_, method, node| {
        if method == Method::GetDescriptorActivity {
            mark += 1;
            node.change(|c| c.fork = Some((1, mark)));
        }
    });
    r.watch();
    let s = r.step();
    assert_eq!(s.state, Step6State::CoreRefused);
    assert_eq!(labels(&s), [RETRY_LABEL]);
    let why = crate::local::core::stop_text(&crate::local::read::ReadStop::Moving);
    let line = format!("Refugium Wallet stopped reading: {why}.");
    assert_eq!(s.lines[0], line);
    r.chain.before(|_, _, _| {});
    r.chain.change(|c| c.fork = None);
    r.go_on();
    assert_eq!(r.step().state, Step6State::Watching);
}

/// The file in the panel is opened over a reading that is in memory.
#[test]
fn nt_opened_file_wins_in_a_run() {
    let c = chains(0..2);
    let events = vec![
        receive(Some(1_000), 1, 9_000, &c[0], 0),
        receive(Some(2_900), 2, 9_000, &c[0], 1),
    ];
    let mut a = Rig::new(3_000, events.clone(), &c);
    a.watch();
    let record = a.record();
    for held in [record.clone(), None] {
        let mut r = Rig::new(3_000, events.clone(), &c);
        r.m.set_held(None, Some(item(2)));
        r.m.birth_line = Some(code_1(2_900));
        r.watch();
        assert_eq!((r.from(), coins(r.m.local_wallet()).len()), (2_711, 1));
        let asked = r.chain.asked().len();
        r.m.wallet_state = None;
        r.m.birth_line = None;
        r.m.set_held(held.clone(), Some(item(1)));
        r.watch();
        assert_eq!((r.from(), coins(r.m.local_wallet()).len()), (1, 2));
        let first = r.chain.asked()[asked].0;
        assert_eq!(first, held.is_none().then_some((1, 100)));
        let w = r.m.local_wallet();
        assert_eq!(
            w.due_for(&item(1), held.as_deref(), false).is_some(),
            held.is_none()
        );
        assert_eq!(w.due_for(&item(2), None, false), None);
    }
    // New work is saved as a new file while another file's reading is in memory; and "Save as…".
    for (before, want) in [(None, (1, 2)), (Some(item(2)), (2_711, 1))] {
        let mut r = Rig::new(3_000, events.clone(), &c);
        r.m.set_held(None, Some(item(2)));
        r.m.birth_line = Some(code_1(2_900));
        r.watch();
        r.m.wallet_state = None;
        r.m.birth_line = None;
        r.m.set_item(&r.node, before.as_ref(), Some(item(1)));
        r.m.set_held(None, Some(item(1)));
        r.watch();
        assert_eq!((r.from(), coins(r.m.local_wallet()).len()), want);
    }
}

/// The open item changes while its blocks are read.
#[test]
fn nt_item_changes_while_a_run_reads() {
    // "Save as…" between two batches, and before the run started.
    let mut r = Rig::new(3_000, vec![], &chains(0..2));
    r.m.set_held(None, Some(item(1)));
    let call = r.m.begin_watch(&mut r.node).unwrap();
    r.m.set_item(&r.node, Some(&item(1)), Some(item(2)));
    r.run(call);
    let w = r.m.local_wallet().clone();
    assert_eq!(w.state().unwrap().item, Some(item(2)));
    assert!(w.due_for(&item(2), None, false).is_some());
    // The file is gone after a stop: "Go on" asks for the next block first.
    let mut r = Rig::new(3_000, vec![], &chains(0..2));
    r.m.set_held(None, Some(item(1)));
    r.watch_stopped(3);
    r.m.set_item(&r.node, Some(&item(1)), None);
    let asked = r.chain.asked().len();
    r.go_on();
    assert_eq!(r.chain.asked()[asked].0, Some((301, 400)));
    // A key plate is changed between two batches: the run stops there.
    let mut r = Rig::new(3_000, vec![], &chains(0..2));
    let call = r.m.begin_watch(&mut r.node).unwrap();
    let mut core = r.chain.clone();
    let (mut reports, m) = (0, &mut r.m);
    run_watch(call, &mut core, &FixedClock, &mut |p| {
        if matches!(p, Progress::Block { .. }) {
            reports += 1;
            if reports == 2 {
                m.edit_plate(0, "@0=mk1changed");
            }
        }
    });
    assert_eq!(reports, 2, "the run reads on for other keys");
    // The work is closed between two batches: nothing comes back. The same when the blocks are read
    // again, and after "Nothing is missing".
    type Begin = fn(&mut RestoreModel, &mut Node) -> Result<RunCall, Gate>;
    let begins: [(bool, Begin); 3] = [
        (false, RestoreModel::begin_watch),
        (true, RestoreModel::begin_read_again),
        (true, RestoreModel::begin_nothing_is_missing),
    ];
    for (read_before, begin) in begins {
        let mut r = Rig::new(3_000, vec![], &chains(0..2));
        if read_before {
            r.m.birth_line = Some(code_1(2_000));
            r.watch();
            r.chain.change(|c| c.tip = 3_500);
        }
        let call = begin(&mut r.m, &mut r.node).unwrap();
        let mut core = r.chain.clone();
        let mut reports = 0;
        let m = &mut r.m;
        let done: RunDone = run_watch(call, &mut core, &FixedClock, &mut |p| {
            if matches!(p, Progress::Block { .. }) {
                reports += 1;
                if reports == 2 {
                    m.clear();
                }
            }
        });
        assert_eq!(reports, 2);
        r.m.finish_run(&mut r.node, done);
        assert!(r.m.local_wallet().state().is_none());
        assert_eq!(r.m.wallet_state(), None);
        assert_eq!(r.node.job_line(), None);
        assert_eq!(r.step().state, Step6State::Ready);
    }
}

/// A key plate that was wrong, corrected: the birth follows.
#[test]
fn nt_corrected_key_in_a_run() {
    let right = chains(0..2);
    let events = vec![receive(Some(1_000), 1, 9_000, &right[1], 0)];
    // One refuge's key wrong; then every one.
    for wrong in [
        vec![right[0].clone(), chain_text(8)],
        vec![chain_text(7), chain_text(8)],
    ] {
        // Closed in between: with the record of what was read, or without one.
        for closed in [None, Some(true), Some(false)] {
            let mut r = Rig::new(3_000, events.clone(), &wrong);
            r.m.set_held(None, Some(item(1)));
            r.watch();
            assert_eq!(r.told().2, Some((2_856, false)));
            if let Some(kept) = closed {
                let record = r.record().filter(|_| kept);
                r = r.reopened(record);
            }
            r.texts.clone_from(&right);
            // The corrected plate is another text.
            assert!(!r.m.edit_plate(0, &format!("@0={}", PLATE.to_uppercase())));
            r.check();
            let asked = r.chain.asked().len();
            r.watch();
            let first = r.chain.asked()[asked].0.unwrap().0;
            assert_eq!(first, 1, "{closed:?}");
            assert_eq!(coins(r.m.local_wallet()).len(), 1);
            assert_eq!(r.told(), (Some(0), None, Some((856, true))));
        }
    }
    // A payment to the other refuge fixed the birth, and the file has no record.
    let mut both = events.clone();
    both.push(receive(Some(2_000), 2, 9_000, &right[0], 0));
    let mut r = Rig::new(3_000, both, &[right[0].clone(), chain_text(8)]);
    r.m.set_held(None, Some(item(1)));
    r.watch();
    assert_eq!(r.told().2, Some((1_856, true)));
    r = r.reopened(None);
    r.texts.clone_from(&right);
    assert!(!r.m.edit_plate(0, &format!("@0={}", PLATE.to_uppercase())));
    r.check();
    let asked = r.chain.asked().len();
    r.watch();
    assert_eq!(r.chain.asked()[asked].0.unwrap().0, 1);
    assert_eq!(coins(r.m.local_wallet()).len(), 2);
}

/// A long reading over a record that is whole.
#[test]
fn nt_due_after_reset() {
    let c = chains(0..1);
    let mut r = Rig::new(21_000, vec![], &c);
    r.m.set_held(None, Some(item(1)));
    r.watch();
    let held = r.record();
    r.m.set_held(held.clone(), Some(item(1)));
    let call = r.m.begin_read_again(&mut r.node).unwrap();
    let mut core = r.chain.clone();
    let w = r.m.local_wallet().clone();
    let mut seen = Vec::new();
    let done = run_watch(call, &mut core, &FixedClock, &mut |p| {
        if let Progress::Block { height, .. } = p {
            seen.push((height, w.due_for(&item(1), held.as_deref(), true).is_some()));
        }
    });
    r.m.finish_run(&mut r.node, done);
    let first = seen.iter().find(|(_, due)| *due).map(|(h, _)| *h);
    assert_eq!(first, Some(20_100));
    assert!(seen.contains(&(20_000, false)));
}

/// A birth learned by reading can be one margin below the first block. Anything
/// older comes from a different reading and must be followed back.
#[test]
fn nt_fixed_birth_at_the_margin() {
    let c = chains(0..2);
    for (birth, start) in [(1_711, 1_567), (1_712, 1_856), (1_713, 1_856)] {
        let mut r = Rig::new(3_000, vec![], &c);
        r.m.birth_line = Some(code_1(2_000));
        r.watch();
        assert_eq!(r.from(), 1_856);
        let record = r.record();
        let b = r.m.wallet_state.as_mut().unwrap().birth.as_mut().unwrap();
        b.height = birth;
        b.fixed = true;
        let mut r = r.reopened(record);
        r.m.birth_line = Some(code_1(birth));
        r.watch();
        assert_eq!(
            (r.from(), r.first_asked()),
            (start, (start < 1_856).then_some(start))
        );
    }
}

#[test]
fn nt_stopped_payment_is_observed_only_after_completion() {
    let c = chains(0..2);
    for spent in [false, true] {
        let mut events = vec![receive(Some(1_900), 1, 9_000, &c[0], 0)];
        if spent {
            events.push(rig::spend(Some(1_950), 2, 1, &c[0], 0));
        }
        let mut r = Rig::new(3_000, events, &c);
        r.m.birth_line = Some(code_1(2_000));
        r.watch_stopped(2);
        assert_eq!(r.step().lines, [stopped_text(2_055)]);
        assert_eq!(r.m.local_wallet().first_height(), Some(1_900));
        assert_eq!(r.told().2, Some((2_000, false)));
        r.go_on();
        assert_eq!(r.told().2, Some((1_756, true)));
    }
}

/// The saved start is all that survives a lost reading followed by a stop
/// before Core answered the first batch. A later hint must not hide a coin.
fn lost_reading_then_stop() -> Rig {
    let c = chains(0..2);
    let mut r = Rig::new(8_000, vec![receive(Some(2_177), 1, 9_000, &c[0], 0)], &c);
    r.m.birth_line = Some(code_1(1_330));
    r.watch();
    assert_eq!(r.told(), (Some(1_186), open(), Some((2_033, true))));
    let mut r = r.reopened(None);
    r.watch_stopped(0);
    assert_eq!(r.step().state, Step6State::Stopped);
    assert!(r.m.local_wallet().state().unwrap().top.is_none());
    assert_eq!(r.state().scan_from, Some(1_186));
    assert_eq!(r.first_asked(), None);
    r
}

fn keeps_early_payment(mut r: Rig) {
    r.watch();
    assert_eq!(r.step().state, Step6State::Watching);
    assert_eq!(
        (r.first_asked(), r.from(), r.state().scan_from),
        (Some(1_186), 1_186, Some(1_186))
    );
    assert_eq!(coins(r.m.local_wallet()), [(1, 2_177, false)].into());
}

#[test]
fn nt_recorded_start_before_later_code_one() {
    let mut r = lost_reading_then_stop();
    r.m.birth_line = Some(code_1(2_696));
    assert!(matches!(
        r.m.start_plan(&r.node).0,
        StartPlan::Birth { height: 2_696, .. }
    ));
    keeps_early_payment(r);
}

#[test]
fn nt_recorded_start_before_later_typed_month() {
    let mut r = lost_reading_then_stop();
    r.m.birth_line = None;
    r.m.set_month(10, "2026");
    assert!(matches!(r.m.start_plan(&r.node).0, StartPlan::Month { .. }));
    keeps_early_payment(r);
}

// Compare the observed coins with the simulated chain through lost readings,
// restarts, moving tips and changes in the supplied birth. Seed 7 includes M1.
#[test]
fn nt_restore_random() {
    let c = chains(0..2);
    let seed: u64 = std::env::var("C22_SEED").map_or(7, |s| s.parse().unwrap());
    let (mut watched, mut held) = (0, 0);
    let cases = if std::env::var_os("C22_LONG").is_some() {
        120
    } else {
        24
    };
    for case in 0..cases as u64 {
        eprintln!("C22_SEED={seed} case {case}");
        let mut x = (seed << 32) ^ (case + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut n = move |max: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % max
        };
        let truth = 200 + n(2_000);
        let mut tip = 2_600 + n(600);
        let mut events = Vec::new();
        let mut id = 0;
        for _ in 0..n(3) {
            id += 1;
            events.push(receive(
                Some(truth + n(tip - truth)),
                id,
                9_000,
                &c[n(2) as usize],
                n(3) as u32,
            ));
        }
        let mut r = Rig::new(tip, events, &c);
        let mut given = false;
        let mut story = vec![format!("truth {truth} tip {tip}")];
        if case % 4 > 0 {
            let h = if case % 4 == 1 {
                truth
            } else {
                truth + n(tip - truth)
            };
            r.m.birth_line = Some(code_1(h));
            story.push(format!("code 1 {h} at first"));
        }
        for _ in 0..7 {
            match n(8) {
                0 => {
                    let h = truth + n(tip - truth);
                    r.m.birth_line = Some(code_1(h));
                    story.push(format!("code 1 {h}"));
                }
                1 | 2 => {
                    r.m.birth_line = Some(code_1(truth));
                    story.push("code 1 truth".into());
                }
                3 => {
                    r.m.set_month(10, "2026");
                    story.push("month".into());
                }
                4 | 5 => {
                    let record = (n(2) == 0).then(|| r.record()).flatten();
                    story.push(format!("reopened, record {}", record.is_some()));
                    tip += n(400);
                    let paid = n(2) == 0;
                    let (to, at, i) = (c[n(2) as usize].clone(), tip - n(20), n(3) as u32);
                    id += 1;
                    let old = r.chain.chain().tip;
                    r.chain.change(|ch| {
                        ch.tip = tip;
                        if paid && at > old {
                            ch.events.push(receive(Some(at), id, 9_000, &to, i));
                        }
                    });
                    r = r.reopened(record);
                }
                _ => {}
            }
            let stop = (n(3) == 0).then(|| n(8) as usize);
            let call = match n(5) {
                0 => r.m.begin_read_again(&mut r.node).ok(),
                1 => r.m.begin_scan_again_from_floor(&mut r.node).ok(),
                2 => r.m.begin_again(&mut r.node).ok(),
                3 => r.m.begin_nothing_is_missing(&mut r.node).ok(),
                _ => None,
            };
            let Some(call) = call.or_else(|| r.m.begin_watch(&mut r.node).ok()) else {
                story.push("no run".into());
                continue;
            };
            story.push(format!(
                "run again {} only {} stop {stop:?} plan {:?}",
                call.again, call.observe.only, call.plan
            ));
            let asked = !call.again
                && !call.observe.only
                && matches!(call.plan, StartPlan::Birth { height, .. } if height == truth);
            match stop {
                Some(b) => r.run_stopped(call, b),
                None => r.run(call),
            }
            let w = r.m.wallet_state().cloned().unwrap_or_default();
            let state = r.m.local_wallet().state();
            given |= asked && r.step().state == Step6State::Watching;
            given |= w.scan_from.is_some_and(|s| s <= truth)
                || r.step().state == Step6State::Watching
                    && state.as_ref().is_some_and(|s| s.from <= truth);
            story.push(format!("missing {:?} text {:?}", w.missing, r.step().lines));
            story.push(format!(
                "{:?} from {:?} {:?}",
                r.step().state,
                state.as_ref().map(|s| s.from),
                r.m.wallet_state()
                    .map(|w| (w.scan_from, w.birth.as_ref().map(|b| (b.height, b.fixed))))
            ));
            if !given {
                continue;
            }
            held += 1;
            let all: std::collections::BTreeSet<u64> = r
                .chain
                .chain()
                .events
                .iter()
                .filter_map(|e| match e {
                    FakeEvent::Receive { height, .. } => *height,
                    _ => None,
                })
                .collect();
            let first = all.first().copied().unwrap_or(u64::MAX);
            if let Some(b) = w
                .birth
                .as_ref()
                .filter(|b| b.fixed || r.step().state == Step6State::Watching)
            {
                assert!(
                    b.height <= first,
                    "case {case}: birth {} after {first}: {story:#?}",
                    b.height
                );
            }
            if r.step().state == Step6State::Watching {
                watched += 1;
                let seen: std::collections::BTreeSet<u64> =
                    coins(r.m.local_wallet()).iter().map(|c| c.1).collect();
                assert_eq!(seen, all, "case {case}: {story:#?}");
            }
        }
    }
    println!("TALLY {held} runs after the start was given, {watched} at Watching");
    assert!(
        watched > 0 && held >= watched,
        "no completed comparison for seed {seed}"
    );
}
