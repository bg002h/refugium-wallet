//! Plan lane D23, D23-3, `create_round.rs`: Create steps 1 to 5 on the real
//! `api::create` (UI spec §8.3, §8.4; §4.1.1; §4.2.1's Mint job), on the
//! signet test wallets only, over a scripted Core (plan "Test seams").
//!
//! The model is `refugium_view::create`; each test drives it as the screens
//! do and reads back what the screens show. Every mr call runs on a thread
//! with `STACK_BYTES` of stack (UI §4.1.1), as the GUI's worker does.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
#[allow(dead_code)]
mod support;

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use mr_codec::api::{
    self, CreateRequest, Failure as MrFailure, Io, MintedCard, Network as MrNetwork, Outcome,
    Report,
};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::ScriptedCore;
use refugium_node::job::{JobKind, JobRun};
use refugium_node::node::{Clock, Network, Node, NodeState, Tip};
use refugium_view::create::warnings::{self, WarningLine};
use refugium_view::create::{
    self, CreateApi, CreateModel, HeirCard, Level, PathLine, Role, RowId, SaveResult,
};
use refugium_view::dashboard::format::{Dating, Tip as DTip};
use refugium_view::mr_panel::{CallState, LegendContext, Panel};
use serde_json::{Value, json};
use support::BarePreset;
use support::{PLATE0, REC0, REC1, TIP_HEIGHT, TIP_TIME};

// ---- fixtures ---------------------------------------------------------------

/// This computer's clock in these tests: 296 seconds after the API spec's tip
/// time, so check 7 passes on a reply whose `time` is `NOW`.
const NOW: u64 = 1_790_986_000;

/// The API spec's tip (§8.2): 324,700 / 1,790,985,704.
const TIP: Tip = Tip {
    blocks: TIP_HEIGHT as u64,
    mediantime: TIP_TIME as u64,
};

/// mr's first tip warning at a tip of height 100 and time 1,790,985,704,
/// after its `warning: ` (mr-codec eddde265, PR 108's unit).
const TIP_W1: &str = "tip height 100 and time 1,790,985,704 disagree by 2,222 days with this \
release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days";
/// mr's second tip warning at that tip, after its `warning: `.
const TIP_W2: &str = "this release's anchor is 2,223 days old at this tip, which does not explain \
a gap of 2,222 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's \
`bitcoin-cli getblockchaininfo`) or `--accept-tip`";

const MINT_LINE: &str = "Refugium Wallet is minting the Refugium.";
const RUN_LINE: &str = "Bitcoin Core is setting up this Refugium's wallet. Restore's Refugium plate, key plates and seat checks can change when it ends.";
const SYNCING_10_OF_20: &str =
    "Your node is still syncing (block 10 of 20). Press Mint when it has caught up.";
const CLEARED: &str = "Cleared: the Refugium changed. Paste this seat's key record again, exported at the path shown.";

fn waits(state: &str) -> String {
    format!("Mint waits for a key record for every seat and a synced node (Node: {state}).")
}

fn path_waits(state: &str) -> String {
    format!("The path for each seat's key shows once your node is synced (Node: {state}).")
}

struct FixedClock(u64);

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

const CLOCK: FixedClock = FixedClock(NOW);

/// A `getblockchaininfo` result.
fn chain_info(chain: &str, blocks: u64, headers: u64, time: u64, mediantime: u64) -> Value {
    json!({
        "chain": chain,
        "blocks": blocks,
        "headers": headers,
        "time": time,
        "mediantime": mediantime,
        "initialblockdownload": false,
        "pruned": false,
        "signet_challenge": "512103ad",
    })
}

/// A tip read that passes checks 5 to 7.
fn tip_reply(blocks: u64, mediantime: u64) -> Value {
    chain_info("signet", blocks, blocks, NOW, mediantime)
}

fn resolve() -> PathBuf {
    PathBuf::from("/nonexistent/signet/.cookie")
}

/// Run one Connect on `node` with what `sc`'s script holds.
fn connect(node: &mut Node, sc: &ScriptedCore) {
    let f = sc.factory();
    node.connect_with(&f, &CLOCK, &resolve).unwrap();
}

/// A node a Connect gave Synced, its tip at `blocks` (the session tip:
/// `blocks`, the API spec's time).
fn connected(blocks: u64) -> (Node, ScriptedCore) {
    let sc = ScriptedCore::new().synced_but(
        NOW,
        Method::GetBlockchainInfo,
        tip_reply(blocks, TIP_TIME as u64),
    );
    let mut node = Node::new(Network::signet(), resolve());
    connect(&mut node, &sc);
    assert_eq!(node.state(), &NodeState::Synced);
    (node, sc)
}

/// Runs `f` on a thread with `STACK_BYTES` of stack (UI §4.1.1).
fn big<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, f)
            .unwrap()
            .join()
            .unwrap()
    })
}

/// What one `api::create` call was given.
#[derive(Clone, Debug)]
#[allow(dead_code)]
struct Call {
    network: MrNetwork,
    template_preset: Option<String>,
    height: Option<u32>,
    time: Option<u32>,
    keys: Vec<String>,
    same_seed: bool,
}

/// A constructed `Outcome` the recorder returns instead of calling mr.
enum Fake {
    /// Code 0 with no card.
    Code0None,
    /// Code 1, the failure line `mr: <message>`.
    Refused(&'static str),
    /// Code 2: the warning line `warning: a constructed usage warning`, then the failure line `mr: <message>`.
    Usage(&'static str),
    #[allow(dead_code)]
    /// Code 0 with a card that is not the example's (another set id and digest).
    OtherCard,
    /// Code 0 with a card that has the example's set id but another digest and
    /// other strings (mr1: the own-wallet field and the horizon leave the set id).
    #[allow(dead_code)]
    SameSetId,
    /// Each of `warnings` as `warning: <entry>` (through `Report::warn`),
    /// then the failure line `mr: <failure>`, with a code from 1 to 64 (R-7).
    Warned {
        code: u8,
        failure: &'static str,
        warnings: &'static [&'static str],
    },
}

/// `api::create`, recorded; a queued `Fake` answers instead of mr.
#[derive(Default)]
struct Recorder {
    calls: Mutex<Vec<Call>>,
    fakes: Mutex<VecDeque<Fake>>,
    /// Ask mr for a card made with `--no-fingerprints` (its seat-key lines print without one).
    no_fingerprints: bool,
    /// The Shape cannot hold two seats of one seed inside one thresh (SH-1a, RW-1 port), so the
    /// refusal that offers `--same-seed` is raised here while the request lacks it; a call with
    /// it goes on to the real mr.
    same_seed_gate: std::sync::atomic::AtomicBool,
}

impl Recorder {
    fn gate_same_seed(&self) {
        self.same_seed_gate
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }
    fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }
    fn fake(&self, f: Fake) {
        self.fakes.lock().unwrap().push_back(f);
    }
}

impl CreateApi for Recorder {
    fn create(
        &self,
        req: CreateRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let mut req = req;
        if self.no_fingerprints {
            // A card made with `--no-fingerprints` takes the fingerprint 00000000 for a key.
            req.no_fingerprints = true;
            req.accept_typed_letter = vec!["@0".to_owned(), "@1".to_owned()];
            for key in &mut req.keys.keys {
                if let Some((at, rest)) = key.split_once('[').and_then(|(h, r)| {
                    r.split_once('/')
                        .map(|(_, tail)| (h.to_owned(), tail.to_owned()))
                }) {
                    *key = format!("{at}[00000000/{rest}");
                }
            }
        }
        self.calls.lock().unwrap().push(Call {
            network,
            template_preset: req.template_preset.clone(),
            height: req.height,
            time: req.time,
            keys: req.keys.keys.clone(),
            same_seed: req.same_seed,
        });
        let fake = self.fakes.lock().unwrap().pop_front();
        match fake {
            None if !req.same_seed
                && self
                    .same_seed_gate
                    .load(std::sync::atomic::Ordering::SeqCst) =>
            {
                Outcome {
                    report: Report::default(),
                    result: Err(MrFailure::invalid(
                        SAME_SEED_LINE.strip_prefix("mr: ").unwrap(),
                    )),
                }
            }
            None => api::create(req, network, io),
            Some(Fake::Code0None) => Outcome {
                report: Report::default(),
                result: Ok((0, None)),
            },
            // mr's refusals of a create request are mostly invalid input (exit 2),
            // the path call's among them (exit-code spec §7g).
            Some(Fake::Refused(m)) => Outcome {
                report: Report::default(),
                result: Err(MrFailure::invalid(m)),
            },
            Some(Fake::Usage(m)) => {
                let mut report = Report::default();
                report.warn("a constructed usage warning");
                Outcome {
                    report,
                    result: Err(MrFailure::usage(m)),
                }
            }
            Some(Fake::Warned {
                code,
                failure,
                warnings,
            }) => {
                let mut report = Report::default();
                for w in warnings {
                    report.warn(*w);
                }
                let failure = match code {
                    1..=63 => MrFailure::with_code(code, failure),
                    64 => MrFailure::usage(failure),
                    other => panic!("Fake::Warned takes a code from 1 to 64, not {other}"),
                };
                Outcome {
                    report,
                    result: Err(failure),
                }
            }
            Some(Fake::OtherCard) => Outcome {
                report: Report::default(),
                result: Ok((
                    0,
                    Some(MintedCard {
                        strings: vec!["mr1other".to_owned()],
                        set_id: "0000000000000001".into(),
                        digest: "0000000000000002".into(),
                    }),
                )),
            },
            Some(Fake::SameSetId) => Outcome {
                report: Report::default(),
                result: Ok((
                    0,
                    Some(MintedCard {
                        strings: vec!["mr1sameset".to_owned()],
                        set_id: "881b843e8775d317".into(),
                        digest: "0000000000000003".into(),
                    }),
                )),
            },
        }
    }
}

/// The one-role view of a Preset row that these tests were written against
/// (G3 CHANGE+ lines): a row holds exactly the role set last, and its one
/// set is that role's.
trait OneRole {
    /// Make `role` the row's only role.
    fn one_set_role(&mut self, id: RowId, role: Role);
    /// The row's first ticked role.
    fn one_role(&self, id: RowId) -> Option<Role>;
    /// The letters of the row's first seat-holding set.
    fn one_kit(&self, id: RowId) -> Vec<char>;
    /// Toggle a letter in the row's first seat-holding set.
    #[allow(dead_code)]
    fn one_toggle(&mut self, id: RowId, letter: char);
}

impl OneRole for CreateModel {
    fn one_set_role(&mut self, id: RowId, role: Role) {
        if self.roles(id) == [role] {
            return;
        }
        if self.tick_row_role(id, role, true) || self.roles(id).contains(&role) {
            for other in Role::ALL {
                if other != role {
                    self.tick_row_role(id, other, false);
                }
            }
        }
    }

    fn one_role(&self, id: RowId) -> Option<Role> {
        self.roles(id).first().copied()
    }

    fn one_kit(&self, id: RowId) -> Vec<char> {
        self.roles(id)
            .into_iter()
            .find(|r| *r != Role::Helper)
            .map(|r| self.kit_letters(id, r))
            .unwrap_or_default()
    }

    fn one_toggle(&mut self, id: RowId, letter: char) {
        if let Some(r) = self.roles(id).into_iter().find(|r| *r != Role::Helper) {
            self.toggle_kit_letter(id, r, letter);
        }
    }
}

/// UI §8.3's example, steps 1 and 2: `owner-heir`, Guided (`preset` none),
/// a creator (B) and an heir (P), seat map `B,P`, the sibling tick.
fn owner_heir() -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    support::records_everywhere(&mut m);
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    let p = m.people();
    m.set_person_name(p[0], "Ann");
    m.set_person_name(p[1], "Ben");
    m.set_sibling_tick(true);
    m
}

/// The example with its two key records.
fn example() -> CreateModel {
    let mut m = owner_heir();
    support::records_everywhere(&mut m);
    for s in 0..m.seat_count() {
        m.edit_key(s, menu_records::record(["bacon", "zebra"][s % 2], s as u32));
    }
    m
}

/// Press Mint with a tip read that passes, at `blocks` / `mediantime`.
fn mint_at(m: &mut CreateModel, node: &mut Node, sc: &ScriptedCore, api: &Recorder, tip: Tip) {
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(tip.blocks, tip.mediantime),
    );
    let mut core = sc.clone();
    big(|| m.mint(node, &mut core, &CLOCK, api)).unwrap();
}

/// Press Mint with a tip read that passes, at the API spec's tip.
fn mint(m: &mut CreateModel, node: &mut Node, sc: &ScriptedCore, api: &Recorder) {
    mint_at(m, node, sc, api, TIP);
}

/// Press Mint; its tip read fails so.
fn mint_failing(
    m: &mut CreateModel,
    node: &mut Node,
    sc: &ScriptedCore,
    api: &Recorder,
    reply: Result<Value, Failure>,
) {
    match reply {
        Ok(v) => sc.reply(Method::GetBlockchainInfo, v),
        Err(f) => sc.fail(Method::GetBlockchainInfo, f),
    };
    let mut core = sc.clone();
    big(|| m.mint(node, &mut core, &CLOCK, api)).unwrap();
}

/// Open step 3 (its path line call, when the node is Synced).
fn open_step3(m: &mut CreateModel, node: &Node, api: &Recorder) {
    big(|| m.open_step3(node, api));
}

/// A node `Node not reachable` after a row R1 (or R13) reply to a fake
/// Balance read.
fn balance_read_fails(node: &mut Node, sc: &ScriptedCore, failure: Failure) {
    let ticket = node.begin_job(JobKind::BalanceRead).unwrap();
    let mut core = sc.clone();
    sc.fail(Method::GetBlockchainInfo, failure);
    let mut run = JobRun::new(&ticket, &mut core, &CLOCK);
    assert!(run.call(None, Method::GetBlockchainInfo, vec![]).is_err());
    let end = run.end();
    node.finish_job(ticket, end);
    assert_eq!(node.state().name(), "Node not reachable");
}

/// A scratch directory for one test's files.
fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("create_round")
        .join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap()
}

// ---- step 1 -----------------------------------------------------------------

#[test]
fn create_step1_manual_disabled() {
    let m = CreateModel::new();
    assert!(!m.manual_enabled());
    assert_eq!(
        m.manual_reason(),
        "Manual (your own template) is not part of this version."
    );
    // Neither level offers a template of the holder's own.
    let mut m = CreateModel::new();
    m.set_level(Level::Advanced);
    assert!(m.offered_presets().iter().all(|p| !p.is_empty()));
    assert!(m.mint_request(TIP).template.is_none());
}

// ---- step 2 -----------------------------------------------------------------

#[test]
fn create_step2_sibling_tick() {
    let mut m = example();
    assert!(m.sibling_tick());
    assert!(m.mint_request(TIP).no_other_cards_on_these_paths);
    m.set_sibling_tick(false);
    assert!(m.mint_request(TIP).no_other_cards_on_these_paths);
    assert_eq!(
        create::SIBLING_TICK,
        "No other mr1 or md1 card of mine is on these paths"
    );
}

#[test]
fn create_step2_sibling_list() {
    // No sibling list is offered: the request leaves `sibling`,
    // `sibling_keys`, `card_order` and `key_owner` empty, whatever the tick.
    for tick in [true, false] {
        let mut m = example();
        m.set_sibling_tick(tick);
        let r = m.mint_request(TIP);
        assert!(r.sibling.is_empty());
        assert!(r.sibling_keys.is_empty());
        assert!(r.card_order.is_empty());
        assert!(r.key_owner.is_empty());
    }
}

#[test]
fn create_step2_letter_table() {
    let t = create::letter_table();
    assert_eq!(t.len(), 17);
    assert_eq!(
        t[0],
        "seed letters (a seed's letter is its word 1's block of 128 in the English list):"
    );
    assert_eq!(t[1], "  A: abandon … avocado");
    assert_eq!(t[16], "  P: useless … zoo");
    let from_mr: Vec<String> = mr_codec::seeds::block_table()
        .iter()
        .map(|l| format!("  {l}"))
        .collect();
    assert_eq!(&t[1..], &from_mr[..]);
    assert_eq!(
        create::LETTER_HELP,
        "Tick the letter of each seed phrase this person keeps in their kit. A seed's letter is the block of the word list its first word falls in: B for a seed whose first word is between avoid and cable. Refugium Wallet cannot see your seed, so it cannot check the letter. Not made the seed yet? Make it on the hardware wallet first, then come back: what you entered here is kept. A wrong letter mints a Refugium that names the wrong seed: the check each holder runs with their own seed before the first deposit refuses it, and the Refugium must be minted again."
    );
}

// ---- walk-2 PR 2, S1: step 2's model (D24-E23) ------------------------------

/// The tip of UI §8.3 "Step 1's cards"' example dates: 327,424 / 1,792,634,352.
const CARD_TIP: DTip = DTip {
    height: 327_424,
    time: 1_792_634_352,
};

#[test]
fn step2_starts_with_one_creator() {
    let mut m = CreateModel::new();
    let rows = m.participants();
    assert_eq!(rows.len(), 1, "one start row");
    let r = rows[0];
    assert_eq!(m.one_role(r), Some(Role::Creator));
    assert_eq!(m.token(r).as_deref(), Some("creator"));
    assert!(m.one_kit(r).is_empty());
    assert_eq!(m.name(r), "");
    assert_eq!(m.row_title(r), "Creator");
    assert!(m.choose_preset_bare("owner-heir"));
    for s in 0..m.seat_count() {
        assert_eq!(m.key_field(s).cleared_text(), None, "seat {s}");
    }
    assert_eq!(m.cleared_notice(), None);
    assert_eq!(
        m.step2_gate().reason.as_deref(),
        Some("Tick the seeds Creator keeps, or remove them.")
    );
}

#[test]
fn step2_row_titles() {
    let mut m = CreateModel::new();
    assert!(m.choose_preset_bare("3of5-2heirs"));
    let a = m.participants()[0];
    m.set_name(a, "Ann");
    assert_eq!(m.row_title(a), "Ann");
    m.set_name(a, "");
    let add = |m: &mut CreateModel, role: Option<Role>| {
        let r = m.add_participant();
        if let Some(role) = role {
            m.one_set_role(r, role);
        }
        r
    };
    let c1 = add(&mut m, Some(Role::Cosigner));
    let c2 = add(&mut m, Some(Role::Cosigner));
    let h = add(&mut m, Some(Role::Heir));
    let e = add(&mut m, Some(Role::Helper));
    let n = add(&mut m, None);
    let titles: Vec<String> = [a, c1, c2, h, e].iter().map(|r| m.row_title(*r)).collect();
    assert_eq!(
        titles,
        [
            "Creator",
            "Co-signer 1",
            "Co-signer 2",
            "Heir 1",
            "Executor 1"
        ]
    );
    assert_eq!(m.row_title(n), "New participant");
    m.remove_participant(c1);
    assert_eq!(m.row_title(c2), "Co-signer 2");
}

#[test]
fn step2_seat_names_and_spends() {
    use create::seats::{seat_name, seat_spends};
    let live = Dating::Live(CARD_TIP);
    let no = Dating::Unknown;
    for base in ["owner-heir", "2of3-heir", "3of5-2heirs"] {
        for p in [base.to_owned(), format!("{base}-tr")] {
            let p = p.as_str();
            match base {
                "owner-heir" => {
                    assert_eq!(seat_name(p, 0), Some("Owner"), "{p}");
                    assert_eq!(seat_spends(p, 0, live).as_deref(), Some("Alone, any time"));
                    assert_eq!(seat_name(p, 1), Some("Heir"), "{p}");
                    assert_eq!(
                        seat_spends(p, 1, live).as_deref(),
                        Some(
                            "Alone, from block 1,260,000, estimated between 2043-08-26 and 2045-06-04"
                        ),
                        "{p}"
                    );
                    assert_eq!(
                        seat_spends(p, 1, no).as_deref(),
                        Some("Alone, from block 1,260,000"),
                        "{p}"
                    );
                }
                "2of3-heir" => {
                    for s in 0..3 {
                        assert_eq!(
                            seat_name(p, s),
                            Some(["Key 1 of 3", "Key 2 of 3", "Key 3 of 3"][s]),
                            "{p}"
                        );
                        assert_eq!(
                            seat_spends(p, s, no).as_deref(),
                            Some("With any 1 other key, any time"),
                            "{p}"
                        );
                    }
                    assert_eq!(seat_name(p, 3), Some("Heir"), "{p}");
                }
                _ => {
                    for s in 0..5 {
                        assert_eq!(
                            seat_name(p, s).map(str::to_owned),
                            Some(format!("Key {} of 5", s + 1)),
                            "{p}"
                        );
                        assert_eq!(
                            seat_spends(p, s, no).as_deref(),
                            Some("With any 2 other keys, any time"),
                            "{p}"
                        );
                    }
                    assert_eq!(seat_name(p, 5), Some("Heir 1"), "{p}");
                    assert_eq!(
                        seat_spends(p, 5, live).as_deref(),
                        Some("Alone, 65,535 blocks (409 to 501 days) after each deposit"),
                        "{p}"
                    );
                    assert_eq!(seat_name(p, 6), Some("Heir 2"), "{p}");
                    assert_eq!(seat_name(p, 7), None, "{p}");
                    assert_eq!(seat_spends(p, 7, live), None, "{p}");
                }
            }
        }
    }
}

// ---- walk-2 PR 2, S2: steps 3 and 4's model, Mint's gate (D24-E24, D24-E25) ---

#[test]
fn step3_seat_path_parse() {
    use create::seats::seat_path;
    let l1 = "mr: create needs a key for every seat: typed @0 at m/270028'/1'/0', typed @1 at \
              m/270028'/1'/1'; `mr` never generates a seed";
    let l2 = "mr: create needs a key for every seat: typed @10 at m/270028'/1'/10', typed @1 at \
              m/270028'/1'/1'; `mr` never generates a seed";
    assert_eq!(seat_path(l1, 0).as_deref(), Some("m/270028'/1'/0'"));
    assert_eq!(seat_path(l1, 1).as_deref(), Some("m/270028'/1'/1'"));
    assert_eq!(seat_path(l1, 2), None);
    assert_eq!(seat_path(l2, 1).as_deref(), Some("m/270028'/1'/1'"));
}

/// Exit-code review M2: mr's path line counts only under a code with the INVALID bit
/// (mr's class for it). The same line under 1, 8 or 64 is another result: no paths.
#[test]
fn step3_path_line_only_under_invalid() {
    const LINE: &str = "create needs a key for every seat: --keys @j=KEY …, typed @0 at \
                        m/270028'/1'/0', typed @1 at m/270028'/1'/1'; `mr` never generates a seed";
    let api = Recorder::default();
    let (node, _sc) = connected(100);
    for code in [1u8, 8, 64] {
        let mut m = owner_heir();
        api.fake(Fake::Warned {
            code,
            failure: LINE,
            warnings: &[],
        });
        open_step3(&mut m, &node, &api);
        assert!(
            matches!(m.path_line(&node), PathLine::Other { .. }),
            "code {code}"
        );
        assert!(
            m.seat_blocks(&node).iter().all(|b| b.path.is_none()),
            "code {code}: no path"
        );
    }
    // Under 2 (and 18, a sum holding it) the same line gives the paths.
    for code in [2u8, 18] {
        let mut m = owner_heir();
        api.fake(Fake::Warned {
            code,
            failure: LINE,
            warnings: &[],
        });
        open_step3(&mut m, &node, &api);
        assert!(
            matches!(m.path_line(&node), PathLine::Paths { .. }),
            "code {code}"
        );
    }
}

// Runs at tip 324,700 (`connected(TIP.blocks)`). Its 4-line count holds only at that
// tip: at height 100 mr adds two tip warnings and gives 6 lines.
#[test]
fn step3_path_line_panel() {
    // At the example's tip (324,700): mr prints no tip warning there.
    let (node, _sc) = connected(TIP.blocks);
    let api = Recorder::default();
    let mut m = example();
    open_step3(&mut m, &node, &api);
    match m.path_line(&node) {
        PathLine::Paths {
            line,
            panel,
            legend,
            warnings,
        } => {
            assert!(
                warnings.is_empty(),
                "no warning line at 324,700: {warnings:?}"
            );
            assert!(
                line.starts_with("mr: create needs a key for every seat:"),
                "{line}"
            );
            let lines: Vec<&str> = panel.lines().iter().map(|l| l.text.as_str()).collect();
            assert_eq!(lines.len(), 4, "every line the call printed: {lines:?}");
            assert_eq!(
                lines[0],
                "template preset owner-heir, in the stored numbering: \
                 wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))"
            );
            assert!(
                lines[1].starts_with("privacy: every preset's lock is `after(1260000)`"),
                "{lines:?}"
            );
            assert!(lines[2].starts_with("tip = "), "{lines:?}");
            assert_eq!(lines[3], line, "mr's line last");
            assert_eq!(
                legend,
                ["`--keys` is the Key record field of each seat at step 3."],
                "Create's legend"
            );
        }
        other => panic!("{other:?}"),
    }
}

// D24-E35 item 8: mr's first tip warning names its unit ("more than 180
// days", mnemonic-refugium PR 108).
#[test]
fn mr_codec_tip_warning_days() {
    let (node, _sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    open_step3(&mut m, &node, &api);
    let PathLine::Paths { panel, .. } = m.path_line(&node) else {
        panic!("{:?}", m.path_line(&node))
    };
    let lines: Vec<&str> = panel.lines().iter().map(|l| l.text.as_str()).collect();
    assert_eq!(lines.len(), 6, "every line the call printed: {lines:?}");
    assert_eq!(lines[3], format!("warning: {TIP_W1}"), "{lines:?}");
    assert_eq!(lines[4], format!("warning: {TIP_W2}"), "{lines:?}");
}

// ---- D24-E35: warning lines above the fold, the note -----------------------

/// The texts of `lines`.
fn texts(lines: &[WarningLine]) -> Vec<String> {
    lines.iter().map(|w| w.text.clone()).collect()
}

/// `W1` and `W2` whole.
fn tip_lines() -> Vec<String> {
    vec![format!("warning: {TIP_W1}"), format!("warning: {TIP_W2}")]
}

const SET_END: &str =
    "slot 0 ends at epoch 7,610 (height 499,988,960, estimated after the year 9999)";

#[test]
fn warning_lines_rules() {
    let of = |out: &str, err: &str| -> Vec<(String, bool)> {
        warnings::warning_lines(&Panel::new(out, "", err))
            .into_iter()
            .map(|w| (w.text, w.tip_note))
            .collect()
    };
    let own = |v: &[(&str, bool)]| -> Vec<(String, bool)> {
        v.iter().map(|(t, n)| ((*t).to_owned(), *n)).collect()
    };
    // (a) stdout's lines too, in the panel's order; the note on the tip line.
    assert_eq!(
        of(
            "x\nwarning: in stdout\n",
            "warning: tip height 1 and time 2 disagree by 3 days\nmr: refused (constructed)\n"
        ),
        own(&[
            ("warning: in stdout", false),
            ("warning: tip height 1 and time 2 disagree by 3 days", true)
        ]),
        "(a)"
    );
    // (b) the set-end line dropped; the note on the last tip line only.
    let w1 = format!("warning: {TIP_W1}");
    let w2 = format!("warning: {TIP_W2}");
    let err = format!(
        "{w1}\n{w2}\nwarning: {SET_END}\nwarning: seats @0 and @1 hold one seed (constructed)\n"
    );
    assert_eq!(
        of("", &err),
        own(&[
            (&w1, false),
            (&w2, true),
            (
                "warning: seats @0 and @1 hold one seed (constructed)",
                false
            )
        ]),
        "(b)"
    );
    // (c) the tip's-time line is a tip warning.
    let c = "warning: the tip's time is 3 days before this release's anchor (2020-09-01): check \
             `--time`";
    assert_eq!(of("", c), own(&[(c, true)]), "(c)");
    // (d) `warning: ` not at the line's start: no warning line.
    assert_eq!(
        of(
            "",
            "mr: warning: tip height 1\n note: warning: tip height 1\n warning: tip height 1"
        ),
        own(&[]),
        "(d)"
    );
    // (e) "tip height" elsewhere in the line: not a tip warning.
    let e = "warning: a constructed warning about the tip height 100";
    assert_eq!(of("", e), own(&[(e, false)]), "(e)");
    // (f) nothing.
    assert_eq!(of("", ""), own(&[]), "(f)");
    for t in [
        "warning: tip height 1",
        "warning: the tip's time is 3 days",
        "warning: this release's anchor is 9 days old",
    ] {
        assert!(warnings::is_tip_warning(t), "a tip warning: {t}");
    }
    for t in [
        "warning: tip heights 1",
        "warning: a tip height 1",
        "warning: this release's anchors",
    ] {
        assert!(!warnings::is_tip_warning(t), "not a tip warning: {t}");
    }
}

#[test]
fn create_step3_warnings_above_details() {
    // (i) place 1 at a tip of height 100 (real mr).
    let (node, _sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    open_step3(&mut m, &node, &api);
    match m.path_line(&node) {
        PathLine::Paths {
            warnings, panel, ..
        } => {
            assert_eq!(texts(&warnings), tip_lines(), "(i) mr's two tip warnings");
            let lines: Vec<String> = panel.lines().iter().map(|l| l.text.clone()).collect();
            assert_eq!(lines.len(), 6, "(i) the panel keeps every line: {lines:?}");
            for w in tip_lines() {
                assert!(lines.contains(&w), "(i) the panel keeps {w:?}");
            }
        }
        other => panic!("(i) {other:?}"),
    }
    // (ii) at 324,700: none.
    let (node, _sc) = connected(TIP.blocks);
    let mut m = example();
    open_step3(&mut m, &node, &api);
    match m.path_line(&node) {
        PathLine::Paths { warnings, .. } => assert!(warnings.is_empty(), "(ii) {warnings:?}"),
        other => panic!("(ii) {other:?}"),
    }
    // (iii) place 2: a constructed code 1 with a set-end line and one other.
    let mut m = example();
    api.fake(Fake::Warned {
        code: 1,
        failure: "create refused (constructed)",
        warnings: &[SET_END, "a constructed warning"],
    });
    open_step3(&mut m, &node, &api);
    match m.path_line(&node) {
        PathLine::Other { warnings, .. } => assert_eq!(
            texts(&warnings),
            ["warning: a constructed warning"],
            "(iii) the set-end line given only in the panel"
        ),
        other => panic!("(iii) {other:?}"),
    }
}

#[test]
fn step3_path_see_details() {
    let see = |m: &CreateModel, node: &Node| -> Vec<(Option<String>, bool)> {
        m.seat_blocks(node)
            .into_iter()
            .map(|b| (b.path, b.see_details))
            .collect()
    };
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let mut m = owner_heir();
    api.fake(Fake::Refused(
        "create needs a key for every seat: --keys @j=KEY …, typed @0 at m/270028'/1'/0'; \
         `mr` never generates a seed",
    ));
    open_step3(&mut m, &node, &api);
    assert!(matches!(m.path_line(&node), PathLine::Paths { .. }));
    assert_eq!(
        see(&m, &node),
        [(Some("m/270028'/1'/0'".to_owned()), false), (None, true)],
        "the hint only where mr's line gives no path"
    );
    // The real mr's line: both paths, no hint.
    let mut m = owner_heir();
    open_step3(&mut m, &node, &api);
    assert_eq!(
        see(&m, &node),
        [
            (Some("m/270028'/1'/0'".to_owned()), false),
            (Some("m/270028'/1'/1'".to_owned()), false)
        ]
    );
    // The node then Node not reachable: no path, no hint.
    balance_read_fails(&mut node, &sc, Failure::Http { status: 401 });
    assert_eq!(see(&m, &node), [(None, false), (None, false)], "waiting");
    // Another result: no path, no hint.
    let (node, _sc) = connected(100);
    let mut m = owner_heir();
    api.fake(Fake::Refused("x"));
    open_step3(&mut m, &node, &api);
    assert!(matches!(m.path_line(&node), PathLine::Other { .. }));
    assert_eq!(
        see(&m, &node),
        [(None, false), (None, false)],
        "another result"
    );
}

#[test]
fn step3_path_call_attests() {
    for tick in [true, false] {
        let mut m = example();
        m.set_sibling_tick(tick);
        assert!(m.path_request(TIP).no_other_cards_on_these_paths, "{tick}");
        assert!(m.mint_request(TIP).no_other_cards_on_these_paths, "{tick}");
    }
    let (node, _sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    m.set_sibling_tick(false);
    open_step3(&mut m, &node, &api);
    match m.path_line(&node) {
        PathLine::Paths { line, .. } => {
            assert!(
                line.starts_with("mr: create needs a key for every seat:"),
                "{line}"
            )
        }
        other => panic!("{other:?}"),
    }
}

// ---- step 4 before Mint: the summary and the refusal's lead (walk-2 PR 3) --

/// `Dating::Live` at the plan's dating tip (327,424 / 1,792,634,352).
const LIVE: Dating = Dating::Live(DTip {
    height: 327_424,
    time: 1_792_634_352,
});

#[test]
fn mint_summary_key_record_cell() {
    use create::summary::{KeyKind, key_record_cell};
    let cell = |r: Option<&str>| key_record_cell(r);
    let fp = |s: &str| (s.to_owned(), KeyKind::Fingerprint);
    let entered = ("entered (mr reads it at Mint)".to_owned(), KeyKind::Entered);
    assert_eq!(
        cell(Some("[9a6a2580/270028h/1h/0h]tpubDCCa6we…")),
        fp("9a6a2580")
    );
    assert_eq!(cell(Some("[9A6A2580]tpubDCCa6we…")), fp("9a6a2580"));
    assert_eq!(cell(Some("[9a6a258/270028h]tpubDCCa6we…")), entered);
    assert_eq!(cell(Some("[9a6a25801/270028h]tpubDCCa6we…")), entered);
    assert_eq!(cell(Some("[9g6a2580/270028h]tpubDCCa6we…")), entered);
    assert_eq!(cell(Some("tpubDCCa6we…")), entered);
    assert_eq!(
        cell(Some("MK1 QXYZ")),
        ("mk1 plate".to_owned(), KeyKind::Mk1Plate)
    );
    assert_eq!(
        cell(Some("mk1qxyz")),
        ("mk1 plate".to_owned(), KeyKind::Mk1Plate)
    );
    assert_eq!(cell(None), ("not yet".to_owned(), KeyKind::NotYet));
    // Through the model.
    let first = |m: &CreateModel| {
        let r = &m.mint_summary(Dating::Unknown).unwrap().rows[0];
        (r.key_record.clone(), r.key_kind)
    };
    let mut m = owner_heir();
    m.edit_key(
        0,
        &format!("vpub{}", &REC0[REC0.find("]tpub").unwrap() + 5..]),
    );
    assert!(m.key_field(0).refusal().is_some(), "the vpub key refused");
    assert_eq!(first(&m), ("not yet".to_owned(), KeyKind::NotYet));
    m.edit_key(0, PLATE0);
    assert_eq!(first(&m), ("mk1 plate".to_owned(), KeyKind::Mk1Plate));
}

// ---- walk-2 PR 2, S3: numerals, heads, rail, bar, cards: model ---------------

fn spec_folded() -> String {
    let s = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../design/SPEC_ui_refugium_wallet.md"
    ))
    .unwrap();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// G1 (PM-12 item 1): SPEC_ui §8.3 carries the Preset multi-role block: the
/// pointer sentence, PT-1 to PT-6 and AT-ITEM4 each as a text block, and the
/// corrected mr quote at both places.
#[test]
fn pmp_texts_in_spec_ui() {
    use refugium_view::create::texts;
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../design/SPEC_ui_refugium_wallet.md"
    ))
    .unwrap()
    // A Windows checkout may end lines with CRLF.
    .replace("\r\n", "\n");
    let fold = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let folded = fold(&raw);
    assert!(
        folded.contains(
            "Multi-role rows of the Preset entry are specified in design/SPEC_preset_multi_role.md."
        ),
        "the pointer sentence is missing"
    );
    let block = |id: &str| -> Option<String> {
        let open = format!("```text {id}\n");
        let start = raw.find(&open)? + open.len();
        let end = raw[start..].find("\n```")?;
        Some(fold(&raw[start..start + end]))
    };
    let want = [
        ("PT-1", texts::ROW_COSIGNER_DISABLED),
        ("PT-2", texts::LETTER_IN_OTHER_SET),
        ("PT-3", texts::SET_LABEL_ROLE),
        ("PT-4", texts::SEEDS_ITEM_ROLE),
        ("PT-5", texts::LETTER_ITEM_ROLE),
        ("PT-6", texts::PEOPLE_INSTRUCTION),
        ("AT-ITEM4", refugium_view::create::menu::mint::SUMMARY_KITS),
    ];
    for (id, text) in want {
        assert!(!text.trim().is_empty(), "{id}: the constant is empty");
        assert_eq!(
            block(id),
            Some(fold(text)),
            "{id}: not a text block of SPEC_ui"
        );
    }
    // The mr quote names the executor role without letters, at both places.
    assert!(
        folded.contains(
            "the executor names no helper role and no executor role without letters (the run declares no helper role and no executor role without letters)\" (run at mr 93643997)"
        ),
        "the mr quote at D24-E33 (8)"
    );
    assert!(
        folded.contains(
            "role and no executor role without letters (the run declares no helper role and no executor role without letters)\", run at mr 93643997)"
        ),
        "the mr quote in the journey decision"
    );
    assert!(
        !folded.contains("(the run declares no helper role)"),
        "an old mr quote remains"
    );
}

#[test]
fn step1_preset_cards() {
    use create::cards::{CardLine, preset_card};
    use mr_codec::app::create::TEMPLATE_PRESETS;
    let line = |t: &str, heir: bool| CardLine {
        text: t.to_owned(),
        heir,
    };
    let no = Dating::Unknown;
    let c = preset_card("owner-heir", no).unwrap();
    assert_eq!(c.title, "Owner and heir");
    assert_eq!(
        c.blurb,
        "One seed for you, one for your heir. Simple, and a good first Refugium."
    );
    assert_eq!(
        c.lines,
        [
            line("You: any time", false),
            line("Your heir: from block 1,260,000", true)
        ]
    );
    let c = preset_card("2of3-heir", no).unwrap();
    assert_eq!(c.title, "2-of-3 and heir");
    assert_eq!(
        c.lines,
        [
            line("Any 2 of 3 keys: any time", false),
            line("Your heir: from block 1,260,000", true)
        ]
    );
    let c = preset_card("3of5-2heirs", no).unwrap();
    assert_eq!(c.title, "3-of-5 and two heirs");
    assert_eq!(
        c.lines,
        [
            line("Any 3 of 5 keys: any time", false),
            line(
                "Heir 1 alone: 65,535 blocks (409 to 501 days) after each deposit",
                true
            ),
            line("Heir 2 alone: from block 1,260,000", true)
        ]
    );
    assert_eq!(
        c.heir_note.as_deref(),
        Some(
            "Heir 1's wait starts again with each deposit: the key holders must refresh each \
             deposit within 65,535 blocks (409 to 501 days) (send it to a new address of this Refugium), or heir 1 can spend it."
        )
    );
    // S4-1: the Build my own card.
    let bmo = CreateModel::new().step1_cards(no).pop().unwrap();
    assert_eq!(bmo.title, "Build my own");
    assert_eq!(
        bmo.lines,
        [
            line(
                "You choose the people first, then each refuge and who can spend from it.",
                false
            ),
            line("Up to 8 refuges in one Refugium.", false)
        ]
    );
    let c = preset_card("owner-heir", Dating::Live(CARD_TIP)).unwrap();
    assert_eq!(
        c.lines[1].text,
        "Your heir: from block 1,260,000, estimated between 2043-08-26 and 2045-06-04"
    );
    let tr = preset_card("owner-heir-tr", no).unwrap();
    let wsh = preset_card("owner-heir", no).unwrap();
    assert_eq!(tr.title, "Owner and heir (taproot)");
    assert_eq!((tr.blurb, &tr.lines), (wsh.blurb, &wsh.lines));
    for (name, _, d) in TEMPLATE_PRESETS {
        let c = preset_card(name, no).unwrap();
        assert_eq!(c.name, name);
        assert_eq!(c.description, d, "{name}");
        assert_eq!(
            c.heir_note.is_some(),
            name.starts_with("3of5-2heirs"),
            "{name}"
        );
    }
    let mut m = CreateModel::new();
    let names = |m: &CreateModel| -> Vec<&str> {
        m.preset_cards(no)
            .into_iter()
            .map(|(c, _)| c.name)
            .collect()
    };
    assert_eq!(names(&m), ["owner-heir", "2of3-heir", "3of5-2heirs"]);
    m.set_level(Level::Advanced);
    assert_eq!(
        names(&m),
        [
            "owner-heir",
            "owner-heir-tr",
            "2of3-heir",
            "2of3-heir-tr",
            "3of5-2heirs",
            "3of5-2heirs-tr"
        ]
    );
    assert!(m.choose_preset_bare("2of3-heir"));
    let chosen: Vec<bool> = m.preset_cards(no).into_iter().map(|(_, s)| s).collect();
    assert_eq!(chosen, [false, false, true, false, false, false]);
    // Walk-2 PR 3 [D24-E20]: mr's description is no longer part of the
    // card, nor of its spoken description.
    assert_eq!(
        preset_card("owner-heir", no).unwrap().spoken,
        "One seed for you, one for your heir. Simple, and a good first Refugium.\nYou: any \
         time\nYour heir: from block 1,260,000"
    );
    assert_eq!(
        preset_card("3of5-2heirs", no).unwrap().spoken,
        "Five key holders, and two heirs with different waits.\nAny 3 of 5 keys: any \
         time\nHeir 1 alone: 65,535 blocks (409 to 501 days) after each deposit\nHeir 2 alone: from block \
         1,260,000\nHeir 1's wait starts again with each deposit: the key holders must \
         refresh each deposit within 65,535 blocks (409 to 501 days) (send it to a new address of this Refugium), or \
         heir 1 can spend it."
    );
}

/// §8.3 "Step 1's details" [D24-E34 (1)]: heir 1's sentence, `<W>` filled.
const HEIR1_SENTENCE: &str = "Heir 1's wait is 65,535 blocks (`older(65535)`): \"65,535 blocks (409 to 501 days)\" as \
Refugium Wallet writes it, rounded down, and \"about 410 days\" as mr writes it; at 9 minutes per block \
it is 409.6 days.";

#[test]
fn step1_details_lines() {
    use mr_codec::app::create::TEMPLATE_PRESETS;
    let mut m = CreateModel::new();
    assert_eq!(
        m.step1_details(),
        [
            "owner-heir: the owner spends any time, the heir after the epoch deadline",
            "2of3-heir: 2-of-3, or the heir after the deadline",
            "3of5-2heirs: 3-of-5, or heir 1 after older(65535) (per UTXO: the quorum refreshes \
             each within about 410 days), or heir 2 after the deadline",
            HEIR1_SENTENCE,
        ],
        "Guided: one line per offered preset, then heir 1's sentence"
    );
    m.set_level(Level::Advanced);
    let d = m.step1_details();
    assert_eq!(d.len(), 7, "Advanced: six presets and the sentence: {d:?}");
    let order = [
        "owner-heir",
        "owner-heir-tr",
        "2of3-heir",
        "2of3-heir-tr",
        "3of5-2heirs",
        "3of5-2heirs-tr",
    ];
    for (i, name) in order.iter().enumerate() {
        let (_, _, desc) = TEMPLATE_PRESETS.iter().find(|(n, _, _)| n == name).unwrap();
        assert_eq!(d[i], format!("{name}: {desc}"), "line {i}");
    }
    assert_eq!(d[6], HEIR1_SENTENCE, "the sentence last, as written");
    assert!(
        !d[6].contains("§5.4"),
        "the spec's cross-reference is not shown"
    );
}

#[test]
fn create_dating_from_session_tip() {
    use create::cards::dating;
    let node = Node::new(Network::signet(), resolve());
    assert_eq!(dating(&node), Dating::Unknown);
    let (mut node, sc) = connected(100);
    let live = Dating::Live(DTip {
        height: 100,
        time: i64::from(TIP_TIME),
    });
    assert_eq!(dating(&node), live);
    balance_read_fails(&mut node, &sc, Failure::Http { status: 401 });
    assert_eq!(dating(&node), live, "the session tip is kept");
}

// ---- step 3 -----------------------------------------------------------------

#[test]
fn create_step3_path_line_other_result() {
    let (node, _sc) = connected(100);
    let api = Recorder::default();
    for (fake, state, lead) in [
        (
            Fake::Refused("create refused (constructed)"),
            CallState::Refused,
            "mr: create refused (constructed)",
        ),
        (
            Fake::Usage("usage (constructed)"),
            CallState::Usage,
            "Refugium Wallet built a request that mr refuses as a usage error. This is a bug in Refugium Wallet; nothing was saved.",
        ),
        (
            Fake::Code0None,
            CallState::Usage,
            "Refugium Wallet built a request that mr refuses as a usage error. This is a bug in Refugium Wallet; nothing was saved.",
        ),
    ] {
        let mut m = owner_heir();
        api.fake(fake);
        open_step3(&mut m, &node, &api);
        match m.path_line(&node) {
            PathLine::Other { heading, shown, .. } => {
                assert_eq!(
                    heading,
                    "Correct what mr names before the paths can be shown."
                );
                assert_eq!(shown.state(), state);
                assert_eq!(shown.lead()[0], lead);
            }
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn create_step3_path_line_waits_for_synced() {
    let api = Recorder::default();
    // Not connected.
    let node = Node::new(Network::signet(), resolve());
    let mut m = owner_heir();
    open_step3(&mut m, &node, &api);
    assert_eq!(
        m.path_line(&node),
        PathLine::Waiting(path_waits("Not connected"))
    );
    // Node not reachable (check 1: no cookie).
    let mut node = Node::new(Network::signet(), resolve());
    connect(&mut node, &ScriptedCore::new());
    assert_eq!(node.state().name(), "Node not reachable");
    open_step3(&mut m, &node, &api);
    assert_eq!(
        m.path_line(&node),
        PathLine::Waiting(path_waits("Node not reachable"))
    );
    // Node not reachable reached from a Synced node, which has a session tip
    // (whole-diff r1 I-1): a Synced Connect, then a row R1 reply to a fake
    // Balance read. A path line drawn at the session tip whatever the node
    // state would call here and show the paths.
    let (mut synced, sc) = connected(100);
    balance_read_fails(&mut synced, &sc, Failure::Http { status: 401 });
    assert!(synced.session_tip().is_some(), "the session tip is kept");
    let mut fresh = owner_heir();
    open_step3(&mut fresh, &synced, &api);
    assert_eq!(
        fresh.path_line(&synced),
        PathLine::Waiting(path_waits("Node not reachable"))
    );
    assert!(
        api.calls().is_empty(),
        "a path line call while Node not reachable"
    );
    // Syncing.
    let sc = ScriptedCore::new().synced_but(
        NOW,
        Method::GetBlockchainInfo,
        chain_info("signet", 10, 20, NOW, TIP_TIME as u64),
    );
    let mut node = Node::new(Network::signet(), resolve());
    connect(&mut node, &sc);
    assert_eq!(node.state().name(), "Syncing");
    open_step3(&mut m, &node, &api);
    assert_eq!(m.path_line(&node), PathLine::Waiting(path_waits("Syncing")));
    // No call in any of them.
    assert!(api.calls().is_empty());
}

#[test]
fn create_step3_slip132_refused() {
    let tail = "DCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
    let (node, _sc) = connected(100);
    for prefix in [
        "Vpub", "Upub", "vpub", "upub", "Zpub", "Ypub", "zpub", "ypub",
    ] {
        for origin in ["", "[9a6a2580/270028h/1h/0h]"] {
            let api = Recorder::default();
            let mut m = owner_heir();
            m.edit_key(0, &format!("{origin}{prefix}{tail}"));
            m.edit_key(1, REC1);
            let f = m.key_field(0);
            assert_eq!(
                f.refusal().as_deref(),
                Some(
                    format!(
                        "This key is in a wallet-specific form ({prefix}…). Export it from your \
                         signer as a plain tpub key record, `[fingerprint/path]tpub…`, at this \
                         seat's path."
                    )
                    .as_str()
                ),
                "{origin}{prefix}"
            );
            assert!(f.record().is_none(), "the seat has no record");
            assert_eq!(m.keys_values(), [REC1]);
            // Mint waits, and no call is made.
            assert_eq!(
                m.mint_gate(&node).reason.as_deref(),
                Some(waits("Synced").as_str())
            );
            assert!(!m.mint_gate(&node).enabled);
            assert!(api.calls().is_empty());
        }
    }
}

#[test]
fn create_step3_key_normalisation() {
    let rec0 = REC0.trim_start_matches("@0=");
    let mut m = owner_heir();
    // The whitespace rule first.
    m.edit_key(0, &format!("  {REC0}\n"));
    assert_eq!(m.key_field(0).record().as_deref(), Some(REC0));
    // A leading `@<j>=` equal to the field's own seat is dropped.
    m.edit_key(0, rec0);
    assert_eq!(m.key_field(0).record().as_deref(), Some(REC0));
    m.edit_key(0, &format!("\t@0={rec0} "));
    assert_eq!(m.key_field(0).record().as_deref(), Some(REC0));
    assert_eq!(m.key_field(0).refusal(), None);
    // Any other `@<k>=` is refused, even past the template's last seat.
    for k in [1, 7] {
        m.edit_key(0, &format!("@{k}={rec0}"));
        assert_eq!(
            m.key_field(0).refusal().as_deref(),
            Some(
                format!("This key is labelled for seat @{k}: paste it into that seat's field.")
                    .as_str()
            )
        );
        assert!(m.key_field(0).record().is_none());
    }
    // Then the SLIP-132 check, on the text left after the label and trimming.
    m.edit_key(0, " @0=[9a6a2580/270028h/1h/0h]vpubXYZ ");
    assert!(
        m.key_field(0)
            .refusal()
            .unwrap()
            .starts_with("This key is in a wallet-specific form (vpub…).")
    );
}

#[test]
fn create_step3_seed_refused() {
    let mut m = example();
    let words = "abandon ability able about above absent absorb abstract";
    for text in [words, "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx"] {
        assert!(m.edit_key(0, text), "{text:?} refused");
        let f = m.key_field(0);
        assert_eq!(f.text(), "");
        assert_eq!(
            f.refusal().as_deref(),
            Some(refugium_view::field_guard::SEED_RULE_TEXT)
        );
        assert!(f.record().is_none());
    }
}

#[test]
fn create_step3_mk1_plate_accepted() {
    let mut m = owner_heir();
    // PLATE0's two strings, as `mk encode` prints them, on two lines.
    let pasted = PLATE0.replacen(' ', "\n", 1);
    assert!(!m.edit_key(0, &pasted));
    assert_eq!(m.key_field(0).refusal(), None);
    assert_eq!(
        m.key_field(0).record().as_deref(),
        Some(format!("@0={PLATE0}").as_str())
    );
    m.edit_key(1, REC1);
    assert_eq!(m.keys_values(), [format!("@0={PLATE0}"), REC1.to_owned()]);
}

#[test]
fn create_keys_cleared_on_participant_change() {
    let mut m = example();
    let extra = m.add_participant();
    for seat in 0..2 {
        assert_eq!(m.key_field(seat).cleared_text(), Some(CLEARED), "add");
        assert!(m.key_field(seat).record().is_none());
    }
    m.edit_key(0, REC0);
    m.edit_key(1, REC1);
    m.remove_participant(extra);
    for seat in 0..2 {
        assert_eq!(m.key_field(seat).cleared_text(), Some(CLEARED), "remove");
        assert!(m.key_field(seat).record().is_none());
    }
}

// ---- step 4 -----------------------------------------------------------------

#[test]
fn create_step4_mint_disabled() {
    let api = Recorder::default();
    // Without a record for every seat.
    let (mut node, _sc) = connected(100);
    let mut m = owner_heir();
    m.edit_key(0, REC0);
    let g = m.mint_gate(&node);
    assert!(!g.enabled);
    assert_eq!(g.reason.as_deref(), Some(waits("Synced").as_str()));
    // Without a Synced node.
    let m2 = example();
    let fresh = Node::new(Network::signet(), resolve());
    let g = m2.mint_gate(&fresh);
    assert!(!g.enabled);
    assert_eq!(g.reason.as_deref(), Some(waits("Not connected").as_str()));
    // With both, while another job holds the lock: that job's line.
    m.edit_key(1, REC1);
    assert!(m.mint_gate(&node).enabled);
    for kind in [
        JobKind::Connect,
        JobKind::Check,
        JobKind::Run,
        JobKind::BalanceRead,
        JobKind::ReceiveRead,
        JobKind::Build,
    ] {
        let ticket = if kind == JobKind::Connect {
            node.begin_connect(&resolve).unwrap()
        } else {
            node.begin_job(kind).unwrap()
        };
        let g = m.mint_gate(&node);
        assert!(!g.enabled, "{kind:?}");
        assert_eq!(g.reason.as_deref(), Some(kind.line()), "{kind:?}");
        if kind == JobKind::Run {
            assert_eq!(g.reason.as_deref(), Some(RUN_LINE));
        }
        assert!(
            m.begin_mint(&mut node).is_err(),
            "{kind:?}: two jobs at once"
        );
        node.abandon(ticket);
    }
    // Enabled when none runs.
    assert!(m.mint_gate(&node).enabled);
    assert_eq!(m.mint_gate(&node).reason, None);
    assert!(api.calls().is_empty());
}

#[test]
fn create_mint_tip_read_fails() {
    // Check 6 fails: no api::create, R14's text in place of the result.
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    mint_failing(
        &mut m,
        &mut node,
        &sc,
        &api,
        Ok(chain_info("signet", 10, 20, NOW, TIP_TIME as u64)),
    );
    assert!(api.calls().is_empty());
    assert_eq!(m.job_text(), Some(SYNCING_10_OF_20));
    assert!(m.minted().is_none());
    assert!(m.mint_shown().is_none());
    assert!(m.mint_gate(&node).enabled, "Mint enabled again");
    assert_eq!(node.state(), &NodeState::Synced);
    // An RPC error (row R10).
    let (mut node, sc) = connected(100);
    let mut m = example();
    mint_failing(
        &mut m,
        &mut node,
        &sc,
        &api,
        Err(Failure::Rpc {
            code: -1,
            message: "x".into(),
        }),
    );
    assert!(api.calls().is_empty());
    assert!(
        m.job_text()
            .unwrap()
            .starts_with("Bitcoin Core answered getblockchaininfo with an error: "),
        "{:?}",
        m.job_text()
    );
    assert!(m.mint_gate(&node).enabled, "Mint enabled again");
    assert_eq!(node.state(), &NodeState::Synced);
    // A later Mint that passes replaces the text with its result.
    mint(&mut m, &mut node, &sc, &api);
    assert_eq!(m.job_text(), None);
    assert!(m.minted().is_some());
}

#[test]
fn create_step4_save_text_file() {
    let home = scratch("save");
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    assert_eq!(m.save_text(), None, "nothing to save before Minted");
    mint(&mut m, &mut node, &sc, &api);
    // The dialog starts at kit-notes-<set id>.txt in the home directory.
    let path = m.save_dialog_path(&home).expect("a card to save");
    assert_eq!(path, home.join("kit-notes-881b843e8775d317.txt"));
    // Save writes the panel's lines, in order, as UTF-8.
    let want: String = m
        .minted()
        .unwrap()
        .panel
        .lines()
        .iter()
        .map(|l| format!("{}\n", l.text))
        .collect();
    assert!(m.needs_close_question());
    assert_eq!(m.save(&path, false), SaveResult::Saved);
    assert_eq!(read(&path), want);
    assert!(
        !m.needs_close_question(),
        "a saved card: closing asks nothing"
    );
    // An existing file: asked before replacing; "Go back" writes nothing.
    std::fs::write(&path, "older").unwrap();
    assert_eq!(m.save(&path, false), SaveResult::AskReplace);
    assert_eq!(read(&path), "older");
    assert_eq!(m.save(&path, true), SaveResult::Saved);
    assert_eq!(read(&path), want);
    #[cfg(unix)]
    mode600(&path);
    // Mint again with no change: the same card, still saved.
    mint(&mut m, &mut node, &sc, &api);
    assert!(!m.needs_close_question());
    // A change and a new Mint: asked again, until that card is saved.
    let creator = m.participants()[0];
    m.set_name(creator, "Anne");
    assert!(m.minted().is_none());
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.needs_close_question());
    assert_eq!(m.save(&path, true), SaveResult::Saved);
    assert!(!m.needs_close_question());
}

// ---- the Minted section's model (walk-2 PR 3, D24-E27) ------------------------

#[test]
fn minted_who_can_spend_rule() {
    use create::minted::who_can_spend;
    assert_eq!(
        who_can_spend("owner-heir", LIVE),
        [
            "You: any time (Owner)",
            "Your heir: from block 1,260,000, estimated between 2043-08-26 and 2045-06-04 (Heir)"
        ]
    );
    assert_eq!(
        who_can_spend("2of3-heir", Dating::Unknown),
        [
            "Any 2 of 3 keys: any time (Key 1 of 3, Key 2 of 3, Key 3 of 3)",
            "Your heir: from block 1,260,000 (Heir)"
        ]
    );
    assert_eq!(
        who_can_spend("3of5-2heirs", Dating::Unknown),
        [
            "Any 3 of 5 keys: any time (Key 1 of 5, Key 2 of 5, Key 3 of 5, Key 4 of 5, Key 5 of \
             5)",
            "Heir 1 alone: 65,535 blocks (409 to 501 days) after each deposit (Heir 1)",
            "Heir 2 alone: from block 1,260,000 (Heir 2)"
        ]
    );
    assert_eq!(
        who_can_spend("owner-heir-tr", LIVE),
        who_can_spend("owner-heir", LIVE),
        "a -tr form as its wsh form"
    );
}

#[test]
fn minted_placeholder_legend() {
    use create::minted::placeholder_legend;
    use create::{PLACEHOLDER_INTRO, PLACEHOLDER_LINES};
    let line = |word: &str| {
        PLACEHOLDER_LINES
            .iter()
            .find(|(words, _)| words.contains(&word))
            .map(|(_, l)| *l)
            .unwrap()
    };
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let mut m = example();
    mint(&mut m, &mut node, &sc, &api);
    let v = m.minted().unwrap();
    let want: Vec<&str> = std::iter::once(PLACEHOLDER_INTRO)
        .chain(
            [
                "MR1_CARD",
                "NEW_CARD",
                "SEEDS",
                "THEIR_KIT_PLATES",
                "KEY_1",
                "THEIR_KIT_SEAT_CHECKS",
                "THEIR_KIT_SEAT_LINES",
                "XPUB",
                "LANGUAGE",
                "HEIGHT",
                "LEAD",
            ]
            .map(line),
        )
        .collect();
    assert_eq!(placeholder_legend(&v.panel.copy_all()), want);
    assert_eq!(v.placeholders, want);
    assert_eq!(
        placeholder_legend("run MR1_CARD now"),
        [PLACEHOLDER_INTRO, line("MR1_CARD")]
    );
    assert_eq!(
        placeholder_legend("LEAD then MR1_CARD"),
        [PLACEHOLDER_INTRO, line("MR1_CARD"), line("LEAD")],
        "the legend's order"
    );
    for none in ["MR1_CARDS", "XMR1_CARD", "the lead", "", "KEY_3"] {
        assert!(placeholder_legend(none).is_empty(), "{none:?}");
    }
    assert_eq!(
        placeholder_legend("EXECUTOR_KIT_SEAT_CHECKS"),
        [PLACEHOLDER_INTRO, line("EXECUTOR_KIT_PLATES")]
    );
    assert_eq!(placeholder_legend("FP"), [PLACEHOLDER_INTRO, line("XPUB")]);
}

#[test]
fn create_step4_wrong_path_refusal() {
    // REC1's record without its `@1=` label in seat @0's field (FOLLOWUPS
    // gui-plan-d23-r3 tests M-4: with the label, PMD-7h refuses it first).
    // The `--keys` legend part waits on
    // `design/agent-reports/gui-d23-3-stop-5.md`.
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = owner_heir();
    m.edit_key(0, REC1.trim_start_matches("@1="));
    m.edit_key(1, REC1);
    assert!(m.mint_gate(&node).enabled);
    mint(&mut m, &mut node, &sc, &api);
    let s = m.mint_shown().unwrap();
    assert_eq!(s.state(), CallState::Refused);
    assert!(s.lead()[0].starts_with("mr: seat @0: "), "{:?}", s.lead());
    assert!(
        s.lead()[0].contains(" is at m/270028'/1'/1', not at this seat's path m/270028'/1'/0'"),
        "{:?}",
        s.lead()
    );
    assert_eq!(
        s.continue_reason(),
        Some("mr refused: correct what its text names, then try again.")
    );
    assert!(m.minted().is_none());
}

#[test]
fn create_step4_mint_twice() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    mint(&mut m, &mut node, &sc, &api);
    let first = m.minted().unwrap().clone();
    mint(&mut m, &mut node, &sc, &api);
    let second = m.minted().unwrap();
    assert_eq!(second.set_id, first.set_id);
    assert_eq!(second.digest, first.digest);
    assert_eq!(second.strings, first.strings);
}

#[test]
fn create_step4_minted_seeds_legend() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    mint(&mut m, &mut node, &sc, &api);
    let v = m.minted().unwrap();
    assert!(
        v.legend.contains(
            &"`--seeds` (in the kit notes): a check each holder runs with `mr` on their own offline computer, typing their own seed at its seeds prompt (`--seeds -`), never on the command line. Refugium Wallet does not run it and cannot (D13). It must pass before the first deposit."
        ),
        "{:?}",
        v.legend
    );
    assert!(
        !v.legend
            .iter()
            .any(|l| l.starts_with("`--seeds`: Refugium Wallet never takes a seed"))
    );
}

#[test]
fn create_waits_when_not_synced() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    open_step3(&mut m, &node, &api);
    assert!(matches!(m.path_line(&node), PathLine::Paths { .. }));
    assert!(m.mint_gate(&node).enabled);
    let made = api.calls().len();
    // Row R1 to a fake Balance read: Node not reachable.
    balance_read_fails(&mut node, &sc, Failure::Http { status: 401 });
    let g = m.mint_gate(&node);
    assert!(!g.enabled);
    assert_eq!(
        g.reason.as_deref(),
        Some(waits("Node not reachable").as_str())
    );
    assert_eq!(
        m.path_line(&node),
        PathLine::Waiting(path_waits("Node not reachable"))
    );
    assert_eq!(api.calls().len(), made, "no call");
    // A Connect gives Synced: Mint enabled, step 3's path line shown again.
    let sc2 = ScriptedCore::new().synced_but(
        NOW,
        Method::GetBlockchainInfo,
        tip_reply(100, TIP_TIME as u64),
    );
    connect(&mut node, &sc2);
    assert_eq!(node.state(), &NodeState::Synced);
    assert!(m.mint_gate(&node).enabled);
    assert!(matches!(m.path_line(&node), PathLine::Paths { .. }));
}

#[test]
fn create_minted_kept_on_node_change() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    mint(&mut m, &mut node, &sc, &api);
    let card = m.minted().unwrap().clone();
    let bytes = m.save_text().unwrap();
    // Row R13 to a fake Balance read.
    balance_read_fails(&mut node, &sc, Failure::CookieChanged);
    assert_eq!(m.minted(), Some(&card));
    assert_eq!(m.save_text().unwrap(), bytes);
    assert!(!m.mint_gate(&node).enabled, "Mint waits");
    assert_eq!(
        m.mint_gate(&node).reason.as_deref(),
        Some(waits("Node not reachable").as_str())
    );
    // A Connect (row E25) giving Synced: the same card.
    let sc2 = ScriptedCore::new().synced_but(
        NOW,
        Method::GetBlockchainInfo,
        tip_reply(100, TIP_TIME as u64),
    );
    connect(&mut node, &sc2);
    assert_eq!(m.minted(), Some(&card));
    assert_eq!(m.save_text().unwrap(), bytes);
    assert!(m.step_open(5));
    assert!(m.mint_gate(&node).enabled);
}

// ---- step 5 -----------------------------------------------------------------

/// The example minted, with its stdout.
fn minted_example() -> (CreateModel, Vec<String>) {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    mint(&mut m, &mut node, &sc, &api);
    let stdout: Vec<String> = m
        .minted()
        .unwrap()
        .panel
        .lines()
        .iter()
        .map(|l| l.text.clone())
        .collect();
    (m, stdout)
}

#[test]
fn create_step5_kits() {
    let (m, out) = minted_example();
    let first = out.iter().position(|l| l.starts_with("kit ")).unwrap();
    let end = out.iter().position(|l| l == "closing checklist:").unwrap();
    let s = m.step5().unwrap();
    // Walk-2 PR 3 [D24-E28]: every kit line is in a card's notes or among
    // mr's other plate lines.
    for l in &out[first..end] {
        if l.starts_with("kit ") || l.starts_with("  ") {
            assert!(
                s.cards.iter().any(|c| c.notes.contains(l)) || s.other_lines.contains(l),
                "{l}"
            );
        }
    }
    assert_eq!(s.cards[0].notes[0], "kit creator (creator):");
}

#[test]
fn create_step5_closing_checklist() {
    let (m, out) = minted_example();
    let at = out.iter().position(|l| l == "closing checklist:").unwrap();
    let s = m.step5().unwrap();
    assert_eq!(s.checklist[0], "closing checklist:");
    assert!(s.checklist.len() > 1);
    assert!(s.checklist[1..].iter().all(|l| l.starts_with("  ")));
    assert_eq!(s.checklist, out[at..at + s.checklist.len()]);
    // It ends at the first line that is not indented.
    if let Some(next) = out.get(at + s.checklist.len()) {
        assert!(!next.starts_with(' '), "{next}");
    }
}

#[test]
fn create_step5_mk_encode_note() {
    let (m, _) = minted_example();
    let s = m.step5().unwrap();
    assert_eq!(
        s.mk_note,
        "Make each mk1 plate's strings with the `mk encode` command shown, on the offline \
         computer."
    );
    assert!(s.cards.iter().any(|c| {
        c.notes
            .iter()
            .any(|l| l.starts_with("kit mk1 plate for seat @0: `mk encode "))
    }));
}

// ---- gating -------------------------------------------------------------------

// ---- step 5's model (walk-2 PR 3, D24-E28) --------------------------------------

/// Ben's printed `seat key:` line of a minted model, and the Restore inputs of that wallet.
struct SeatKeyKit {
    line: String,
    card: Vec<String>,
    digest: String,
    plate: String,
    checks: Vec<String>,
}

fn seat_key_kit(m: &CreateModel) -> SeatKeyKit {
    let s = m.step5().expect("step 5");
    let ben = &s.cards[1];
    let line = ben
        .notes
        .iter()
        .find(|l| l.trim_start().starts_with("seat key:"))
        .expect("Ben's seat key line")
        .clone();
    let source = m.finish_source().unwrap();
    let held = create::finish::held_inputs(&source).unwrap();
    SeatKeyKit {
        line,
        card: held.card.clone(),
        digest: held.digest.clone(),
        plate: held.plates[0].clone(),
        checks: create::finish::seat_checks(&ben.notes, &source.set_id),
    }
}

/// Feed `restore` the kit's card, digest, its seat-@0 plate and checks, with `key` as the
/// seat-@1 entry; run Check; return the entry's refusal and the step 5 state.
fn run_seat_key_check(
    kit: &SeatKeyKit,
    card: &[String],
    key: &str,
) -> (Option<String>, refugium_view::restore::Step5State) {
    let mut restore = refugium_view::restore::RestoreModel::new();
    restore.edit_card(&card.join("\n"));
    restore.edit_digest(&kit.digest);
    let i = restore.add_plate();
    restore.edit_plate(i, &kit.plate);
    let k = restore.add_plate();
    restore.edit_plate(k, key);
    let refusal = restore.plate_refusal(k);
    for check in &kit.checks {
        let i = restore.add_seat_check();
        restore.edit_seat_check(i, check);
    }
    let (mut node, mut core) = connected(TIP_HEIGHT.into());
    core.reply(
        Method::GetBlockchainInfo,
        tip_reply(TIP_HEIGHT.into(), TIP_TIME.into()),
    );
    let _ = big(|| {
        restore.check(
            &mut node,
            &mut core,
            &CLOCK,
            &refugium_view::restore::RealApi,
        )
    });
    (refusal, restore.step5(&node).state)
}

fn minted_no_fp() -> CreateModel {
    let (mut node, sc) = connected(100);
    let api = Recorder {
        no_fingerprints: true,
        ..Recorder::default()
    };
    let mut m = example();
    mint(&mut m, &mut node, &sc, &api);
    m
}

/// Codex s2 I-2: a printed `seat key:` line without its fingerprint is completed only from the
/// card it belongs to. A card made with `--no-fingerprints` prints such lines; a card that
/// carries fingerprints does not key this seat, so there the cut line is refused.
#[test]
fn seat_key_line_without_fingerprint_is_completed_from_its_own_card() {
    use refugium_view::restore::Step5State;
    let plain = seat_key_kit(&minted_example().0);
    let no_fp = seat_key_kit(&minted_no_fp());
    assert!(
        !no_fp.line.contains("fingerprint"),
        "a `--no-fingerprints` card prints the line without one: {}",
        no_fp.line
    );
    assert_eq!(
        run_seat_key_check(&no_fp, &no_fp.card, &no_fp.line),
        (None, Step5State::Checked),
        "the line is completed from its own card"
    );
    let cut = plain.line.split(", fingerprint").next().unwrap();
    let (refusal, state) = run_seat_key_check(&plain, &plain.card, cut);
    assert_eq!(refusal, None, "the entry itself reads");
    assert!(
        matches!(state, Step5State::VerifyRefused(_)),
        "a cut line is not completed on a card that carries fingerprints: {state:?}"
    );
}

/// Codex s2 I-2: a well formed seat key line that is another wallet's key at the seat, a line
/// for a seat the card lacks, or a line written for another network does not check as this
/// wallet's (the minted example has no second wallet with other keys, so "another wallet" is
/// a key the card does not hold).
#[test]
fn seat_key_line_of_another_wallet_seat_or_network_does_not_check() {
    use refugium_view::restore::Step5State;
    let own = seat_key_kit(&minted_example().0);
    assert_eq!(
        run_seat_key_check(&own, &own.card, &own.line),
        (None, Step5State::Checked),
        "its own line checks"
    );
    // Another wallet's key at this seat: the line is well formed, its key is not the card's.
    let other_key = REC0.split(']').nth(1).unwrap();
    let own_key = own
        .line
        .split("xpub ")
        .nth(1)
        .unwrap()
        .split(',')
        .next()
        .unwrap();
    assert_ne!(other_key, own_key);
    let (refusal, state) =
        run_seat_key_check(&own, &own.card, &own.line.replace(own_key, other_key));
    assert_eq!(refusal, None, "the entry itself reads");
    assert_ne!(state, Step5State::Checked, "another wallet's key");
    // The line for seat @2, which this card lacks, with its path moved to match.
    let seat2 = own
        .line
        .replace("seat @1", "seat @2")
        .replace("/1'/1'", "/1'/2'");
    let (_, state) = run_seat_key_check(&own, &own.card, &seat2);
    assert_ne!(state, Step5State::Checked, "a seat the card lacks");
    // The same key written for the main network.
    let xpub = own
        .line
        .split("xpub ")
        .nth(1)
        .unwrap()
        .split(',')
        .next()
        .unwrap();
    let mut key: bitcoin::bip32::Xpub = xpub.parse().unwrap();
    key.network = bitcoin::NetworkKind::Main;
    let main = own.line.replace(xpub, &key.to_string());
    assert!(main.contains("xpub xpub"), "{main}");
    let (_, state) = run_seat_key_check(&own, &own.card, &main);
    assert_ne!(state, Step5State::Checked, "another network");
}

/// Codex s2 I-2: a seat key line that does not read is refused at entry (and so no Check runs),
/// whatever the fault: a changed xpub, a cut line, a seat that does not match its path.
#[test]
fn seat_key_line_that_does_not_read_is_refused() {
    use refugium_view::restore::Step5State;
    let own = seat_key_kit(&minted_example().0);
    let xpub = own
        .line
        .split("xpub ")
        .nth(1)
        .unwrap()
        .split(',')
        .next()
        .unwrap();
    let bad_xpub = own.line.replace(&xpub[xpub.len() - 3..], "abc");
    let cut_off = own.line.split(", xpub").next().unwrap().to_owned();
    let wrong_seat = own.line.replace("seat @1", "seat @2");
    for (what, line) in [
        ("a changed xpub", bad_xpub),
        ("a line cut before its xpub", cut_off),
        ("a seat that does not match its path", wrong_seat),
    ] {
        let (refusal, state) = run_seat_key_check(&own, &own.card, &line);
        assert!(refusal.is_some(), "{what} is refused at entry");
        assert_eq!(state, Step5State::WaitsForCheck, "{what}: no Check ran");
    }
}

#[test]
fn step5_read_kits_rules() {
    use create::kits::{KitContext, read};
    let ctx = KitContext {
        titles: vec![
            ("creator".to_owned(), "Ann".to_owned()),
            ("heir1".to_owned(), "Ben".to_owned()),
        ],
        seat_names: vec!["Owner".to_owned(), "Heir".to_owned()],
        seat_letters: vec![Some('B'), Some('P')],
    };
    let lines = |v: &[&str]| v.iter().map(|l| (*l).to_owned()).collect::<Vec<String>>();
    // A kit whose token is no row's: a plain "Kit" card.
    let k = read(
        &lines(&[
            "kit cosigner9 (co-signer):",
            "  ms1 plates: seed C",
            "  mk1 plates: none",
            "kit cosigner9, ms1 plate of seed C: engrave letter C as a plain label next to this \
             ms1 plate",
            "1 kit mk1 plate + 0 extra plates",
        ]),
        &ctx,
    );
    assert_eq!(k.cards.len(), 1);
    let c = &k.cards[0];
    assert!(c.plain);
    assert_eq!(c.title, "Kit");
    assert!(c.tiles.is_empty());
    assert_eq!(c.spoken, "", "D24-E34 (4): a plain card has no description");
    assert_eq!(
        c.notes,
        lines(&[
            "kit cosigner9 (co-signer):",
            "  ms1 plates: seed C",
            "  mk1 plates: none",
            "kit cosigner9, ms1 plate of seed C: engrave letter C as a plain label next to this \
             ms1 plate",
        ])
    );
    assert_eq!(k.total, None, "no total with a plain card");
    // No `ms1 plates:` line: plain.
    let k = read(
        &lines(&[
            "kit creator (creator):",
            "  mk1 plates: none",
            "1 kit mk1 plate + 0 extra plates",
        ]),
        &ctx,
    );
    assert!(k.cards[0].plain);
    // No "<k> kit mk1 plates + <e> extra plates" line: no total.
    let k = read(
        &lines(&[
            "kit creator (creator):",
            "  ms1 plates: seed B",
            "  mk1 plates: seat @1",
        ]),
        &ctx,
    );
    assert!(!k.cards[0].plain);
    assert_eq!(k.total, None);
    // The total adds <e>; later lines by token, by `kit <token>: ` and by
    // the kits a mk1 line names.
    let k = read(
        &lines(&[
            "kit creator (creator):",
            "  ms1 plates: seed B",
            "  mk1 plates: seat @1",
            "1 kit mk1 plate + 1 extra plate",
            "kit creator: keep this",
            "kit mk1 plate for seat @0: `mk encode …` (kits creator, heir1: one plate each)",
            "the policy has 2 keys",
        ]),
        &ctx,
    );
    assert_eq!(k.total.as_deref(), Some("Plates to engrave: 4"));
    let notes = &k.cards[0].notes;
    assert!(
        notes.contains(&"kit creator: keep this".to_owned()),
        "{notes:?}"
    );
    assert!(
        notes.contains(
            &"kit mk1 plate for seat @0: `mk encode …` (kits creator, heir1: one plate each)"
                .to_owned()
        ),
        "{notes:?}"
    );
    assert_eq!(
        k.other_lines,
        lines(&["1 kit mk1 plate + 1 extra plate", "the policy has 2 keys"])
    );
}

#[test]
fn create_pr3_texts_are_the_specs() {
    let spec = spec_folded();
    // §4.1.1 "\"Show details\"": step 5's disclosures "read \"Hide\" in place
    // of \"Show\" while open", so a "Hide …" label not quoted in the spec is
    // found as its "Show …" text.
    // Each text is found whole, between its quotes (or backticks), so a text
    // one character short of the spec's is not found inside it.
    let quoted = |t: &str| {
        let n = t
            .split(char::is_whitespace)
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let n = if t.ends_with(char::is_whitespace) {
            format!("{n} ")
        } else {
            n
        };
        spec.contains(&format!("\"{n}\"")) || spec.contains(&format!("`{n}`"))
    };
    let found = |t: &str| {
        quoted(t)
            || t.strip_prefix("Hide ")
                .is_some_and(|rest| quoted(&format!("Show {rest}")))
    };
    let missing: Vec<String> = create::WALK2_PR3_SPEC
        .iter()
        .filter(|(_, t)| t.trim().is_empty() || !found(t))
        .map(|(at, t)| format!("{at}: {t:?}"))
        .collect();
    assert!(
        missing.is_empty(),
        "not in the spec:\n{}",
        missing.join("\n")
    );
    // Every text constant plan "Names" lists for texts.rs.
    let names = [
        "SHOW_DETAILS",
        "HIDE_DETAILS",
        "STEP1_DETAILS_LINE",
        "HEIR1_WAIT_SENTENCE",
        "PATH_SEE_DETAILS",
        "SUMMARY_TITLE",
        "SUMMARY_HEADERS",
        "KEY_NOT_YET",
        "KEY_MK1",
        "KEY_ENTERED",
        "HEIR_SEALED",
        "HEIR_OPEN",
        "HEIR_EXECUTOR",
        "HEIR_NO_MODE",
        "SUMMARY_COPY_SPOKEN",
        "MINT_REFUSED",
        "LEAD_WRONG_PATH",
        "LEAD_ONE_SEED_TWO_LETTERS",
        "LEAD_TWO_SEEDS_ONE_LETTER",
        "LEAD_SAME_SEED",
        "LEAD_UNUSED_LETTER",
        "CORRECT_AT_STEP",
        "MINTED_HEADLINE",
        "SET_LINE",
        "WHO_CAN_SPEND",
        "TODO_TITLE",
        "TODO_SAVE",
        "TODO_SEAT",
        "TODO_SPOKEN",
        "KEEP_COPY_TITLE",
        "KEEP_COPY_TEXT",
        "SAVED_TO",
        "PLACEHOLDER_INTRO",
        "PLACEHOLDER_LINES",
        "PLATES_TO_ENGRAVE",
        "KIT_TITLE",
        "KIT_PLAIN_TITLE",
        "KIT_ROLE_LINE",
        "SEALED_TAG",
        "NO_CARD_LINE",
        "SHOW_KIT_NOTES",
        "HIDE_KIT_NOTES",
        "CHECKLIST_SENTENCE",
        "SHOW_CHECKLIST",
        "HIDE_CHECKLIST",
        "SHOW_OTHER_LINES",
        "HIDE_OTHER_LINES",
        "TILE_KINDS",
        "CARD_MARK",
        "SAVE_DEFAULT_NAME",
    ];
    let named = |n: &str| {
        create::WALK2_PR3_SPEC.iter().any(|(at, _)| {
            let last = at.rsplit(' ').next().unwrap_or_default();
            last == n || last.starts_with(&format!("{n}["))
        })
    };
    let absent: Vec<&str> = names.into_iter().filter(|n| !named(n)).collect();
    assert!(absent.is_empty(), "not in WALK2_PR3_SPEC: {absent:?}");
    // D24-E34 (1), (2): the sentence without the spec's cross-reference,
    // the mark a shipped face draws.
    assert!(!create::HEIR1_WAIT_SENTENCE.contains("§5.4"));
    assert_eq!(create::CARD_MARK, "\u{25CA}");
}

// ---- D23-3 STOPs, decided (`design/agent-reports/gui-d23-3-stops-decided.md`) ----

const KEYS_LEGEND: &str = "`--keys` is the Key record field of each seat at step 3.";

/// STOP 3 (PROVISIONAL, option A): "This Mint was refused" goes when the next
/// Mint job starts, and when the card clears.
#[test]
fn stop_3_refused_panel_goes() {
    let api = Recorder::default();
    let refused = || {
        let (mut node, sc) = connected(100);
        let mut m = example();
        mint(&mut m, &mut node, &sc, &api);
        api.fake(Fake::Refused("create refused (constructed)"));
        mint(&mut m, &mut node, &sc, &api);
        assert!(m.refused().is_some());
        assert!(m.minted().is_some());
        (m, node, sc)
    };
    // (a) Gone once the next Mint job has started, before it ends.
    let (mut m, mut node, sc) = refused();
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(TIP.blocks, TIP.mediantime),
    );
    let call = m.begin_mint(&mut node).unwrap();
    assert!(m.refused().is_none(), "(a) gone at the job's start");
    assert!(m.minted().is_some(), "(a) the card stays");
    let mut core = sc.clone();
    let done = big(|| create::run_mint(call, &mut core, &CLOCK, &api));
    m.finish_mint(&mut node, done);
    assert!(m.refused().is_none(), "(a)");
    assert_eq!(m.minted().unwrap().set_id, "881b843e8775d317", "(a)");
    // (b) A next Mint that ends by row R14: its text only, the card kept.
    let (mut m, mut node, sc) = refused();
    mint_failing(
        &mut m,
        &mut node,
        &sc,
        &api,
        Ok(chain_info("signet", 10, 20, NOW, TIP_TIME as u64)),
    );
    assert_eq!(m.job_text(), Some(SYNCING_10_OF_20), "(b)");
    assert!(m.refused().is_none(), "(b)");
    assert!(m.minted().is_some(), "(b) the card stays");
    // (c) A change to steps 1 to 3 clears the card and the panel.
    let (mut m, _node, _sc) = refused();
    m.edit_key(1, REC0);
    assert!(m.minted().is_none(), "(c)");
    assert!(m.refused().is_none(), "(c)");
}

/// STOP 5 (BOUND, option A): §4.1.1's legend rule; the wrong-path refusal's
/// panel names no `--keys` (mr at the pin), so no `--keys` line; step 3's
/// path line names it and has it.
#[test]
fn stop_5_wrong_path_refusal_no_keys_legend() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = owner_heir();
    open_step3(&mut m, &node, &api);
    match m.path_line(&node) {
        PathLine::Paths { legend, .. } => assert_eq!(legend, [KEYS_LEGEND]),
        other => panic!("{other:?}"),
    }
    m.edit_key(0, REC1.trim_start_matches("@1="));
    m.edit_key(1, REC1);
    mint(&mut m, &mut node, &sc, &api);
    let s = m.mint_shown().unwrap();
    assert_eq!(s.state(), CallState::Refused);
    assert!(s.lead()[0].starts_with("mr: seat @0: "), "{:?}", s.lead());
    let lines: Vec<&str> = s.panel().lines().iter().map(|l| l.text.as_str()).collect();
    assert!(
        lines.iter().all(|l| !l.contains("--keys")),
        "mr's panel names --keys: {lines:?}"
    );
    assert!(
        !s.panel()
            .legend(LegendContext::Create)
            .contains(&KEYS_LEGEND),
        "a --keys legend line for a panel that names no --keys"
    );
}

/// STOP 7 (7a BOUND, 7b-d PROVISIONAL): the save dialog's texts, and a write
/// that fails: its text, nothing counted as saved.
#[test]
fn stop_7_save_dialog_texts() {
    assert_eq!(create::SAVE_FIELD_LABEL, "Save to");
    assert_eq!(create::SAVE_BUTTON, "Save");
    assert_eq!(create::GO_BACK, "Go back");
    assert_eq!(create::REPLACE_LABEL, "Replace");
    assert_eq!(
        create::replace_question("/home/h/kit-notes.txt"),
        "A file already exists at /home/h/kit-notes.txt. Replace it?"
    );
    let home = scratch("stop7");
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    mint(&mut m, &mut node, &sc, &api);
    let path = home.join("missing").join("kit-notes.txt");
    let os = std::fs::write(&path, b"").unwrap_err().to_string();
    assert_eq!(
        m.save(&path, false),
        SaveResult::Failed(format!(
            "Refugium Wallet could not write {}: {os}.",
            path.display()
        ))
    );
    assert!(!path.exists());
    assert!(m.needs_close_question(), "a failed write is not a save");
}

/// STOP 8 (PROVISIONAL, option C): while a Mint job runs, steps 1 to 3's
/// inputs are disabled with Mint's line; while another job runs they are
/// not.
#[test]
fn stop_8_inputs_gate_during_mint() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    assert!(m.inputs_gate(&node).enabled);
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(TIP.blocks, TIP.mediantime),
    );
    let call = m.begin_mint(&mut node).unwrap();
    let g = m.inputs_gate(&node);
    assert!(!g.enabled, "inputs enabled during a Mint");
    assert_eq!(g.reason.as_deref(), Some(MINT_LINE));
    let mut core = sc.clone();
    let done = big(|| create::run_mint(call, &mut core, &CLOCK, &api));
    m.finish_mint(&mut node, done);
    assert!(m.inputs_gate(&node).enabled, "after the Mint");
    assert_eq!(m.minted().unwrap().set_id, "881b843e8775d317");
    // Another job: Create's inputs stay enabled.
    let run = node.begin_job(JobKind::Run).unwrap();
    let g = m.inputs_gate(&node);
    assert!(g.enabled, "inputs disabled during a Run");
    assert_eq!(g.reason, None);
    node.abandon(run);
}

// ---- Preset multi-role, G3: the rows (PM-1, PM-2) ---------------------------

/// The spec's Example (PM-0): `2of3-heir`, Alice Creator B, Bob Co-signer M
/// and Heir G, Carol Co-signer F, seats B, M, F, G.
fn pm_example() -> (CreateModel, RowId, RowId, RowId) {
    let mut m = CreateModel::new();
    assert!(m.choose_preset_bare("2of3-heir"));
    let alice = m.participants()[0];
    m.set_name(alice, "Alice");
    m.toggle_kit_letter(alice, Role::Creator, 'B');
    let bob = m.add_participant();
    m.set_name(bob, "Bob");
    assert!(m.tick_row_role(bob, Role::Cosigner, true));
    assert!(m.tick_row_role(bob, Role::Heir, true));
    m.toggle_kit_letter(bob, Role::Cosigner, 'M');
    m.toggle_kit_letter(bob, Role::Heir, 'G');
    let carol = m.add_participant();
    m.set_name(carol, "Carol");
    assert!(m.tick_row_role(carol, Role::Cosigner, true));
    m.toggle_kit_letter(carol, Role::Cosigner, 'F');
    for (seat, l) in ['B', 'M', 'F', 'G'].into_iter().enumerate() {
        assert!(m.choose_seat_seed(seat, l));
    }
    (m, alice, bob, carol)
}

#[test]
fn pm_roles_checkboxes() {
    let (mut m, alice, bob, carol) = pm_example();
    // Sets stand in the order Creator, Co-signer, Heir, whatever the tick order.
    let dave = m.add_participant();
    assert!(m.tick_row_role(dave, Role::Heir, true));
    assert!(m.tick_row_role(dave, Role::Cosigner, true));
    assert_eq!(m.roles(dave), [Role::Cosigner, Role::Heir]);
    assert_eq!(m.roles(bob), [Role::Cosigner, Role::Heir]);
    assert_eq!(m.roles(alice), [Role::Creator]);
    // One set: "Seeds this person keeps"; two: PT-3 for the set's role.
    assert_eq!(m.set_label(alice, Role::Creator), "Seeds this person keeps");
    assert_eq!(
        m.set_label(bob, Role::Cosigner),
        "Seeds this person keeps as Co-signer"
    );
    assert_eq!(
        m.set_label(bob, Role::Heir),
        "Seeds this person keeps as Heir"
    );
    // Executor has no set, and a row with one set and Executor labels it plainly.
    assert!(m.tick_row_role(carol, Role::Helper, true));
    assert_eq!(m.roles(carol), [Role::Cosigner, Role::Helper]);
    assert_eq!(
        m.set_label(carol, Role::Cosigner),
        "Seeds this person keeps"
    );
    assert!(m.kit_letters(carol, Role::Helper).is_empty());
    m.toggle_kit_letter(carol, Role::Helper, 'C');
    assert!(m.kit_letters(carol, Role::Helper).is_empty());
    assert_eq!(m.kit_letters(carol, Role::Cosigner), ['F']);
    assert_eq!(
        create::PEOPLE_INSTRUCTION,
        "Add each person who keeps a seed, starting with yourself. Tick their roles and type \
         their name."
    );
}

#[test]
fn pm_letter_one_set_per_row() {
    let (mut m, _alice, bob, carol) = pm_example();
    assert_eq!(
        m.letter_disabled_reason(bob, Role::Heir, 'M').as_deref(),
        Some("Seed M is already in Bob's kit (Co-signer): each role keeps its own seed.")
    );
    assert_eq!(
        m.letter_disabled_reason(bob, Role::Cosigner, 'G')
            .as_deref(),
        Some("Seed G is already in Bob's kit (Heir): each role keeps its own seed.")
    );
    assert_eq!(m.letter_disabled_reason(bob, Role::Cosigner, 'M'), None);
    assert_eq!(m.letter_disabled_reason(bob, Role::Heir, 'N'), None);
    // A disabled tick is ignored.
    m.toggle_kit_letter(bob, Role::Heir, 'M');
    assert_eq!(m.kit_letters(bob, Role::Heir), ['G']);
    // The hint lines stand in letter order under the set that cannot tick them.
    for l in ['A', 'C', 'P'] {
        m.toggle_kit_letter(bob, Role::Cosigner, l);
    }
    let n = m.row_notices(bob);
    let heir = n.sets.iter().find(|s| s.role == Role::Heir).expect("set");
    assert_eq!(
        heir.hints,
        [
            "Seed A is already in Bob's kit (Co-signer): each role keeps its own seed.",
            "Seed C is already in Bob's kit (Co-signer): each role keeps its own seed.",
            "Seed M is already in Bob's kit (Co-signer): each role keeps its own seed.",
            "Seed P is already in Bob's kit (Co-signer): each role keeps its own seed."
        ]
    );
    let cos = n
        .sets
        .iter()
        .find(|s| s.role == Role::Cosigner)
        .expect("set");
    assert_eq!(
        cos.hints,
        ["Seed G is already in Bob's kit (Heir): each role keeps its own seed."]
    );
    // A letter may sit in two rows' sets.
    m.toggle_kit_letter(carol, Role::Cosigner, 'M');
    assert_eq!(m.kit_letters(carol, Role::Cosigner), ['F', 'M']);
    assert_eq!(m.letter_disabled_reason(carol, Role::Cosigner, 'M'), None);
}

#[test]
fn pm_titles_tokens_numbers() {
    let (mut m, alice, bob, carol) = pm_example();
    m.set_name(bob, "");
    assert_eq!(m.row_title(bob), "Co-signer 1");
    assert_eq!(m.token(alice).as_deref(), Some("creator"));
    assert_eq!(m.token(bob).as_deref(), Some("cosigner1"));
    assert_eq!(m.token(carol).as_deref(), Some("cosigner2"));
    // Bob holds Heir 1, so a later Heir-only row is heir2.
    let dave = m.add_participant();
    assert_eq!(m.row_title(dave), "New participant");
    assert_eq!(m.token(dave), None);
    assert!(m.tick_row_role(dave, Role::Heir, true));
    assert_eq!(m.token(dave).as_deref(), Some("heir2"));
    assert_eq!(m.row_title(dave), "Heir 2");
    // Unticking Co-signer makes Bob heir1; no other row renumbers.
    assert!(m.tick_row_role(bob, Role::Cosigner, false));
    assert_eq!(m.token(bob).as_deref(), Some("heir1"));
    assert_eq!(m.row_title(bob), "Heir 1");
    assert_eq!(m.token(carol).as_deref(), Some("cosigner2"));
    // The freed Co-signer number is the lowest free one again.
    assert!(m.tick_row_role(bob, Role::Cosigner, true));
    assert_eq!(m.token(bob).as_deref(), Some("cosigner1"));
}

#[test]
fn pmp_heir_pills() {
    let (mut m, alice, bob, carol) = pm_example();
    assert!(m.tick_row_role(carol, Role::Helper, true));
    assert!(m.tick_row_role(bob, Role::Helper, true));
    assert_eq!(m.executors_for(bob), [carol]);
    assert_eq!(m.executors_for(carol), [bob]);
    assert_eq!(m.executors_for(alice), [bob, carol]);
    m.set_heir_card(bob, HeirCard::Executor(Some(carol)));
    // Unticking Executor removes the pill; the heir keeps the mode it named.
    assert!(m.tick_row_role(carol, Role::Helper, false));
    assert!(m.executors_for(bob).is_empty());
    assert_eq!(m.heir_card(bob), HeirCard::Executor(Some(carol)));
}

// ---- Preset multi-role, G4: the gate (PM-3, PM-4) ---------------------------

// ---- Preset multi-role, G5: the request, item 4 (PM-5, PM-6) ----------------

// ---- Preset multi-role, G6: kit titles and notes (PM-6) ---------------------

/// Survivor `toggle_kit_letter`'s guard (create/mod.rs): a letter outside A
/// to P, and a letter for a role the row does not tick, change nothing
/// (SPEC §PM-1: "Each set is a label and today's A to P ticks"; a row
/// holds one set per ticked seat-holding role).
#[test]
fn survivor_toggle_kit_letter_guard() {
    let (mut m, alice, _bob, _carol) = pm_example();
    m.toggle_kit_letter(alice, Role::Creator, 'Z');
    m.toggle_kit_letter(alice, Role::Creator, '1');
    assert_eq!(m.kit_letters(alice, Role::Creator), ['B']);
    // Alice does not tick Heir: the letter must not wait in a hidden set.
    m.toggle_kit_letter(alice, Role::Heir, 'G');
    assert!(m.tick_row_role(alice, Role::Heir, true));
    assert_eq!(m.kit_letters(alice, Role::Heir), Vec::<char>::new());
}

// Cross-feature review (save/load x Create export): a card text saved at
// `<open save file>.tmp` must survive the save file's next save.
#[test]
fn xf_card_text_at_save_tmp_survives_autosave() {
    use refugium_view::restore::scan_record::ConfigEnv;
    use refugium_view::saveload::file::{OsRandom, SaveServices, StdOps, SystemClock};
    use refugium_view::saveload::format::KdfParams;
    use refugium_view::saveload::model::{SaveDialog, SaveSession};
    use std::sync::Arc;
    let home = scratch("xf-tmp");
    let svc = SaveServices {
        clock: Arc::new(SystemClock),
        ops: Arc::new(StdOps),
        kdf: KdfParams::TEST,
        random: Arc::new(OsRandom),
        env: ConfigEnv::default(),
    };
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    // The first save, through the Save dialog: work.dat is the open file.
    let save = home.join("work.dat");
    let mut session = SaveSession::new();
    let mut d = SaveDialog::new(&svc);
    d.set_path(save.to_str().unwrap());
    let job = d.press_save(&svc, m.to_draft()).expect("a create job");
    assert!(d.finish(job.run(), &mut session));
    assert!(session.is_open());
    // Mint, then "Save as text file..." at work.dat.tmp: nothing is there, so no question.
    mint(&mut m, &mut node, &sc, &api);
    let card = home.join("work.dat.tmp");
    assert_eq!(m.save(&card, false), SaveResult::Saved);
    assert!(!m.needs_close_question(), "the card counts as saved");
    // The next save of the open file (autosave or header Save).
    let job = session.begin_save(m.to_draft()).expect("a save job");
    session.finish_save(job.run());
    assert!(
        card.exists(),
        "the card text the holder saved at {} was removed by the save file's save",
        card.display()
    );
}

/// The closing checklist's verify line glosses `SEEDS_YOU_HOLD` (mr-codec
/// from 3815bb4e; the pin 32dab049 does not; the wording after SEEDS_YOU_HOLD is mr's as of mr#248,
/// pin e1ac3d9c, accepted by the coordinator ruling of 2026-11-30), and the Create screen, the
/// Minted panel and "Save as text file" show that one line alike.
#[test]
fn step5_verify_line_glosses_seeds_you_hold() {
    let (m, out) = minted_example();
    let s = m.step5().expect("step 5");
    let line = &s.checklist[1];
    assert!(
        line.starts_with(
            "  - this set is unrecoverable until this card is engraved and `mr verify "
        ) && line.contains(
            ", SEEDS_YOU_HOLD every seed your role lists, one seed per line \
                 (a seed with a passphrase adds `--passphrase-stdin N`, N its position among the seeds typed, \
                 and its passphrase on the line after the empty line that ends the seeds), \
                 and KEY_1, KEY_2 and so on the record or plate of each seat, one quoted value each"
        ),
        "the checklist's first line: {line}"
    );
    assert!(out.iter().any(|l| l == line), "mr's stdout");
    assert!(
        m.save_text().unwrap().contains(&format!("{line}\n")),
        "the saved file"
    );
}

// ---- H-14: the Mint button reads Minted until a change needs a new mint -------------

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

// ---- RW-1 group B ------------------------------------------------------------------------

/// Pw13 (3.1): the nine-step Template rail is gone: a new Create has the one rail of the
/// Shape (ten steps today; the six-step rail is RW-2), and no entry but Build my own exists.
#[test]
fn rv_template_rail_removed() {
    use refugium_view::create::Entry;
    let mut m = CreateModel::new();
    assert_eq!(m.entry(), Entry::BuildMyOwn);
    assert_eq!(m.rail().len(), 10);
    assert_eq!(m.kicker(3), "CREATE A REFUGIUM · STEP 3 OF 10");
    assert_eq!(m.kicker_spoken(3), "Step 3 of 10");
    m.start_toggle_preset("owner-heir").unwrap();
    assert_eq!(
        m.rail().len(),
        10,
        "a preset card does not switch to a Template rail"
    );
    assert_eq!(m.entry(), Entry::BuildMyOwn);
}

// restored imports (RW-1 port)
use refugium_node::fake::Event;
/// The plane asks "Other Refugium cards" only while a seed is Brought (DS-14): bring the first
/// seed, then paste the records again (the change clears them) through the typed-record seam,
/// which is then lifted so the question shows. Later edits of a key field are refused.
fn ask_other_cards(m: &mut CreateModel) {
    let vals = m.keys_values();
    let seed = m.build_seeds()[0];
    m.set_seed_make(seed, refugium_view::create::menu::seeds::Make::Existing);
    m.type_keys_by_hand();
    for (i, v) in vals.iter().enumerate() {
        m.edit_key(i, v);
    }
    m.keys_by_sitting();
}

/// `edit_key` through the typed-record seam, then back to the sitting rules (keeps the
/// other-cards question shown after `ask_other_cards`).
fn edit_typed(m: &mut CreateModel, seat: usize, text: &str) {
    m.type_keys_by_hand();
    m.edit_key(seat, text);
    m.keys_by_sitting();
}

use refugium_view::create::Consent;
use refugium_view::create::SlotTable;
use refugium_view::mr_panel::Shown;

// ---- restored from 12e93ea5 (RW-1 port) ----

/// The `--same-seed` fixture's keys (plan D23-3): bacon at seats @0 and @1,
/// flag at @2, zebra at @3. Each derived as mnemonic-refugium 922027fe's
/// `crates/mr-cli/tests/m15_offline.rs` `record` does: the word's 24-word
/// seed, no passphrase, `xpub_at(m/270028'/1'/<p>')` on Signet,
/// `@<j>=[<fp>/270028h/1h/<p>h]<tpub>`.
const SS1: &str = "@1=[9a6a2580/270028h/1h/1h]tpubDCCa6we38HRkbQDvVVhC9dmXUnkV1W2NUrLw6otfULi1m1QmtPrrTDQbqUhLXc1DPBWZB8tzUJ6CeSCchtkvMNSnc2RrYBKrXCRmxVSTmkn";

const SS2: &str = "@2=[8c7e2500/270028h/1h/2h]tpubDCMDpeEUw9snGqp9eGbtRkCX88y2TYPJRJsRusqSMPMpA2HBWqZSXL1QUJVi8C5ifeNPTid625WdoHXcUnsfY7P31t8SA7eUkRQydUaNdAG";

const SS3: &str = "@3=[5d388376/270028h/1h/3h]tpubDCNt3mHoq5qgbtSseWrgu9NZQugzxD6ptgjnvxQBhuMuE9RwxYurwnNPVeSKgR7ua28eH1cm2XmcmFff9QCtsKKHwBGJBdzk5zenfY52vaK";

/// mr's first tip warning at a Mint under `TIP_100` (height 100, time
/// 1,622,505,600), after its `warning: ` (mr-codec d954848b).
const TIP_100_W1: &str = "tip height 100 and time 1,622,505,600 disagree by 272 days with this \
release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days";

/// mr's second tip warning at `TIP_100`, after its `warning: `.
const TIP_100_W2: &str = "this release's anchor is 273 days old at this tip, which does not explain \
a gap of 272 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's \
`bitcoin-cli getblockchaininfo`) or `--accept-tip`";

/// mr's first `--same-seed` warning line at a Mint under its consent.
const SS1_LINE: &str = "warning: seats @0 and @1 hold one seed (equal master fingerprints) inside \
one `thresh`: one seed then supplies several of the signatures the path requires, so the quorum \
is weaker than it looks";

/// mr's second `--same-seed` warning line.
const SS2_LINE: &str = "warning: seats @0 and @1 hold one seed (equal master fingerprints), which \
alone meets the quorum 2 of @0, @1, @2: whoever holds that seed spends there with no other signer";

/// UI §8.3's example card.
const EXAMPLE_CARD: &str =
    "mr1q2qyyter2scsqzyh40veqyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc4ak6ajhw4pfxl";

const SAME_SEED_LINE: &str = "mr: seats @0 and @1 hold one seed (equal master fingerprints) \
inside one `thresh`: one seed then supplies several of the signatures the path requires, so the \
quorum is weaker than it looks; pass `--same-seed` to accept";

/// The Core calls the script got after its Connect's (getnetworkinfo,
/// getblockchaininfo, listwallets).
fn calls_after_connect(sc: &ScriptedCore) -> Vec<Method> {
    sc.calls().into_iter().skip(3).collect()
}

/// The `--same-seed` fixture: `2of3-heir`, Advanced (`preset` none), a
/// creator (B), a co-signer (F) and an heir (P), seat map `B,B,F,P`, the
/// tick, bacon at @0 and @1, flag at @2, zebra at @3.
fn same_seed_fixture(preset: &str) -> CreateModel {
    let mut m = CreateModel::new();
    m.set_level(Level::Advanced);
    m.set_now(NOW);
    support::records_everywhere(&mut m);
    assert!(m.start_toggle_preset(preset).is_ok());
    for (id, name) in m.people().into_iter().zip(["Ann", "Cat", "Dan", "Ben"]) {
        m.set_person_name(id, name);
    }
    m.set_sibling_tick(true);
    for (seat, word) in ["bacon", "flag", "gas", "zebra"].into_iter().enumerate() {
        m.edit_key(seat, &menu_records::record(word, seat as u32));
    }
    m
}

/// Tick a consent (a Mint job) with a tip read that passes at `tip`.
fn tick_at(
    m: &mut CreateModel,
    c: Consent,
    node: &mut Node,
    sc: &ScriptedCore,
    api: &Recorder,
    tip: Tip,
) {
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(tip.blocks, tip.mediantime),
    );
    let mut core = sc.clone();
    big(|| m.tick_consent(c, node, &mut core, &CLOCK, api)).unwrap();
}

// ---- step 1 -----------------------------------------------------------------

#[test]
fn create_step1_guided_presets() {
    let m = CreateModel::new();
    assert_eq!(m.level(), Level::Guided);
    assert_eq!(
        m.offered_presets(),
        ["owner-heir", "2of3-heir", "3of5-2heirs"]
    );
    assert_eq!(m.offered_slot_tables(), [SlotTable::None]);
    // S4-1: the fourth card, after the three presets.
    let titles: Vec<String> = m
        .step1_cards(Dating::Unknown)
        .into_iter()
        .map(|c| c.title)
        .collect();
    assert_eq!(
        titles,
        [
            "Owner and heir",
            "2-of-3 and heir",
            "3-of-5 and two heirs",
            "Build my own"
        ]
    );
    let m = example();
    let r = m.mint_request(TIP);
    // The plane sends no template preset (RW-1): the refuges carry the shape.
    assert_eq!(r.template_preset, None);
    assert_eq!(r.preset, None);
}

#[test]
fn create_step1_advanced_choices() {
    let mut m = CreateModel::new();
    m.set_level(Level::Advanced);
    let mut offered = m.offered_presets();
    offered.sort_unstable();
    let mut want = vec![
        "owner-heir",
        "2of3-heir",
        "3of5-2heirs",
        "owner-heir-tr",
        "2of3-heir-tr",
        "3of5-2heirs-tr",
    ];
    want.sort_unstable();
    assert_eq!(offered, want);
    assert_eq!(
        m.offered_slot_tables(),
        [SlotTable::None, SlotTable::Classic]
    );
    // S4-1: the fourth card comes after the -tr forms.
    let cards = m.step1_cards(Dating::Unknown);
    assert_eq!(cards.len(), 7);
    assert_eq!(cards[6].title, "Build my own");
    assert_eq!(cards[5].title, "3-of-5 and two heirs (taproot)");
    // Each -tr form is a preset of its own, and `classic` reaches the request.
    for p in ["owner-heir-tr", "2of3-heir-tr", "3of5-2heirs-tr"] {
        let mut one = CreateModel::new();
        one.set_level(Level::Advanced);
        assert!(one.start_toggle_preset(p).is_ok(), "{p}");
        assert_eq!(one.preset(), Some(p));
    }
    let mut m = example();
    m.set_level(Level::Advanced);
    assert!(m.choose_slot_table(SlotTable::Classic));
    assert_eq!(m.slot_table(), SlotTable::Classic);
    // The plane sends no slot-table preset (RW-1); the table is the model's own state.
    assert_eq!(m.mint_request(TIP).preset, None);
    assert!(m.choose_slot_table(SlotTable::None));
    assert_eq!(m.slot_table(), SlotTable::None);
    // The plane sends no slot-table preset (RW-1); the table is the model's own state.
    assert_eq!(m.mint_request(TIP).preset, None);
}

#[test]
fn create_step1_advanced_to_guided() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    api.gate_same_seed();
    let mut m = same_seed_fixture("2of3-heir-tr");
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.minted().is_none());
    tick_at(&mut m, Consent::SameSeed, &mut node, &sc, &api, TIP);
    assert!(m.consent_ticked(Consent::SameSeed));
    assert!(m.minted().is_some(), "the tick minted");
    m.set_level(Level::Guided);
    // Q-1 (triage provisional): a -tr refuge already in the Shape stays; Guided shows only the
    // four cards without the taproot forms.
    let titles: Vec<String> = m
        .step1_cards(Dating::Unknown)
        .into_iter()
        .map(|c| c.title)
        .collect();
    assert_eq!(
        titles,
        [
            "Owner and heir",
            "2-of-3 and heir",
            "3-of-5 and two heirs",
            "Build my own"
        ]
    );
    // Advanced with `classic` to Guided: `preset` becomes none, a step 1
    // change (FOLLOWUPS gui-plan-d23-r3 tests M-5).
    let mut m = example();
    m.set_level(Level::Advanced);
    assert!(m.choose_slot_table(SlotTable::Classic));
    m.edit_key(0, REC0);
    m.edit_key(1, REC1);
    m.set_level(Level::Guided);
    assert_eq!(m.slot_table(), SlotTable::None);
    assert_eq!(m.slot_table(), SlotTable::None);
    // The plane sends no slot-table preset (RW-1); the table is the model's own state.
    assert_eq!(m.mint_request(TIP).preset, None);
    assert_eq!(m.key_field(0).cleared_text(), Some(CLEARED));
    assert_eq!(m.key_field(1).cleared_text(), Some(CLEARED));
}

/// A step 2 to build: each row's role (`None`: no role), name and letters,
/// then each seat's seed. The first row is the start row.
fn build(
    preset: &str,
    level: Level,
    rows: &[(Option<Role>, &str, &str)],
    seats: &[Option<char>],
) -> (CreateModel, Vec<RowId>) {
    let mut m = CreateModel::new();
    m.set_level(level);
    assert!(m.start_toggle_preset(preset).is_ok());
    let mut ids = Vec::new();
    for (i, (role, name, letters)) in rows.iter().enumerate() {
        let r = if i == 0 {
            m.people()[0]
        } else {
            m.add_person()
        };
        if let Some(role) = role {
            m.one_set_role(r, *role);
        }
        m.set_person_name(r, name);
        for l in letters.chars() {
            m.one_toggle(r, l);
        }
        ids.push(r);
    }
    for (seat, l) in seats.iter().enumerate() {
        if let Some(l) = l {
            assert!(m.choose_seat_seed(seat, *l), "seat {seat} {l}");
        }
    }
    (m, ids)
}

// ---- walk-2 PR 2, S2: steps 3 and 4's model, Mint's gate (D24-E24, D24-E25) ---

const HANDBACK_WAIT: &str = "Mint waits for the sitting's hand-back (step 4).";
const OTHER_CARDS_WAIT: &str = "The sitting waits for your answer about other cards (step 4).";

#[test]
fn step3_seat_blocks() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    open_step3(&mut m, &node, &api);
    let b = m.seat_blocks(&node);
    let lines: Vec<&str> = b.iter().map(|b| b.line.as_str()).collect();
    assert_eq!(
        lines,
        ["Ann's seed · seed B · Ann", "Ben's seed · seed C · Ben"]
    );
    let paths: Vec<Option<&str>> = b.iter().map(|b| b.path.as_deref()).collect();
    assert_eq!(paths, [Some("m/270028'/1'/0'"), Some("m/270028'/1'/1'")]);
    let spoken: Vec<&str> = b.iter().map(|b| b.key_spoken.as_str()).collect();
    assert_eq!(
        spoken,
        ["Key record for Ann's seed", "Key record for Ben's seed"]
    );
    // The node then Node not reachable: no path is kept from the result.
    balance_read_fails(&mut node, &sc, Failure::Http { status: 401 });
    assert!(m.seat_blocks(&node).iter().all(|b| b.path.is_none()));
    // Another result ("Correct what mr names"): no path.
    let (node, _sc) = connected(100);
    let mut m = example();
    api.fake(Fake::Refused("x"));
    open_step3(&mut m, &node, &api);
    assert!(matches!(m.path_line(&node), PathLine::Other { .. }));
    let b = m.seat_blocks(&node);
    assert_eq!(b.len(), 2);
    assert!(b.iter().all(|b| b.path.is_none()));
}

/// The `tip_note` flags of `lines`.
fn notes(lines: &[WarningLine]) -> Vec<bool> {
    lines.iter().map(|w| w.tip_note).collect()
}

/// `TIP_100_W1` and `TIP_100_W2` whole.
fn tip_100_lines() -> Vec<String> {
    vec![
        format!("warning: {TIP_100_W1}"),
        format!("warning: {TIP_100_W2}"),
    ]
}

/// The example's records swapped (row 1's refusal): seat 0 holds `REC1`
/// without its `@1=`, seat 1 `REC0` without its `@0=`.
fn swapped() -> CreateModel {
    let mut m = example();
    m.edit_key(0, REC1.trim_start_matches("@1="));
    m.edit_key(1, REC0.trim_start_matches("@0="));
    m
}

/// The time of every height-100 tip here: 2021-06-01, early enough that the
/// band's early edge of every path falls before 2046-01-01, so mr's
/// "paths that open in 2046 or later" refusal does not fire, while both tip
/// warnings still do.
const TIP_100_TIME: u64 = 1_622_505_600;

/// A tip of height 100 at `TIP_100_TIME`.
const TIP_100: Tip = Tip {
    blocks: 100,
    mediantime: TIP_100_TIME,
};

#[test]
fn create_refused_warnings_above_details() {
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    // (i) place 3: row 1's refusal at a tip of height 100.
    let mut m = swapped();
    mint_at(&mut m, &mut node, &sc, &api, TIP_100);
    let shown = m.mint_shown().expect("(i) refused");
    assert_eq!(shown.state(), CallState::Refused, "(i)");
    let lead = create::refusal::lead_of(&m, shown).expect("(i) a lead");
    assert!(
        lead.text.starts_with(
            "mr refused to mint this Refugium. Ann's seed, Ben's seed: the key record is not at the seat's path."
        ),
        "(i) {}",
        lead.text
    );
    assert_eq!(texts(&m.shown_warnings()), tip_100_lines(), "(i)");
    assert!(m.refused_warnings().is_empty(), "(iv) after (i)");
    // (iv) a step 1 change clears them with the result.
    assert!(m.start_toggle_preset("2of3-heir").is_ok());
    assert!(m.shown_warnings().is_empty(), "(iv) cleared by step 1");
    // (ii) at 324,700: none.
    let mut m = swapped();
    mint(&mut m, &mut node, &sc, &api);
    assert_eq!(m.mint_shown().map(Shown::state), Some(CallState::Refused));
    assert!(
        m.shown_warnings().is_empty(),
        "(ii) {:?}",
        m.shown_warnings()
    );
    assert!(m.refused_warnings().is_empty(), "(iv) after (ii)");
    // (iii) place 4: a code 2 result whose panel holds a warning line.
    let mut m = example();
    api.fake(Fake::Usage("usage (constructed)"));
    mint(&mut m, &mut node, &sc, &api);
    assert_eq!(m.mint_shown().map(Shown::state), Some(CallState::Usage));
    assert_eq!(
        texts(&m.shown_warnings()),
        ["warning: a constructed usage warning"],
        "(iii)"
    );
    assert!(m.refused_warnings().is_empty(), "(iv) after (iii)");
}

#[test]
fn create_tip_note_under_last_tip_warning() {
    const TWO: &[&str] = &[TIP_W1, TIP_W2];
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    // Place 1.
    let mut m = example();
    open_step3(&mut m, &node, &api);
    let PathLine::Paths {
        warnings, panel, ..
    } = m.path_line(&node)
    else {
        panic!("place 1: {:?}", m.path_line(&node))
    };
    assert_eq!(notes(&warnings), [false, true], "place 1");
    let place1_panel = panel;
    // Place 2.
    let mut m = example();
    api.fake(Fake::Warned {
        code: 1,
        failure: "create refused (constructed)",
        warnings: TWO,
    });
    open_step3(&mut m, &node, &api);
    let PathLine::Other { warnings, .. } = m.path_line(&node) else {
        panic!("place 2: {:?}", m.path_line(&node))
    };
    assert_eq!(notes(&warnings), [false, true], "place 2");
    // Place 3.
    let mut m = swapped();
    mint_at(&mut m, &mut node, &sc, &api, TIP_100);
    assert_eq!(notes(&m.shown_warnings()), [false, true], "place 3");
    // Place 4.
    let mut m = example();
    api.fake(Fake::Warned {
        code: 64,
        failure: "usage (constructed)",
        warnings: TWO,
    });
    mint(&mut m, &mut node, &sc, &api);
    assert_eq!(m.mint_shown().map(Shown::state), Some(CallState::Usage));
    assert_eq!(notes(&m.shown_warnings()), [false, true], "place 4");
    // Place 5.
    let mut m = example();
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.minted().is_some());
    api.fake(Fake::Warned {
        code: 1,
        failure: "create refused (constructed)",
        warnings: TWO,
    });
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.refused().is_some(), "place 5: This Mint was refused");
    assert!(m.minted().is_some(), "place 5: the card kept");
    assert_eq!(notes(&m.refused_warnings()), [false, true], "place 5");
    // Minted item 5.
    let mut m = example();
    mint_at(&mut m, &mut node, &sc, &api, TIP_100);
    let w = &m.minted().expect("Minted at 100").warnings;
    assert_eq!(texts(w), tip_100_lines(), "Minted item 5");
    assert_eq!(notes(w), [false, true], "Minted item 5");
    // The same-seed fixture minted under its consent at 100.
    let gated = Recorder::default();
    gated.gate_same_seed();
    let mut m = same_seed_fixture("2of3-heir");
    mint_at(&mut m, &mut node, &sc, &gated, TIP_100);
    tick_at(&mut m, Consent::SameSeed, &mut node, &sc, &gated, TIP_100);
    let w = &m.minted().expect("Minted under --same-seed").warnings;
    // The plane's mr gives no same-seed warnings (SH-1a: the refusal is faked), so the tip
    // warnings stand alone under the consent.
    assert_eq!(texts(w), tip_100_lines(), "same-seed Minted");
    assert_eq!(notes(w), [false, true], "same-seed Minted");
    // A warning line that is no tip warning: no note.
    let mut m = example();
    api.fake(Fake::Warned {
        code: 1,
        failure: "x",
        warnings: &["a constructed warning"],
    });
    open_step3(&mut m, &node, &api);
    let PathLine::Other { warnings, .. } = m.path_line(&node) else {
        panic!("{:?}", m.path_line(&node))
    };
    assert_eq!(notes(&warnings), [false], "no tip warning");
    // At 324,700 places 1 and 3 have no line, so no note.
    let (node2, _sc2) = connected(TIP.blocks);
    let mut m = example();
    open_step3(&mut m, &node2, &api);
    let PathLine::Paths { warnings, .. } = m.path_line(&node2) else {
        panic!("{:?}", m.path_line(&node2))
    };
    assert!(warnings.is_empty(), "place 1 at 324,700");
    let mut m = swapped();
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.shown_warnings().is_empty(), "place 3 at 324,700");
    // The note is in no panel.
    assert_eq!(
        create::TIP_NOTE,
        "In Refugium Wallet the tip comes from your Bitcoin Core node, not from `--height` or `--time`. If this warning is unexpected, let the node finish syncing and check that it is on the right network, then press Connect again."
    );
    assert!(
        place1_panel
            .lines()
            .iter()
            .all(|l| !l.text.contains(create::TIP_NOTE)),
        "the note is not in the panel"
    );
    assert!(
        !place1_panel.copy_all().contains(create::TIP_NOTE),
        "nor in its Copy all"
    );
}

#[test]
fn step3_other_cards_tick_no_change() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.open_step(5));
    let calls = api.calls().len();
    let keys = m.keys_values();
    for tick in [false, true] {
        m.set_sibling_tick(tick);
        assert!(m.minted().is_some(), "{tick}: the card kept");
        assert!(m.step_open(5), "{tick}");
        assert_eq!(m.keys_values(), keys, "{tick}");
        assert!(m.save_gate().enabled, "{tick}");
        assert_eq!(api.calls().len(), calls, "{tick}: no call");
    }
    // A Mint begun, the tick toggled twice while it runs: its result stands.
    let mut m = example();
    ask_other_cards(&mut m);
    m.set_sibling_tick(true);
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(TIP.blocks, TIP.mediantime),
    );
    let call = m.begin_mint(&mut node).unwrap();
    m.set_sibling_tick(false);
    m.set_sibling_tick(true);
    let mut core = sc.clone();
    let done = big(|| create::run_mint(call, &mut core, &CLOCK, &api));
    m.finish_mint(&mut node, done);
    assert_eq!(m.minted().unwrap().set_id, "881b843e8775d317");
}

#[test]
fn mint_gate_order() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    api.gate_same_seed();
    let reason = |m: &CreateModel, node: &Node| m.mint_gate(node).reason;
    let mut m = example();
    // A Mint job running: its line.
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(TIP.blocks, TIP.mediantime),
    );
    let call = m.begin_mint(&mut node).unwrap();
    ask_other_cards(&mut m);
    m.set_sibling_tick(false);
    assert_eq!(reason(&m, &node).as_deref(), Some(MINT_LINE));
    call.abandon(&mut node);
    sc.clear();
    // No job, the tick unticked.
    assert_eq!(reason(&m, &node).as_deref(), Some(OTHER_CARDS_WAIT));
    // Ticked, seat 1's key field empty.
    m.set_sibling_tick(true);
    edit_typed(&mut m, 1, "");
    assert_eq!(reason(&m, &node).as_deref(), Some(HANDBACK_WAIT));
    // All given.
    edit_typed(&mut m, 1, REC1);
    assert!(m.mint_gate(&node).enabled);
    assert_eq!(reason(&m, &node), None);
    // The tick unticked and a key missing: the other-cards text.
    ask_other_cards(&mut m);
    m.set_sibling_tick(false);
    edit_typed(&mut m, 1, "");
    assert_eq!(reason(&m, &node).as_deref(), Some(HANDBACK_WAIT));
    // A consent offer's gate is Mint's.
    let mut m = same_seed_fixture("2of3-heir");
    mint(&mut m, &mut node, &sc, &api);
    assert_eq!(m.mint_shown().unwrap().lead(), [SAME_SEED_LINE]);
    ask_other_cards(&mut m);
    m.set_sibling_tick(false);
    let offers = m.consent_offers(&node);
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].gate, m.mint_gate(&node));
    assert_eq!(offers[0].gate.reason.as_deref(), Some(OTHER_CARDS_WAIT));
}

/// `refusal::lead_of` on a code 1 panel whose failure line is `mr: <l>`.
fn lead_on(m: &CreateModel, failure_lines: &[&str]) -> Option<create::refusal::Lead> {
    let err: String = failure_lines.iter().map(|l| format!("mr: {l}\n")).collect();
    create::refusal::lead_of(m, &Shown::new(1, Panel::new("", "", &err)))
}

const LEAD_ROW1: &str = "mr refused to mint this Refugium. Ann's seed, Ben's seed: the key record is \
not at the seat's path. Export each again from its seed's hardware wallet, at the path step 4 \
shows for its seat, and paste it there.";

const LEAD_ROW3_LINE: &str = "seats @0 and @1: equal master fingerprints need one letter, not B \
and C";

const LEAD_ROW3: &str = "mr refused to mint this Refugium. The key records for Ann's seed and Ben's seed \
come from one seed (they have the same master fingerprint), but they are seats of two different \
seeds, B and C. Paste each seat's key record from the hardware wallet that holds that seat's own \
seed. If one seed is meant to serve both, make a second seed and pick its letter at step 4.";

const LEAD_ROW5_LINE: &str = "seats @0 and @1 hold one seed (equal master fingerprints) inside \
one `thresh`: one seed then supplies several of the signatures the path requires, so the quorum \
is weaker than it looks; pass `--same-seed` to accept";

const LEAD_ROW5: &str = "mr refused to mint this Refugium. One seed fills Owner and Heir, which sign \
together, so the quorum is weaker than it looks. Choose another seed for one of them at step 2, \
or, in Advanced, tick `--same-seed` above to accept it.";

#[test]
fn mint_refusal_lead() {
    let m = example();
    let lead = |lines: &[&str]| lead_on(&m, lines).map(|l| (l.text.clone(), l.step, l.reason()));
    let at = |text: &str, step: u8| {
        Some((
            text.to_owned(),
            Some(step),
            format!("Correct it at step {step}, then press Mint again."),
        ))
    };
    assert_eq!(
        lead(&[
            "seat @0: record 1 is at m/270028'/1'/1', not at this seat's path m/270028'/1'/0'; \
             seat @1: record 2 is at m/270028'/1'/0', not at this seat's path m/270028'/1'/1'; \
             see \"If a seat's key is in doubt\" in `mr --help`"
        ]),
        at(LEAD_ROW1, 4),
        "row 1, both seats"
    );
    assert_eq!(
        lead(&[
            "seat @1: record 2 is at m/270028'/1'/0', not at this seat's path m/270028'/1'/1'; \
             it is the same key as typed @0's: one key fills one seat; give each seat its own \
             key; see …"
        ]),
        at(
            "mr refused to mint this Refugium. Ben's seed: the key record is not at the seat's path. \
             Export each again from its seed's hardware wallet, at the path step 4 shows for its \
             seat, and paste it there.",
            4
        ),
        "row 1, the clauses that begin `seat @<i>: ` only"
    );
    assert_eq!(lead(&[LEAD_ROW3_LINE]), at(LEAD_ROW3, 4), "row 2");
    assert_eq!(
        lead(&[
            "seat @0 and seat @1 are two different seeds with letter B: make a new seed for one \
             of them with a free letter; an heir holding both could not tell them apart"
        ]),
        at(
            "mr refused to mint this Refugium. Ann's seed and Ben's seed are both seed B, but their \
             key records come from two different seeds. Paste each seat's key record from the \
             hardware wallet that holds seed B.",
            4
        ),
        "row 3"
    );
    let none = Some((
        "mr refused to mint this Refugium.".to_owned(),
        None,
        "mr refused: correct what its text names, then try again.".to_owned(),
    ));
    // The plane puts no two seats of one seed in one thresh (SH-1a), and a kit lists no seed
    // letter (SH-4): rows 4 and 5 of the table have no lead of their own now.
    assert_eq!(lead(&[LEAD_ROW5_LINE]), none, "row 4: no row on the plane");
    assert_eq!(
        lead(&[
            "role heir1 lists seed O, which no seat of this card uses and no bundle entry names; \
             the seats of this card use letters B, P: …"
        ]),
        none,
        "row 5: no row on the plane"
    );
    assert_eq!(lead(&["create refused (constructed)"]), none, "no row");
    assert_eq!(
        lead(&["seat @5: record 1 is at m/270028'/1'/1', not at this seat's path m/270028'/1'/5'"]),
        none,
        "a seat this setup does not have"
    );
    assert_eq!(
        lead(&["role heir9 lists seed O, which no seat of this card uses"]),
        none,
        "a token this setup does not have"
    );
    assert_eq!(
        lead(&["create refused (constructed)", LEAD_ROW3_LINE]),
        at(LEAD_ROW3, 4),
        "the first matching line"
    );
    assert_eq!(
        lead(&[LEAD_ROW5_LINE, LEAD_ROW3_LINE]),
        at(LEAD_ROW3, 4),
        "the first line with a row, not the last"
    );
    let usage = Shown::new(64, Panel::new("", "", &format!("mr: {LEAD_ROW3_LINE}\n")));
    assert!(create::refusal::lead_of(&m, &usage).is_none(), "code 64");
    let internal = Shown::new(101, Panel::new("", "", &format!("mr: {LEAD_ROW3_LINE}\n")));
    assert!(
        create::refusal::lead_of(&m, &internal).is_none(),
        "code 101"
    );
    // Any refusal class leads: invalid (2), refused (8), a sum.
    for code in [2u8, 8, 10] {
        let shown = Shown::new(code, Panel::new("", "", &format!("mr: {LEAD_ROW3_LINE}\n")));
        assert!(
            create::refusal::lead_of(&m, &shown).is_some(),
            "code {code}"
        );
    }
}

#[test]
fn mint_refusal_lead_on_mint() {
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let mut m = owner_heir();
    m.edit_key(0, REC1.trim_start_matches("@1="));
    m.edit_key(1, REC0.trim_start_matches("@0="));
    mint(&mut m, &mut node, &sc, &api);
    let l = create::refusal::lead_of(&m, m.mint_shown().expect("refused")).expect("a lead");
    assert!(
        l.text.starts_with(
            "mr refused to mint this Refugium. Ann's seed, Ben's seed: the key record is not at the seat's path."
        ),
        "{}",
        l.text
    );
    assert_eq!(l.step, Some(4));
    // The plane has no table row for the same-seed refusal (SH-1a: it is faked here), so its lead
    // is the bare line with no step.
    let same = "mr refused to mint this Refugium.";
    api.gate_same_seed();
    let mut m = same_seed_fixture("2of3-heir");
    mint(&mut m, &mut node, &sc, &api);
    let l = create::refusal::lead_of(&m, m.mint_shown().expect("refused")).expect("a lead");
    assert_eq!((l.text.as_str(), l.step), (same, None), "first Mint");
    tick_at(&mut m, Consent::SameSeed, &mut node, &sc, &api, TIP);
    assert!(m.minted().is_some());
    m.untick_consent(Consent::SameSeed);
    mint(&mut m, &mut node, &sc, &api);
    let r = m.refused().expect("This Mint was refused");
    let l = create::refusal::lead_of(&m, r).expect("a lead on the re-Mint");
    assert_eq!((l.text.as_str(), l.step), (same, None), "re-Mint");
    assert!(m.minted().is_some(), "the card kept");
}

#[test]
fn create_texts_are_the_specs() {
    let spec = spec_folded();
    let fold = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let restore = [
        ("§8.3 restore KICKER", refugium_view::restore::texts::KICKER),
        (
            "§8.3 restore KICKER_SPOKEN",
            refugium_view::restore::texts::KICKER_SPOKEN,
        ),
    ];
    let mut missing = Vec::new();
    // AT-ITEM4 is read from Build my own's existing item 4 text (PM-12 item 1).
    let at_item4 = [(
        "§8.3 AT-ITEM4",
        refugium_view::create::menu::mint::SUMMARY_KITS,
    )];
    for (at, t) in create::WALK2_SPEC
        .iter()
        .chain(restore.iter())
        .chain(at_item4.iter())
    {
        // Canvas C3d item 5 (G5-6, boards win): the kickers carry the flow's name before the spec's
        // "STEP <n> OF N"; the spec erratum is owed, so the check reads the part after the prefix.
        let t = ["CREATE A REFUGIUM · ", "OPEN A REFUGIUM FROM ITS PLATES · "]
            .iter()
            .find_map(|p| t.strip_prefix(p))
            .unwrap_or(t);
        if t.trim().is_empty() || !spec.contains(&fold(t)) {
            missing.push(format!("{at}: {t:?}"));
        }
    }
    // RW-1: the plane changed these four texts and SPEC_ui still has the Template's wording.
    // Each must still be absent (a stale entry fails), until the spec catches up.
    const PLANE_TEXTS_NOT_YET_IN_SPEC: [&str; 4] = [
        "§8.3 PAGE_TITLES[2]",
        "§8.3 PAGE_INTROS[0]",
        "§8.3 OTHER_CARDS_TEXT",
        "§8.3 RF_S4_OTHER_CARDS",
    ];
    let (owed, missing): (Vec<String>, Vec<String>) = missing.into_iter().partition(|m| {
        PLANE_TEXTS_NOT_YET_IN_SPEC
            .iter()
            .any(|p| m.starts_with(&format!("{p}:")))
    });
    assert_eq!(
        owed.len(),
        PLANE_TEXTS_NOT_YET_IN_SPEC.len(),
        "a plane text reached the spec: drop it from the list: {owed:?}"
    );
    assert!(
        missing.is_empty(),
        "not in the spec:\n{}",
        missing.join("\n")
    );
    // WALK2_SPEC holds every constant plan "Names" lists for texts.rs.
    let names = [
        "PAGE_TITLES",
        "PAGE_INTROS",
        "KICKER",
        "KICKER_SPOKEN",
        "PICK_SHAPE_FIRST",
        "CARD_TITLES",
        "CARD_BLURBS",
        "CARD_LINES",
        "TAPROOT_SUFFIX",
        "HEIR1_NOTE",
        "GLANCE_TITLE",
        "GLANCE_HEADERS",
        "NOT_CHOSEN",
        "NOBODY_YET",
        "GLANCE_GUIDED",
        "GLANCE_ADVANCED",
        "COPY_LABEL",
        "COPY_SPOKEN",
        "PEOPLE_INSTRUCTION",
        "ROW_COSIGNER_DISABLED",
        "LETTER_IN_OTHER_SET",
        "SET_LABEL_ROLE",
        "SEEDS_ITEM_ROLE",
        "LETTER_ITEM_ROLE",
        "LETTER_HELP",
        "SHOW_LETTER_TABLE",
        "HIDE_LETTER_TABLE",
        "ROLE_LABEL",
        "NAME_LABEL",
        "SEEDS_LABEL",
        "HEIR_MODE_LABEL",
        "SEALED_LINE",
        "OPEN_LINE",
        "EXECUTOR_LINE",
        "REMOVE_SPOKEN",
        "ADD_PARTICIPANT",
        "NEW_PARTICIPANT",
        "SEATS_INSTRUCTION",
        "NO_TICKED_LETTER",
        "SEED_PILL",
        "SEED_PILL_SPOKEN",
        "GUIDED_LETTER_REASON",
        "ADD_PARTICIPANT_FIRST",
        "PICK_ROLE",
        "MAKE_CREATOR",
        "ONLY_ONE_CREATOR",
        "TICK_SEEDS",
        "CHOOSE_SEED",
        "LETTER_FILLS_NO_SEAT",
        "HEIR_ANY_TIME",
        "CLEARED_STEP1",
        "CLEARED_SEATS",
        "KEY_RECORD_TEXT",
        "KEY_RECORD_LABEL",
        "KEY_RECORD_SPOKEN",
        "PATH_LABEL",
        "SEAT_BLOCK_LINE",
        "OTHER_CARDS_TITLE",
        "OTHER_CARDS_TEXT",
        "SIBLING_TICK",
    ];
    let named = |n: &str| {
        create::WALK2_SPEC.iter().any(|(at, _)| {
            let last = at.rsplit(' ').next().unwrap_or_default();
            last == n || last.starts_with(&format!("{n}["))
        })
    };
    let absent: Vec<&str> = names.into_iter().filter(|n| !named(n)).collect();
    assert!(absent.is_empty(), "not in WALK2_SPEC: {absent:?}");
}

#[test]
fn create_kickers_and_numerals() {
    use refugium_view::restore::{RestoreModel, texts as rtexts};
    assert_eq!(
        CreateModel::new().kicker(1),
        "CREATE A REFUGIUM · STEP 1 OF 10"
    );
    assert_eq!(
        CreateModel::new().kicker(2),
        "CREATE A REFUGIUM · STEP 2 OF 10"
    );
    assert_eq!(
        CreateModel::new().kicker(5),
        "CREATE A REFUGIUM · STEP 5 OF 10"
    );
    assert_eq!(CreateModel::new().kicker_spoken(2), "Step 2 of 10");
    assert_eq!(
        rtexts::kicker(6),
        "OPEN A REFUGIUM FROM ITS PLATES · STEP 6 OF 6"
    );
    assert_eq!(rtexts::kicker_spoken(6), "Step 6 of 6");
    let roman = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"];
    let rail = CreateModel::new().rail();
    let got: Vec<(u8, &str)> = rail
        .iter()
        .map(|r| (r.number, r.numeral.as_str()))
        .collect();
    let want: Vec<(u8, &str)> = (1..=10).zip(roman).collect();
    assert_eq!(got, want);
    let rail = RestoreModel::new().rail();
    let got: Vec<&str> = rail.iter().map(|r| r.numeral.as_str()).collect();
    assert_eq!(got, roman[..6]);
}

#[test]
fn create_page_heads() {
    let m = CreateModel::new();
    let titles: Vec<&str> = (1..=5).map(|n| m.page_title(n)).collect();
    assert_eq!(
        titles,
        [
            "Who can spend, and when?",
            "Who is in this Refugium?",
            "What goes in each refuge?",
            "How each seed is made",
            "Check, then mint the Refugium"
        ]
    );
    let intros: Vec<&str> = (1..=5).map(|n| m.page_intro(n)).collect();
    assert_eq!(
        intros,
        [
            "Pick a ready-made refuge, or build your own. One Refugium can hold several, mixed: each refuge has its own addresses and its own rules for who can spend. Up to 8 refuges in one Refugium.",
            "Add everyone who will hold a key or be an executor, starting with yourself, and tick each one's roles. Names stay on this computer and never go on a plate.",
            "A refuge is one wallet with its own coins. Put each refuge where it fits: small and cheap to spend at the top, large and costlier to spend at the bottom. Then say who can spend from it, and when.",
            "Each holder exports a key record from the hardware wallet that holds their seed, at the path shown for their seat, and gives it to you. A key record holds no secret and cannot spend: Refugium Wallet builds the wallet from it.",
            "Mint reads the current block from your node, then makes the Refugium (mr1) and every kit's notes on this computer from what you entered at steps 1 to 4. Nothing is engraved, and nothing is sent to anyone."
        ]
    );
    let rail: Vec<&str> = m.rail().iter().take(6).map(|r| r.title).collect();
    assert_eq!(
        rail,
        [
            "Start",
            "People and roles",
            "Refuges",
            "Seeds and keys",
            "Check and mint",
            "Backup kits"
        ]
    );
}

#[test]
fn create_rail_statuses() {
    use create::RailStatus::{Attention, Done, None as No};
    let st = |m: &CreateModel| -> Vec<create::RailStatus> {
        m.rail().iter().map(|r| r.status).collect()
    };
    let mut m = CreateModel::new();
    assert_eq!(st(&m).len(), 10);
    assert_eq!(st(&m), [Done, Done, No, No, No, No, No, No, No, No]);
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    assert_eq!(
        st(&m),
        [Done, Done, Done, No, No, No, No, No, No, No],
        "a preset refuge added"
    );
    let m = owner_heir();
    assert_eq!(st(&m)[..4], [Done, Done, Done, No]);
    let mut m = example();
    assert_eq!(st(&m)[3], Done);
    let mut asked = example();
    ask_other_cards(&mut asked);
    asked.set_sibling_tick(false);
    assert_eq!(st(&asked)[3], No, "the tick unticked");
    asked.set_sibling_tick(true);
    assert_eq!(st(&asked)[3], Done);
    // A change that clears the keys: the Cleared text shows.
    let extra = m.add_participant();
    assert_eq!(st(&m)[3], Attention, "the Cleared text shows");
    m.remove_participant(extra);
    m.edit_key(0, REC0);
    m.edit_key(1, REC1);
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.minted().is_some());
    assert_eq!(st(&m)[4..6], [Done, No]);
    m.edit_key(1, "x");
    m.edit_key(1, REC1);
    assert!(m.minted().is_none(), "the card cleared");
    assert_eq!(st(&m)[4], Attention);
    mint(&mut m, &mut node, &sc, &api);
    assert_eq!(st(&m)[4], Done, "the next Minted");
    assert_eq!(st(&m)[5..], [No; 5]);
}

#[test]
fn create_action_bar() {
    use create::BarButton;
    let btn = |label: &str, opens: Option<u8>, enabled: bool| BarButton {
        label: label.to_owned(),
        opens,
        enabled,
    };
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let m = CreateModel::new();
    let bar = m.action_bar(&node);
    assert_eq!(bar.back, None);
    assert_eq!(
        bar.primary,
        Some(btn("Continue to People and roles", Some(2), false))
    );
    assert_eq!(
        bar.reason.as_deref(),
        Some("Pick a refuge for this Refugium first.")
    );
    let mut m = CreateModel::new();
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    assert!(m.open_step(2));
    let bar = m.action_bar(&node);
    assert_eq!(bar.back, Some(btn("Back to step 1: Start", Some(1), true)));
    assert_eq!(bar.primary, Some(btn("Continue to Refuges", Some(3), true)));
    assert_eq!(bar.reason, None);
    // A person with no role keeps the people gate shut: the Continue waits, with the gate's reason.
    m.add_person();
    let bar = m.action_bar(&node);
    assert_eq!(
        bar.primary,
        Some(btn("Continue to Refuges", Some(3), false))
    );
    assert_eq!(bar.reason, m.people_gate().reason);
    assert!(bar.reason.is_some());
    let mut m = example();
    assert!(m.open_step(4));
    let bar = m.action_bar(&node);
    assert_eq!(bar.back, Some(btn("Back to Refuges", Some(3), true)));
    assert_eq!(
        bar.primary,
        Some(btn("Continue to Check and mint", Some(5), true))
    );
    assert_eq!(bar.reason, None);
    assert!(m.open_step(5));
    ask_other_cards(&mut m);
    m.set_sibling_tick(false);
    let bar = m.action_bar(&node);
    assert_eq!(bar.back, Some(btn("Back to Seeds and keys", Some(4), true)));
    assert_eq!(bar.primary, Some(btn("Mint", None, false)));
    assert_eq!(bar.reason, m.mint_gate(&node).reason);
    assert_eq!(bar.mint_secondary, None);
    m.set_sibling_tick(true);
    mint(&mut m, &mut node, &sc, &api);
    let bar = m.action_bar(&node);
    assert_eq!(
        bar.primary,
        Some(btn("Continue to Backup kits", Some(6), true))
    );
    assert_eq!(bar.mint_secondary, Some(btn("Minted", None, false)));
    assert_eq!(
        bar.reason.as_deref(),
        Some("Minted. Change the setup to mint again.")
    );
    assert!(m.open_step(6));
    // C9-3 item 7: "Continue to Engrave" waits for step 6's card check.
    let bar = m.action_bar(&node);
    assert_eq!(
        bar.primary,
        Some(btn("Continue to Engrave", Some(7), false))
    );
    m.set_card_checked(true);
    let bar = m.action_bar(&node);
    assert_eq!(bar.back, Some(btn("Back to Check and mint", Some(5), true)));
    // C9-16 row 9 (C9-3 item 3): step 6's primary is "Continue to Engrave", and step 5's Save is
    // the secondary.
    assert_eq!(bar.primary, Some(btn("Continue to Engrave", Some(7), true)));
    assert_eq!(
        bar.save_secondary,
        Some(btn("Save as text file…", None, true))
    );
    assert_eq!(bar.reason, None);
    assert_eq!(bar.mint_secondary, None);
}

#[test]
fn create_disclosures_state() {
    use create::Disclosure;
    let every = || {
        [
            Disclosure::Step1,
            Disclosure::Step3,
            Disclosure::Step4Result,
            Disclosure::Minted,
            Disclosure::Refused,
            Disclosure::KitNotes("creator".to_owned(), "creator".to_owned()),
            Disclosure::Checklist,
            Disclosure::OtherLines,
        ]
    };
    let mut m = CreateModel::new();
    for d in every() {
        assert!(!m.details_open(&d), "{d:?} closed at start");
    }
    m.toggle_details(Disclosure::Step3);
    for d in every() {
        assert_eq!(
            m.details_open(&d),
            d == Disclosure::Step3,
            "{d:?}: its own state"
        );
    }
    m.toggle_details(Disclosure::Step3);
    assert!(!m.details_open(&Disclosure::Step3), "pressed again: closed");
    // Kept across a step 1 change and a step opened again.
    m.toggle_details(Disclosure::Step3);
    m.toggle_details(Disclosure::Minted);
    assert!(m.start_toggle_preset("2of3-heir").is_ok());
    assert!(m.open_step(2));
    assert!(m.details_open(&Disclosure::Step3), "Step3 kept");
    assert!(m.details_open(&Disclosure::Minted), "Minted kept");

    // Kept while its content changes: a cleared card and a new Mint.
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let mut m = example();
    m.toggle_details(Disclosure::Minted);
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.minted().is_some());
    let ben = m.people()[1];
    m.set_person_name(ben, "Bo");
    assert!(m.minted().is_none(), "the card cleared");
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.minted().is_some());
    assert!(
        m.details_open(&Disclosure::Minted),
        "Minted kept through a re-Mint"
    );

    // A kit's notes keep their state by the kit's token and role word (§PM-6).
    m.toggle_details(Disclosure::KitNotes("heir1".to_owned(), "heir".to_owned()));
    let eve = m.add_person();
    m.tick_role(eve, Role::Helper, true);
    m.set_person_name(eve, "Eve");
    m.set_person_heir_card(ben, HeirCard::Executor(Some(eve)));
    m.edit_key(0, REC0);
    m.edit_key(1, REC1);
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.minted().is_some(), "the executor setup mints");
    assert!(
        m.details_open(&Disclosure::KitNotes("heir1".to_owned(), "heir".to_owned())),
        "heir1's notes kept"
    );
    assert!(
        !m.details_open(&Disclosure::KitNotes(
            "helper1".to_owned(),
            "helper".to_owned()
        )),
        "a new kit starts closed"
    );

    // R-2: a toggle is no change and makes no call.
    let calls = api.calls().len();
    m.toggle_details(Disclosure::Minted);
    m.toggle_details(Disclosure::Step1);
    assert!(m.minted().is_some(), "a toggle keeps the card");
    assert!(m.step_open(6));
    assert_eq!(api.calls().len(), calls, "no api::create call");

    // R-2: a toggle while a Mint runs is no changed input.
    let (mut node, sc) = connected(100);
    let mut m = example();
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(TIP.blocks, TIP.mediantime),
    );
    let call = m.begin_mint(&mut node).unwrap();
    m.toggle_details(Disclosure::Step1);
    let mut core = sc.clone();
    let done = big(|| create::run_mint(call, &mut core, &CLOCK, &api));
    m.finish_mint(&mut node, done);
    assert!(
        m.minted().is_some(),
        "the Mint's result is not dropped as a changed input"
    );
    assert!(m.details_open(&Disclosure::Step1));
}

// ---- step 3 -----------------------------------------------------------------

#[test]
fn create_step3_path_line() {
    let (node, sc) = connected(100);
    assert_eq!(
        node.session_tip(),
        Some(Tip {
            blocks: 100,
            mediantime: TIP_TIME as u64
        })
    );
    let api = Recorder::default();
    let mut m = owner_heir();
    open_step3(&mut m, &node, &api);
    let calls = api.calls();
    assert_eq!(calls.len(), 1, "one call at step 3's opening");
    assert!(calls[0].keys.is_empty());
    assert_eq!(calls[0].height, Some(100));
    assert_eq!(calls[0].time, Some(TIP_TIME));
    match m.path_line(&node) {
        PathLine::Paths { line, legend, .. } => {
            assert!(
                line.starts_with("mr: create needs a key for every seat:"),
                "{line}"
            );
            assert!(line.contains("typed @0 at m/270028'/1'/0', typed @1 at m/270028'/1'/1'"));
            assert_eq!(
                legend,
                ["`--keys` is the Key record field of each seat at step 3."]
            );
        }
        other => panic!("{other:?}"),
    }
    // A step 1 change, then step 3 again: another call, at the session tip. The plane fills the
    // signers by first use: the 2-of-3 refuge brings its own people.
    let mut m = CreateModel::new();
    m.set_level(Level::Advanced);
    assert!(m.start_toggle_preset("2of3-heir").is_ok());
    open_step3(&mut m, &node, &api);
    let calls = api.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].template_preset, None);
    assert_eq!(calls[1].height, Some(100));
    match m.path_line(&node) {
        PathLine::Paths { line, .. } => {
            assert!(line.contains("typed @2 at m/270028'/1'/2'"), "{line}");
        }
        other => panic!("{other:?}"),
    }
    // A step 2 change, then step 3 again.
    let c = m.people()[0];
    m.set_person_name(c, "Cy");
    open_step3(&mut m, &node, &api);
    assert_eq!(api.calls().len(), 3);
    // The path line makes no Core call.
    assert_eq!(calls_after_connect(&sc), []);
}

#[test]
fn create_step4_request_tip() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(TIP.blocks, TIP.mediantime),
    );
    let call = m.begin_mint(&mut node).unwrap();
    // While it runs: Mint's line.
    let g = m.mint_gate(&node);
    assert!(!g.enabled);
    assert_eq!(g.reason.as_deref(), Some(MINT_LINE));
    assert_eq!(node.job_line(), Some(MINT_LINE));
    let mut core = sc.clone();
    let done = big(|| create::run_mint(call, &mut core, &CLOCK, &api));
    m.finish_mint(&mut node, done);
    // Its first call is getblockchaininfo, and no other Core call.
    assert_eq!(calls_after_connect(&sc), [Method::GetBlockchainInfo]);
    // Then api::create at that reply's blocks and mediantime, not at the
    // session tip (blocks 100).
    let calls = api.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].height, Some(TIP_HEIGHT));
    assert_eq!(calls[0].time, Some(TIP_TIME));
    assert_eq!(calls[0].keys, m.keys_values());
    assert!(m.minted().is_some());
    assert!(m.mint_gate(&node).enabled);
}

#[test]
fn create_step4_minted() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    mint(&mut m, &mut node, &sc, &api);
    let v = m.minted().expect("Minted");
    assert_eq!(v.set_id, "881b843e8775d317");
    assert_eq!(v.digest, "0d5440c6181d4f2e");
    assert_eq!(v.strings, [EXAMPLE_CARD]);
    assert_eq!(create::SET_ID_LABEL, "Set id");
    assert_eq!(create::DIGEST_LABEL, "Refugium digest");
    assert_eq!(create::CARD_LABEL, "Refugium plate");
    // Then the panel: what mr printed, verbatim.
    let texts: Vec<&str> = v.panel.lines().iter().map(|l| l.text.as_str()).collect();
    assert!(texts.contains(&"set id: 881b843e8775d317"));
    assert!(texts.contains(&"closing checklist:"));
    assert!(texts.contains(&"card:"));
    assert_eq!(create::SAVE_LABEL, "Save as text file…");
    assert_eq!(create::PRINT_LABEL, "Print…");
    assert!(m.mint_shown().is_none(), "no refusal state");
    assert!(m.step_open(6));
}

#[test]
fn create_step4_typed_letter_amber() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    mint(&mut m, &mut node, &sc, &api);
    let v = m.minted().unwrap();
    // Walk-2 PR 3 [D24-E27]: mr's seat lines are to-dos, not amber.
    let todo = m.todo();
    assert_eq!(todo[1], TODO_ANN, "{todo:?}");
    assert_eq!(todo[2], TODO_BEN, "{todo:?}");
    // mr's two seat lines are still in the panel.
    for start in [
        "seat 0: letter B typed, not checked against a seed",
        "seat 1: letter C typed, not checked against a seed",
    ] {
        assert!(
            v.panel.lines().iter().any(|l| l.text.starts_with(start)),
            "{start}"
        );
    }
}

// ---- the Minted section's model (walk-2 PR 3, D24-E27) ------------------------

const TODO_SAVE_LINE: &str = "Save the Refugium and its kit notes (Keep a copy, below): until you do, they exist only on this screen.";

const TODO_ANN: &str = "Ann: check Ann's seed (seed B) with your own seed, on your own offline \
computer. The command is in mr's text (Show details, below) and in step 5's closing checklist.";

const TODO_BEN: &str = "Ben: check Ben's seed (seed C) with your own seed, on your own offline \
computer. The command is in mr's text (Show details, below) and in step 5's closing checklist.";

// T-CE-43 (C9-16 row 8), in place of Q-14.
const TODO_ENGRAVE_LINE: &str = "Engrave the Refugium plate and each kit's plates (Engrave), and do every item of the closing checklist (Closing sitting).";

#[test]
fn minted_set_line_and_tip() {
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let mut m = example();
    mint_at(&mut m, &mut node, &sc, &api, TIP);
    let v = m.minted().expect("Minted");
    assert_eq!(v.set_line, "Set 881b843e8775d317, minted at block 324,700.");
    assert_eq!(
        v.who_can_spend,
        [
            "refuge 0 \"Owner and heir\" (shape 0, id 7ac29595): 2 spending paths",
            "spending path 1: @0 (creator) alone, any time",
            "spending path 2: @1 (heir1) alone, estimated to open between 2043-08-25 and 2045-06-04 (block 1,260,000)",
            "Ben can spend from Owner and heir alone once their spending path opens, even while you live. To keep that from happening, move this refuge's coins to its next epoch before that path opens.",
            "In mr's lines: creator is Ann, heir1 is Ben.",
            "Dates are estimates: a block height can be reached earlier or later than the date shown."
        ],
        "dated at the Mint's tip, not the session tip at height 100"
    );
    let second = Tip {
        blocks: 324_800,
        mediantime: 1_791_045_704,
    };
    mint_at(&mut m, &mut node, &sc, &api, second);
    let v = m.minted().unwrap();
    assert_eq!(v.set_id, "881b843e8775d317", "the same card");
    assert_eq!(v.set_line, "Set 881b843e8775d317, minted at block 324,800.");
    let who = v.who_can_spend.clone();
    let todo = m.todo();
    api.fake(Fake::Refused("x"));
    mint_at(
        &mut m,
        &mut node,
        &sc,
        &api,
        Tip {
            blocks: 324_900,
            mediantime: 1_791_105_704,
        },
    );
    assert!(m.refused().is_some(), "This Mint was refused");
    let v = m.minted().unwrap();
    assert_eq!(
        v.set_line, "Set 881b843e8775d317, minted at block 324,800.",
        "a refused Mint keeps the card's tip"
    );
    assert_eq!(v.who_can_spend, who);
    assert_eq!(m.todo(), todo);
}

#[test]
fn minted_todo_list() {
    use create::minted::todo_line;
    let home = scratch("todo");
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let mut m = example();
    mint(&mut m, &mut node, &sc, &api);
    assert_eq!(
        m.todo(),
        [TODO_SAVE_LINE, TODO_ANN, TODO_BEN, TODO_ENGRAVE_LINE]
    );
    assert_eq!(m.save(&home.join("t.txt"), false), SaveResult::Saved);
    assert_eq!(
        m.todo(),
        [TODO_ANN, TODO_BEN, TODO_ENGRAVE_LINE],
        "the save line goes"
    );
    let names = ["Owner".to_owned(), "Heir".to_owned()];
    let ann_ben = |l: char| {
        if l == 'B' {
            "Ann, Ben".to_owned()
        } else {
            String::new()
        }
    };
    let nobody = |_: char| String::new();
    let seat0 = "seat 0: letter B typed, not checked against a seed (block `avoid` … `cable`): …";
    assert_eq!(
        todo_line(seat0, &names, &ann_ben),
        "Ann, Ben: check Owner (seed B) with your own seed, on your own offline computer. The \
         command is in mr's text (Show details, below) and in step 5's closing checklist."
    );
    let checked = "seat 0: letter B typed, checked";
    assert_eq!(todo_line(checked, &names, &ann_ben), checked);
    let seat5 = "seat 5: letter B typed, not checked against a seed (block `avoid` … `cable`): …";
    assert_eq!(
        todo_line(seat5, &names, &ann_ben),
        seat5,
        "D24-E34 (7): no such seat"
    );
    assert_eq!(
        todo_line(seat0, &names, &nobody),
        seat0,
        "D24-E34 (7): no kit holds B"
    );
}

#[test]
fn minted_warnings_set_end() {
    use create::minted::is_set_end;
    let one =
        "warning: slot 0 ends at epoch 7,610 (height 499,988,960, estimated after the year 9999)";
    assert!(is_set_end(one));
    assert!(is_set_end(
        "warning: slots 0-16 end at epoch 7,610 (height 499,988,960, estimated after the year 9999)"
    ));
    assert!(!is_set_end(
        "warning: slot 0 ends at epoch 7,610 (height 499,988,960, ≈ after the year 2099)"
    ));
    assert!(!is_set_end(&format!("{one} (again)")));
    assert!(!is_set_end("warning: key @0 alone spends now"));
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let mut m = example();
    mint(&mut m, &mut node, &sc, &api);
    assert!(
        m.minted().unwrap().warnings.is_empty(),
        "{:?}",
        m.minted().unwrap().warnings
    );
    // The classic slot-table line is retired (Q-3): the plane sends no `--preset classic`.
}

#[test]
fn minted_save_name_and_saved_to() {
    let home = scratch("saved-to");
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let mut m = example();
    assert_eq!(m.save_dialog_path(&home), None, "no card");
    mint(&mut m, &mut node, &sc, &api);
    assert_eq!(
        m.save_dialog_path(&home),
        Some(home.join("kit-notes-881b843e8775d317.txt"))
    );
    assert_eq!(m.saved_to(), None, "before a save");
    let a = home.join("a.txt");
    assert_eq!(m.save(&a, false), SaveResult::Saved);
    assert_eq!(m.saved_to(), Some(format!("Saved to {}.", a.display())));
    let b = home.join("b.txt");
    assert_eq!(m.save(&b, false), SaveResult::Saved);
    let saved_b = Some(format!("Saved to {}.", b.display()));
    assert_eq!(m.saved_to(), saved_b, "a later save replaces its path");
    mint_at(&mut m, &mut node, &sc, &api, TIP);
    assert_eq!(m.saved_to(), saved_b, "the same card keeps it");
    api.fake(Fake::Refused("x"));
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.refused().is_some());
    assert_eq!(m.saved_to(), saved_b, "a refused Mint keeps it");
    api.fake(Fake::OtherCard);
    mint(&mut m, &mut node, &sc, &api);
    assert_eq!(m.saved_to(), None, "a Mint giving another card drops it");
    assert_eq!(m.todo()[0], TODO_SAVE_LINE, "and the card is unsaved");
    // The example's card again (another card than the fake's), saved once more,
    // so the last check below still has a path to clear.
    mint(&mut m, &mut node, &sc, &api);
    let c = home.join("c.txt");
    assert_eq!(m.save(&c, false), SaveResult::Saved);
    assert_eq!(m.saved_to(), Some(format!("Saved to {}.", c.display())));
    api.fake(Fake::SameSetId);
    mint(&mut m, &mut node, &sc, &api);
    assert_eq!(
        m.saved_to(),
        None,
        "a Mint giving another card with the same set id drops it"
    );
    assert_eq!(m.todo()[0], TODO_SAVE_LINE, "and that card is unsaved");
    // The example's card once more, saved again, for the last check below.
    mint(&mut m, &mut node, &sc, &api);
    let d = home.join("d.txt");
    assert_eq!(m.save(&d, false), SaveResult::Saved);
    assert_eq!(m.saved_to(), Some(format!("Saved to {}.", d.display())));
    let ben = m.people()[1];
    m.set_person_name(ben, "Bo");
    assert_eq!(m.saved_to(), None, "the card cleared");
}

#[test]
fn create_step4_code0_no_card_as_2() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = example();
    api.fake(Fake::Code0None);
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.minted().is_none());
    let s = m.mint_shown().unwrap();
    assert_eq!(s.state(), CallState::Usage);
    assert_eq!(
        s.lead(),
        [
            "Refugium Wallet built a request that mr refuses as a usage error. This is a bug in Refugium Wallet; nothing was saved."
        ]
    );
    assert!(!m.step_open(6));
}

#[test]
fn create_step4_consents() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    api.gate_same_seed();
    let mut m = same_seed_fixture("2of3-heir");
    // The sibling refusal names no consent: nothing is offered.
    api.fake(Fake::Refused("the sibling question is mandatory: pass every existing mr1 or md1 card of yours on these origin paths with --sibling CARD, or attest there is none with --no-other-cards-on-these-paths"));
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.mint_shown().unwrap().lead()[0].contains("--no-other-cards-on-these-paths"));
    assert!(m.consent_offers(&node).is_empty());
    // The same-seed refusal names `--same-seed`.
    mint(&mut m, &mut node, &sc, &api);
    let s = m.mint_shown().unwrap();
    assert_eq!(s.lead(), [SAME_SEED_LINE]);
    assert!(!api.calls().last().unwrap().same_seed);
    let offers = m.consent_offers(&node);
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].consent, Consent::SameSeed);
    assert!(!offers[0].ticked);
    assert!(offers[0].gate.enabled);
    // The tick re-runs with the field set, and mints.
    tick_at(&mut m, Consent::SameSeed, &mut node, &sc, &api, TIP);
    assert!(api.calls().last().unwrap().same_seed);
    let v = m.minted().expect("minted with --same-seed");
    assert_eq!(v.set_id, "feebc72efa90662a");
    assert_eq!(v.digest, "1758d9546f0eba56");
    // Only the four consents exist.
    assert_eq!(
        Consent::ALL.map(Consent::flag),
        [
            "--same-seed",
            "--reorder-slot",
            "--lockup-slot",
            "--lockup-no-window"
        ]
    );
    // Ticks are kept for the session: through a change, and its Mint.
    let creator = m.people()[0];
    m.set_person_name(creator, "Ann");
    assert!(m.consent_ticked(Consent::SameSeed));
    mint(&mut m, &mut node, &sc, &api);
    assert!(api.calls().last().unwrap().same_seed);
    assert_eq!(m.minted().unwrap().set_id, "feebc72efa90662a");
}

#[test]
fn create_consent_tick_is_a_mint() {
    let api = Recorder::default();
    api.gate_same_seed();
    let first_tip = Tip {
        blocks: 324_699,
        mediantime: 1_790_985_104,
    };
    let refused_first = |m: &mut CreateModel, node: &mut Node, sc: &ScriptedCore| {
        mint_at(m, node, sc, &api, first_tip);
        assert_eq!(m.mint_shown().unwrap().lead(), [SAME_SEED_LINE]);
        assert_eq!(api.calls().last().unwrap().height, Some(324_699));
    };

    // (a) The tick runs a Mint job: its own tip read, then api::create.
    let (mut node, sc) = connected(100);
    let mut m = same_seed_fixture("2of3-heir");
    refused_first(&mut m, &mut node, &sc);
    let before = calls_after_connect(&sc).len();
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(TIP.blocks, TIP.mediantime),
    );
    let call = m
        .begin_consent(Consent::SameSeed, &mut node)
        .unwrap()
        .expect("a Mint job");
    for o in m.consent_offers(&node) {
        assert!(!o.gate.enabled);
        assert_eq!(o.gate.reason.as_deref(), Some(MINT_LINE));
    }
    assert_eq!(m.mint_gate(&node).reason.as_deref(), Some(MINT_LINE));
    let mut core = sc.clone();
    let done = big(|| create::run_mint(call, &mut core, &CLOCK, &api));
    m.finish_mint(&mut node, done);
    assert_eq!(
        &calls_after_connect(&sc)[before..],
        [Method::GetBlockchainInfo]
    );
    let last = api.calls().last().unwrap().clone();
    assert!(last.same_seed);
    assert_eq!(last.height, Some(324_700));
    assert_eq!(last.time, Some(1_790_985_704));
    assert_eq!(m.minted().unwrap().set_id, "feebc72efa90662a");

    // (b) The tick's tip read fails check 5, 6 or 7.
    for (case, reply, text) in [
        (
            "check 5",
            chain_info("main", 324_700, 324_700, NOW, TIP_TIME as u64),
            "This node is on main, not signet. Start it with -signet, then press Mint.",
        ),
        (
            "check 6",
            chain_info("signet", 10, 20, NOW, TIP_TIME as u64),
            SYNCING_10_OF_20,
        ),
        (
            "check 7",
            chain_info("signet", 324_700, 324_700, NOW - 7_201, TIP_TIME as u64),
            "Your node's newest block is more than 2 hours old. Check its connection to peers, \
             then press Mint.",
        ),
    ] {
        let (mut node, sc) = connected(100);
        let mut m = same_seed_fixture("2of3-heir");
        refused_first(&mut m, &mut node, &sc);
        let made = api.calls().len();
        sc.reply(Method::GetBlockchainInfo, reply);
        let mut core = sc.clone();
        big(|| m.tick_consent(Consent::SameSeed, &mut node, &mut core, &CLOCK, &api)).unwrap();
        assert_eq!(api.calls().len(), made, "{case}: no api::create");
        assert_eq!(m.job_text(), Some(text), "{case}");
        assert!(m.minted().is_none(), "{case}: no card");
        assert!(m.mint_gate(&node).enabled, "{case}: Mint enabled again");
        assert_eq!(node.state(), &NodeState::Synced, "{case}");
        assert!(m.consent_ticked(Consent::SameSeed), "{case}: still ticked");
        // Mint then, with a passing reply: api::create with same_seed set.
        mint(&mut m, &mut node, &sc, &api);
        assert!(api.calls().last().unwrap().same_seed, "{case}");
        assert_eq!(m.minted().unwrap().set_id, "feebc72efa90662a", "{case}");
    }

    // (c) While a fake Run holds the lock: the tick is disabled with the
    // Run's line, and ticking it makes no call.
    let (mut node, sc) = connected(100);
    let mut m = same_seed_fixture("2of3-heir");
    refused_first(&mut m, &mut node, &sc);
    let made = api.calls().len();
    let core_calls = sc.calls().len();
    let run = node.begin_job(JobKind::Run).unwrap();
    let offers = m.consent_offers(&node);
    assert_eq!(offers.len(), 1);
    assert!(!offers[0].gate.enabled);
    assert_eq!(offers[0].gate.reason.as_deref(), Some(RUN_LINE));
    assert!(m.begin_consent(Consent::SameSeed, &mut node).is_err());
    assert!(!m.consent_ticked(Consent::SameSeed));
    assert_eq!(api.calls().len(), made);
    assert_eq!(sc.calls().len(), core_calls);
    node.abandon(run);
}

#[test]
fn create_step4_guided_consent_text() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    api.gate_same_seed();
    let mut m = same_seed_fixture("2of3-heir");
    m.set_level(Level::Guided);
    m.edit_key(0, REC0);
    m.edit_key(1, SS1);
    m.edit_key(2, SS2);
    m.edit_key(3, SS3);
    mint(&mut m, &mut node, &sc, &api);
    let s = m.mint_shown().unwrap();
    assert_eq!(s.lead(), [SAME_SEED_LINE]);
    assert_eq!(
        m.guided_consent_text(),
        Some("Switch to Advanced to consent, or change the Refugium.")
    );
    assert!(m.consent_offers(&node).is_empty(), "no tick in Guided");
    // A refusal naming no consent shows no such text.
    api.fake(Fake::Refused("the sibling question is mandatory: pass every existing mr1 or md1 card of yours on these origin paths with --sibling CARD, or attest there is none with --no-other-cards-on-these-paths"));
    mint(&mut m, &mut node, &sc, &api);
    assert_eq!(m.guided_consent_text(), None);
}

#[test]
fn create_change_after_minted() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    type Change = fn(&mut CreateModel);
    let changes: [(&str, Change); 4] = [
        ("step 1 preset", |m| {
            assert!(m.start_toggle_preset("2of3-heir").is_ok());
        }),
        ("step 2 name", |m| {
            let r = m.people()[0];
            m.set_person_name(r, "Anne");
        }),
        ("step 4 seed letter", |m| {
            let seed = m.build_seeds()[1];
            assert!(m.set_seed_letter(seed, 'O'));
        }),
        ("step 4 key", |m| {
            m.edit_key(1, REC0);
        }),
    ];
    for (case, change) in changes {
        let mut m = example();
        mint(&mut m, &mut node, &sc, &api);
        assert!(m.open_step(6), "{case}");
        change(&mut m);
        assert!(m.minted().is_none(), "{case}: the card is cleared");
        assert!(!m.step_open(6), "{case}: step 6 closed");
        assert!(m.current_step() <= 5, "{case}");
    }
}

#[test]
fn create_remint_failure_keeps_card() {
    let home = scratch("remint");
    let api = Recorder::default();
    let kept = |m: &CreateModel, case: &str| {
        let v = m
            .minted()
            .unwrap_or_else(|| panic!("{case}: the card is gone"));
        assert_eq!(v.set_id, "881b843e8775d317", "{case}");
        assert_eq!(v.digest, "0d5440c6181d4f2e", "{case}");
        assert_eq!(v.strings, [EXAMPLE_CARD], "{case}");
        assert!(!v.panel.lines().is_empty(), "{case}");
        assert!(m.step_open(6), "{case}: step 5 still open");
        assert!(m.save_text().is_some(), "{case}: Save enabled");
    };
    let minted = || {
        let (mut node, sc) = connected(100);
        let mut m = example();
        mint(&mut m, &mut node, &sc, &api);
        let saved_bytes = m.save_text().unwrap();
        (m, node, sc, saved_bytes)
    };
    // (a) R10 and (b) R14 on the re-Mint's tip read; (c) (b) after a save.
    for (case, reply, text, save_first) in [
        (
            "(a) R10",
            Err(Failure::Rpc {
                code: -1,
                message: "x".into(),
            }),
            "Bitcoin Core answered getblockchaininfo with an error: ",
            false,
        ),
        (
            "(b) R14",
            Ok(chain_info("signet", 10, 20, NOW, TIP_TIME as u64)),
            SYNCING_10_OF_20,
            false,
        ),
        (
            "(c) R14 after a save",
            Ok(chain_info("signet", 10, 20, NOW, TIP_TIME as u64)),
            SYNCING_10_OF_20,
            true,
        ),
    ] {
        let (mut m, mut node, sc, bytes) = minted();
        if save_first {
            assert_eq!(m.save(&home.join("c.txt"), true), SaveResult::Saved);
        }
        let made = api.calls().len();
        mint_failing(&mut m, &mut node, &sc, &api, reply);
        assert_eq!(api.calls().len(), made, "{case}: no api::create");
        assert!(m.job_text().unwrap().starts_with(text), "{case}");
        assert!(m.mint_gate(&node).enabled, "{case}: Mint enabled again");
        kept(&m, case);
        assert_eq!(
            m.save_text().unwrap(),
            bytes,
            "{case}: the earlier card's lines"
        );
        assert_eq!(m.needs_close_question(), !save_first, "{case}");
        // (d) Then a step 1 change clears it.
        if case.starts_with("(b)") {
            assert!(m.start_toggle_preset("2of3-heir").is_ok());
            assert!(m.minted().is_none(), "(d)");
            assert!(!m.step_open(6), "(d)");
            assert!(m.current_step() <= 4, "(d)");
        }
    }
    // (e) code 1, not saved; (f) code 2, after a save; (g) a constructed
    // code-0 `None`, as (f) (FOLLOWUPS gui-plan-d24-r2 tests M-3).
    for (case, fake, lead, line, save_first) in [
        (
            "(e) code 1",
            Fake::Refused("create refused (constructed)"),
            "mr: create refused (constructed)",
            Some("mr: create refused (constructed)"),
            false,
        ),
        (
            "(f) code 2",
            Fake::Usage("usage (constructed)"),
            "Refugium Wallet built a request that mr refuses as a usage error. This is a bug in Refugium Wallet; nothing was saved.",
            Some("mr: usage (constructed)"),
            true,
        ),
        (
            "(g) code 0 None",
            Fake::Code0None,
            "Refugium Wallet built a request that mr refuses as a usage error. This is a bug in Refugium Wallet; nothing was saved.",
            None,
            true,
        ),
    ] {
        let (mut m, mut node, sc, bytes) = minted();
        let path = home.join("f.txt");
        if save_first {
            assert_eq!(m.save(&path, true), SaveResult::Saved);
        }
        api.fake(fake);
        mint(&mut m, &mut node, &sc, &api);
        kept(&m, case);
        assert!(m.mint_gate(&node).enabled, "{case}: Mint enabled again");
        assert_eq!(create::REFUSED_HEADING, "This Mint was refused");
        let r = m
            .refused()
            .unwrap_or_else(|| panic!("{case}: no refusal panel"));
        assert_eq!(r.lead()[0], lead, "{case}");
        let r_lines: Vec<&str> = r.panel().lines().iter().map(|l| l.text.as_str()).collect();
        if let Some(line) = line {
            assert!(r_lines.contains(&line), "{case}: {r_lines:?}");
        }
        assert!(m.mint_shown().is_none(), "{case}: not in the card's place");
        // Save writes exactly the kept card's panel lines.
        assert_eq!(m.save_text().unwrap(), bytes, "{case}");
        assert_eq!(m.save(&path, true), SaveResult::Saved);
        assert_eq!(read(&path), bytes, "{case}");
        assert!(!read(&path).contains("(constructed)"), "{case}");
        // After this save, closing asks nothing in every case; before it,
        // (e) asked and (f) did not.
        assert!(!m.needs_close_question(), "{case}");
    }
    // (e)'s close question before any save.
    let (mut m, mut node, sc, _) = minted();
    api.fake(Fake::Refused("create refused (constructed)"));
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.needs_close_question(), "(e) asks");
    // (f)'s: saved before the refusal, it asks nothing.
    let (mut m, mut node, sc, _) = minted();
    assert_eq!(m.save(&home.join("f2.txt"), true), SaveResult::Saved);
    api.fake(Fake::Usage("usage (constructed)"));
    mint(&mut m, &mut node, &sc, &api);
    assert!(!m.needs_close_question(), "(f) asks nothing");
}

#[test]
fn step5_bar_save_gate() {
    let api = Recorder::default();
    api.gate_same_seed();
    let (mut node, sc) = connected(100);
    let mut m = same_seed_fixture("2of3-heir");
    mint(&mut m, &mut node, &sc, &api);
    tick_at(&mut m, Consent::SameSeed, &mut node, &sc, &api, TIP);
    assert!(m.minted().is_some(), "minted under --same-seed");
    assert!(m.open_step(6));
    m.set_card_checked(true);
    // C9-16 row 9: the Save button is the secondary, its gate and reason unchanged; the
    // primary is "Continue to Engrave".
    let save = |m: &CreateModel, node: &Node| {
        let bar = m.action_bar(node);
        (
            bar.save_secondary.map(|b| (b.label, b.opens, b.enabled)),
            bar.reason,
        )
    };
    assert_eq!(
        m.action_bar(&node)
            .primary
            .map(|b| (b.label, b.opens, b.enabled)),
        Some(("Continue to Engrave".to_owned(), Some(7), true))
    );
    assert_eq!(
        save(&m, &node),
        (Some(("Save as text file…".to_owned(), None, true)), None)
    );
    m.untick_consent(Consent::SameSeed);
    assert_eq!(
        save(&m, &node),
        (
            Some(("Save as text file…".to_owned(), None, false)),
            Some("Tick the consent again to save this Refugium.".to_owned())
        )
    );
    m.set_level(Level::Guided);
    assert_eq!(m.current_step(), 6);
    assert_eq!(
        save(&m, &node).1.as_deref(),
        Some("Switch to Advanced and tick the consent again to save this Refugium.")
    );
}

// ---- gating -------------------------------------------------------------------

// ---- step 5's model (walk-2 PR 3, D24-E28) --------------------------------------

/// mr's kit block that begins with `header`: the header and every line after
/// it that begins with two spaces, up to the first that does not.
fn kit_block(out: &[String], header: &str) -> Vec<String> {
    let i = out.iter().position(|l| l == header).unwrap();
    std::iter::once(out[i].clone())
        .chain(
            out[i + 1..]
                .iter()
                .take_while(|l| l.starts_with("  "))
                .cloned(),
        )
        .collect()
}

/// The one line of `out` that begins with `start`.
fn line_from(out: &[String], start: &str) -> String {
    let v: Vec<&String> = out.iter().filter(|l| l.starts_with(start)).collect();
    assert_eq!(v.len(), 1, "{start}: {v:?}");
    v[0].clone()
}

#[test]
fn step5_kit_cards_example() {
    use create::kits::{Tile, TileKind};
    let tile = |kind: TileKind, mark: &str| Tile {
        kind,
        mark: mark.to_owned(),
    };
    let (m, out) = minted_example();
    let s = m.step5().expect("step 5");
    assert_eq!(s.total.as_deref(), Some("Plates to engrave: 6"));
    assert_eq!(s.cards.len(), 2);
    let ann = &s.cards[0];
    assert_eq!(ann.token, "creator");
    assert_eq!(ann.title, "Ann's kit");
    assert_eq!(ann.plates, "3 plates");
    assert_eq!(ann.role_line, "Creator · creator in mr's text");
    assert_eq!(
        ann.tiles,
        [
            tile(TileKind::Card, "◊"),
            tile(TileKind::Seed, "B"),
            tile(TileKind::Key, "C")
        ]
    );
    assert!(!ann.sealed);
    assert_eq!(ann.no_card_line, None);
    assert_eq!(
        ann.count_line,
        "3 plates: the Refugium plate; seed plate B; key plate for Ben's seed"
    );
    assert!(!ann.plain);
    let mut want = kit_block(&out, "kit creator (creator):");
    want.push(
        "kit creator, ms1 plate of seed B: engrave letter B as a plain label next to this ms1 \
         plate"
            .to_owned(),
    );
    want.push(line_from(
        &out,
        "kit creator, ms1 plate of seed B: to mint it",
    ));
    let mk1 = line_from(&out, "kit mk1 plate for seat @1: ");
    assert!(mk1.ends_with("(kit creator)"), "{mk1}");
    want.push(mk1);
    assert_eq!(ann.notes, want, "Ann's notes");
    assert_eq!(
        ann.spoken,
        "Creator · creator in mr's text\n3 plates: the Refugium plate; seed plate B; key plate for Ben's seed"
    );
    let ben = &s.cards[1];
    assert_eq!(ben.title, "Ben's kit");
    assert_eq!(ben.plates, "3 plates");
    assert_eq!(ben.role_line, "Heir · heir1 in mr's text");
    assert_eq!(
        ben.tiles,
        [
            tile(TileKind::Card, "◊"),
            tile(TileKind::Seed, "C"),
            tile(TileKind::Key, "B")
        ]
    );
    assert!(ben.sealed);
    assert_eq!(
        ben.count_line,
        "3 plates: the Refugium plate; seed plate C; key plate for Ann's seed"
    );
    assert!(
        ben.notes
            .iter()
            .any(|line| line.starts_with("kit mk1 plate for seat @0: "))
    );
    let own_check = "881b843e8775d317:@1=sc:8d6b-b835-09b9-3411-13e5-e3be-dcd7-a193";
    assert_eq!(
        ben.notes.last().unwrap(),
        &format!("Wallet recovery, seat @1: `--seat-check {own_check}`")
    );
    assert!(
        ann.notes.iter().any(|line| line.contains(own_check)),
        "same original mint-issued check"
    );

    let key = ben
        .notes
        .iter()
        .find(|l| l.trim_start().starts_with("seat key:"))
        .unwrap();
    let mut restore = refugium_view::restore::RestoreModel::new();
    let i = restore.add_plate();
    restore.edit_plate(i, key);
    assert_eq!(restore.plate_refusal(i), None);
    assert!(restore.plate_values()[0].starts_with("@1=["));
    assert!(
        restore.seat_check_values().is_empty(),
        "a public key alone supplies no seat proof"
    );
    // Run both codec calls, including the descriptor export that requires mk1 inputs.
    let source = m.finish_source().unwrap();
    let held = create::finish::held_inputs(&source).unwrap();
    restore.edit_card(&held.card.join("\n"));
    restore.edit_digest(&held.digest);
    let i = restore.add_plate();
    restore.edit_plate(i, &held.plates[0]);
    for check in create::finish::seat_checks(&ben.notes, &source.set_id) {
        let i = restore.add_seat_check();
        restore.edit_seat_check(i, &check);
    }
    let (mut node, mut core) = connected(TIP_HEIGHT.into());
    core.reply(
        Method::GetBlockchainInfo,
        tip_reply(TIP_HEIGHT.into(), TIP_TIME.into()),
    );
    big(|| {
        restore.check(
            &mut node,
            &mut core,
            &CLOCK,
            &refugium_view::restore::RealApi,
        )
    })
    .unwrap();
    assert_eq!(
        restore.step5(&node).state,
        refugium_view::restore::Step5State::Checked
    );
    assert_eq!(
        ben.spoken,
        "Heir · heir1 in mr's text\nSEALED\n3 plates: the Refugium plate; seed plate C; key plate for Ann's seed"
    );
    let other: Vec<&str> = s.other_lines.iter().map(String::as_str).collect();
    assert_eq!(other.len(), 8, "{other:?}");
    assert_eq!(other[0], "2 kit mk1 plates + 0 extra plates");
    assert!(
        other[1].starts_with("never store an mk1 plate"),
        "{other:?}"
    );
    assert!(
        other[2].starts_with("if this set replaces another"),
        "{other:?}"
    );
    assert_eq!(other[3], "spending cost of member (0, 0):");
    assert!(other[4..7].iter().all(|l| l.starts_with("  ")), "{other:?}");
    assert_eq!(other[7], "the policy has 2 keys");
    assert_eq!(s.checklist[0], "closing checklist:");
    assert!(s.checklist.len() > 1);
    assert_eq!(s.mk_note, create::MK_ENCODE_NOTE);
    // C9-16 row 8: no end note (C9-3 item 7).
    assert!(!format!("{s:?}").contains("Create ends here"));
}

#[test]
fn step5_kit_cards_executor() {
    use create::kits::{Tile, TileKind};
    let tile = |kind: TileKind, mark: &str| Tile {
        kind,
        mark: mark.to_owned(),
    };
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let mut m = example();
    let ben = m.people()[1];
    let eve = m.add_person();
    m.tick_role(eve, Role::Helper, true);
    m.set_person_name(eve, "Eve");
    m.set_person_heir_card(ben, HeirCard::Executor(Some(eve)));
    m.edit_key(0, REC0);
    m.edit_key(1, REC1);
    mint(&mut m, &mut node, &sc, &api);
    let s = m.step5().expect("minted");
    assert_eq!(s.total.as_deref(), Some("Plates to engrave: 7"));
    let [ann, ben, eve] = &s.cards[..] else {
        panic!("{:?}", s.cards)
    };
    assert_eq!(ann.plates, "3 plates");
    assert_eq!(
        ann.count_line,
        "3 plates: the Refugium plate; seed plate B; key plate for Ben's seed"
    );
    assert_eq!(ben.plates, "1 plate");
    assert_eq!(ben.tiles, [tile(TileKind::Seed, "C")]);
    assert!(!ben.sealed);
    assert_eq!(
        ben.no_card_line.as_deref(),
        Some("The Refugium plate and this heir's key plates are in Eve's kit.")
    );
    assert_eq!(ben.count_line, "1 plate: seed plate C");
    assert_eq!(eve.title, "Eve's kit");
    assert_eq!(eve.role_line, "Executor · helper1 in mr's text");
    assert_eq!(
        eve.tiles,
        [
            tile(TileKind::Card, "◊"),
            tile(TileKind::Key, "B"),
            tile(TileKind::Key, "C")
        ]
    );
    assert_eq!(
        eve.count_line,
        "3 plates: the Refugium plate; key plates for Ann's seed, Ben's seed"
    );
    let shared = |notes: &[String]| {
        notes.iter().any(|l| {
            l.starts_with("kit mk1 plate for seat @1: ")
                && l.ends_with("(kits creator, helper1: one plate each)")
        })
    };
    assert!(shared(&ann.notes), "Ann's notes: {:?}", ann.notes);
    assert!(shared(&eve.notes), "Eve's notes: {:?}", eve.notes);
    assert_eq!(
        ben.spoken,
        "Heir · heir1 in mr's text\nThe Refugium plate and this heir's key plates are in Eve's kit.\n1 \
         plate: seed plate C"
    );
}

#[test]
fn create_gating_order() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = CreateModel::new();
    assert_eq!(m.current_step(), 1);
    // Step 2 follows a refuge picked; step 3 follows a passing people gate, step 4 a passing refuges gate, step 5 the keys, step 6 only Minted.
    assert!(!m.step_open(2), "step 2 opens after step 1");
    assert!(!m.open_step(2));
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    assert!(m.step_open(2));
    assert!(!m.step_open(5), "step 5 opens after step 4");
    let mut m = owner_heir();
    assert!(m.step_open(3));
    assert!(m.open_step(3));
    assert!(m.open_step(4));
    assert!(!m.step_open(6), "step 6 only when Minted");
    m.edit_key(0, REC0);
    m.edit_key(1, REC1);
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.step_open(6));
    assert!(m.open_step(6));
    // No CHIPID or revision id is asked anywhere.
    for t in m.texts() {
        assert!(!t.contains("CHIPID"), "{t}");
        assert!(!t.to_lowercase().contains("revision id"), "{t}");
    }
}

#[test]
fn create_steps_6_to_9_gated() {
    // C9-16 row 1: with a Minted card and nothing ticked but step 6's card check (C9-3 item 7),
    // step 7 opens and steps 8 to 10 are locked with T-CE-40.
    let (mut m, _) = minted_example();
    assert!(!m.rail()[6].open, "step 7 waits for the card check");
    m.set_card_checked(true);
    let rail = m.rail();
    assert_eq!(rail.len(), 10);
    assert!(rail[6].open, "step 7");
    assert_eq!(rail[6].reason, None);
    for item in &rail[7..] {
        assert!(!item.open, "step {}", item.number);
        assert_eq!(item.reason.as_deref(), Some("Finish Engrave first."));
    }
    for n in 8..=10 {
        assert!(!m.open_step(n));
    }
    assert!(m.open_step(7));
}

#[test]
fn create_request_fields_exhaustive() {
    // Every field the steps do not set equals `CreateRequest::default()`'s
    // (UI §8.3 "Fields left at their default"). A new field fails to compile.
    let m = same_seed_fixture("2of3-heir");
    let d = CreateRequest::default();
    for (case, r) in [("Mint", m.mint_request(TIP)), ("path", m.path_request(TIP))] {
        let CreateRequest {
            template,
            template_preset: _,
            shapes,
            room,
            addendum_to,
            supersedes,
            replace,
            card,
            no_other_addenda,
            no_other_retired_cards,
            shape_flag_order,
            root,
            root_label_set_id,
            root_first_card,
            accept_grown_cosigner,
            root_record,
            root_letters,
            epochs,
            delta_blocks,
            delta_seconds,
            height,
            time,
            keys,
            round,
            sibling,
            sibling_keys,
            no_other_cards_on_these_paths: _,
            min_lead,
            accept_deadline,
            small_delta,
            accept_stub_mismatch,
            accept_tip,
            slots,
            preset: _,
            anchor_height,
            anchor_time,
            seat_map: _,
            word1,
            accept_typed_letter,
            same_seed,
            lockup_slot,
            lockup_no_window,
            reorder_slot,
            far_slot,
            open_slot,
            accept_set_end,
            accept_anchor,
            own_wallet,
            check_all_epochs,
            role: _,
            heir_card: _,
            seeds,
            passphrase,
            accept_12_word,
            no_fingerprints,
            horizon,
            min_deposit,
            bundle_card,
            bundle_account,
            hot_child,
            hot,
            hot_on,
            hot_record,
            hot_key,
            hot_parent_passphrase,
            hot_parent_fp,
            retire_child,
            first_hot_child,
            compromised,
            hot_cold_seed,
            heir_holds_hot_path,
            card_order,
            key_owner,
            grown,
            accept_late_unlock,
            accept_disproved_card,
        } = &r;
        assert_eq!(*template, d.template, "{case}");
        // The plane carries its refuges in a shapes file (RW-1); the Template had none.
        assert!(shapes.is_some() && d.shapes.is_none(), "{case}");
        assert_eq!(*room, d.room, "{case}");
        assert_eq!(*addendum_to, d.addendum_to, "{case}");
        assert_eq!(*supersedes, d.supersedes, "{case}");
        assert_eq!(*replace, d.replace, "{case}");
        assert_eq!(*card, d.card, "{case}");
        assert_eq!(*no_other_addenda, d.no_other_addenda, "{case}");
        assert_eq!(*no_other_retired_cards, d.no_other_retired_cards, "{case}");
        assert_eq!(*shape_flag_order, d.shape_flag_order, "{case}");
        assert_eq!(*root, d.root, "{case}");
        assert_eq!(*root_label_set_id, d.root_label_set_id, "{case}");
        assert_eq!(*root_first_card, d.root_first_card, "{case}");
        assert_eq!(*root_record, d.root_record, "{case}");
        assert_eq!(*accept_grown_cosigner, d.accept_grown_cosigner, "{case}");
        assert!(!*accept_grown_cosigner, "{case}");
        assert_eq!(*accept_disproved_card, d.accept_disproved_card, "{case}");
        assert!(accept_disproved_card.is_empty(), "{case}");
        assert_eq!(*root_letters, d.root_letters, "{case}");
        assert_eq!(*epochs, d.epochs, "{case}");
        assert_eq!(*delta_blocks, d.delta_blocks, "{case}");
        assert_eq!(*delta_seconds, d.delta_seconds, "{case}");
        assert_eq!(*height, Some(TIP_HEIGHT), "{case}: the tip is set");
        assert_eq!(*time, Some(TIP_TIME), "{case}: the tip is set");
        assert_eq!(keys.keys_file, d.keys.keys_file, "{case}");
        assert_eq!(*round, d.round, "{case}");
        assert_eq!(*sibling, d.sibling, "{case}");
        assert_eq!(*sibling_keys, d.sibling_keys, "{case}");
        assert_eq!(*min_lead, d.min_lead, "{case}");
        assert_eq!(*min_lead, 30, "{case}");
        assert_eq!(*accept_deadline, d.accept_deadline, "{case}");
        assert_eq!(*small_delta, d.small_delta, "{case}");
        assert_eq!(*accept_stub_mismatch, d.accept_stub_mismatch, "{case}");
        assert_eq!(*accept_tip, d.accept_tip, "{case}");
        assert_eq!(*slots, d.slots, "{case}");
        assert_eq!(*anchor_height, d.anchor_height, "{case}");
        assert_eq!(*anchor_time, d.anchor_time, "{case}");
        assert_eq!(*word1, d.word1, "{case}");
        assert_eq!(*accept_typed_letter, d.accept_typed_letter, "{case}");
        // The four consents: unset until ticked.
        assert_eq!(*same_seed, d.same_seed, "{case}");
        assert_eq!(*lockup_slot, d.lockup_slot, "{case}");
        assert_eq!(*lockup_no_window, d.lockup_no_window, "{case}");
        assert_eq!(*reorder_slot, d.reorder_slot, "{case}");
        assert_eq!(*far_slot, d.far_slot, "{case}");
        assert_eq!(*open_slot, d.open_slot, "{case}");
        assert_eq!(*accept_set_end, d.accept_set_end, "{case}");
        assert_eq!(*accept_anchor, d.accept_anchor, "{case}");
        assert_eq!(*own_wallet, d.own_wallet, "{case}");
        assert_eq!(*check_all_epochs, d.check_all_epochs, "{case}");
        assert_eq!(seeds.seeds, d.seeds.seeds, "{case}");
        assert_eq!(seeds.seed_language, d.seeds.seed_language, "{case}");
        assert_eq!(
            seeds.accept_seed_language, d.seeds.accept_seed_language,
            "{case}"
        );
        assert_eq!(*passphrase, d.passphrase, "{case}");
        assert_eq!(*accept_12_word, d.accept_12_word, "{case}");
        assert_eq!(*no_fingerprints, d.no_fingerprints, "{case}");
        assert_eq!(*horizon, d.horizon, "{case}");
        assert_eq!(*min_deposit, d.min_deposit, "{case}");
        assert_eq!(*bundle_card, d.bundle_card, "{case}");
        assert_eq!(*bundle_account, d.bundle_account, "{case}");
        assert_eq!(*hot_child, d.hot_child, "{case}");
        assert_eq!(*hot, d.hot, "{case}");
        assert_eq!(*hot_on, d.hot_on, "{case}");
        assert_eq!(*hot_record, d.hot_record, "{case}");
        assert_eq!(*hot_key, d.hot_key, "{case}");
        assert_eq!(*hot_parent_passphrase, d.hot_parent_passphrase, "{case}");
        assert_eq!(*hot_parent_fp, d.hot_parent_fp, "{case}");
        assert_eq!(*retire_child, d.retire_child, "{case}");
        assert_eq!(*first_hot_child, d.first_hot_child, "{case}");
        assert_eq!(*compromised, d.compromised, "{case}");
        assert_eq!(*hot_cold_seed, d.hot_cold_seed, "{case}");
        assert_eq!(*heir_holds_hot_path, d.heir_holds_hot_path, "{case}");
        assert_eq!(*card_order, d.card_order, "{case}");
        assert_eq!(*key_owner, d.key_owner, "{case}");
        assert_eq!(*grown, d.grown, "{case}");
        assert!(grown.is_empty(), "{case}");
        assert_eq!(*accept_late_unlock, d.accept_late_unlock, "{case}");
        assert!(!*accept_late_unlock, "{case}");
    }
}

#[test]
fn create_network_signet() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    api.gate_same_seed();
    let mut m = example();
    open_step3(&mut m, &node, &api);
    mint(&mut m, &mut node, &sc, &api);
    let mut m2 = same_seed_fixture("2of3-heir");
    mint(&mut m2, &mut node, &sc, &api);
    tick_at(&mut m2, Consent::SameSeed, &mut node, &sc, &api, TIP);
    let calls = api.calls();
    assert_eq!(calls.len(), 4);
    assert!(
        calls.iter().all(|c| c.network == MrNetwork::Signet),
        "{calls:?}"
    );
    // The events the scripted Core saw: one tip read per Mint, nothing else.
    let reads = sc
        .events()
        .iter()
        .skip(4)
        .filter(|e| {
            matches!(
                e,
                Event::Call {
                    method: Method::GetBlockchainInfo,
                    ..
                }
            )
        })
        .count();
    assert_eq!(reads, 3);
}

/// STOP 1 (PROVISIONAL, option A): while the node is not Synced, a consent
/// tick takes Mint's gate: disabled with Mint's waits text, and pressing it
/// records no consent and makes no call (FOLLOWUPS gui-plan-d24-r1 tests M-1,
/// case (d)).
#[test]
fn stop_1_tick_waits_when_not_synced() {
    let api = Recorder::default();
    api.gate_same_seed();
    let (mut node, sc) = connected(100);
    let mut m = same_seed_fixture("2of3-heir");
    mint(&mut m, &mut node, &sc, &api);
    assert_eq!(m.mint_shown().unwrap().lead(), [SAME_SEED_LINE]);
    // Row R1 to a fake Balance read: Node not reachable.
    balance_read_fails(&mut node, &sc, Failure::Http { status: 401 });
    let made = api.calls().len();
    let core_calls = sc.calls().len();
    let want = waits("Node not reachable");
    let offers = m.consent_offers(&node);
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].consent, Consent::SameSeed);
    assert!(!offers[0].ticked);
    assert!(!offers[0].gate.enabled);
    assert_eq!(offers[0].gate.reason.as_deref(), Some(want.as_str()));
    match m.begin_consent(Consent::SameSeed, &mut node) {
        Ok(_) => panic!("the tick ran while the node is not Synced"),
        Err(g) => assert_eq!(g.reason.as_deref(), Some(want.as_str())),
    }
    assert!(!m.consent_ticked(Consent::SameSeed), "no consent recorded");
    assert!(!m.mint_request(TIP).same_seed);
    assert_eq!(api.calls().len(), made, "no api::create");
    assert_eq!(sc.calls().len(), core_calls, "no Core call");
    // A Connect gives Synced: the tick is enabled again.
    let sc2 = ScriptedCore::new().synced_but(
        NOW,
        Method::GetBlockchainInfo,
        tip_reply(100, TIP_TIME as u64),
    );
    connect(&mut node, &sc2);
    assert!(m.consent_offers(&node)[0].gate.enabled);
}

/// STOP 2 (switched by Brian 2026-10-20 to A′; spec [D24-E3]): an untick,
/// or Advanced to Guided that drops a ticked consent, keeps a Minted card
/// (step 5 and the key fields too); Save waits, with its text, until every
/// consent the card was minted under is ticked again, and the re-tick makes
/// no Mint job (no Core call, no `api::create`).
#[test]
fn stop_2_untick_keeps_card_save_waits() {
    const WAITS: &str = "Tick the consent again to save this Refugium.";
    // In Guided (ratification batch item 34, erratum D24-E12).
    const WAITS_GUIDED: &str =
        "Switch to Advanced and tick the consent again to save this Refugium.";
    assert_eq!(create::SAVE_WAITS_CONSENT, WAITS);
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    api.gate_same_seed();
    let minted_under_tick = |node: &mut Node| {
        let mut m = same_seed_fixture("2of3-heir");
        mint(&mut m, node, &sc, &api);
        tick_at(&mut m, Consent::SameSeed, node, &sc, &api, TIP);
        assert_eq!(m.minted().unwrap().set_id, "feebc72efa90662a");
        assert!(m.open_step(6));
        let g = m.save_gate();
        assert!(g.enabled, "Save enabled once minted: {:?}", g.reason);
        assert_eq!(g.reason, None);
        m
    };
    let retick = |m: &mut CreateModel, node: &mut Node| {
        let mut core = sc.clone();
        big(|| m.tick_consent(Consent::SameSeed, node, &mut core, &CLOCK, &api)).unwrap();
    };
    let dir = scratch("stop_2_untick_keeps_card_save_waits");
    // (a) The untick.
    let mut m = minted_under_tick(&mut node);
    let keys = m.keys_values();
    assert_eq!(keys.len(), 4);
    let (mr_calls, core_calls) = (api.calls().len(), sc.calls().len());
    m.untick_consent(Consent::SameSeed);
    assert!(!m.consent_ticked(Consent::SameSeed));
    assert_eq!(
        m.minted().map(|v| v.set_id.as_str()),
        Some("feebc72efa90662a"),
        "(a) the card is kept"
    );
    assert!(m.step5().is_some(), "(a) step 5 kept");
    assert!(m.step_open(6), "(a) step 6 open");
    assert_eq!(m.current_step(), 6, "(a) the step shown is kept");
    assert_eq!(m.keys_values(), keys, "(a) key fields kept");
    let g = m.save_gate();
    assert!(!g.enabled, "(a) Save waits");
    assert_eq!(g.reason.as_deref(), Some(WAITS), "(a)");
    let path = dir.join("a.txt");
    assert_eq!(m.save(&path, false), SaveResult::Waits, "(a)");
    assert!(!path.exists(), "(a) nothing written");
    assert!(m.needs_close_question(), "(a) the card is not saved");
    assert!(
        !m.mint_request(TIP).same_seed,
        "(a) the next Mint has no consent"
    );
    // The re-tick: Save enabled again, and no Mint job.
    retick(&mut m, &mut node);
    assert!(m.consent_ticked(Consent::SameSeed), "(a) re-ticked");
    let g = m.save_gate();
    assert!(g.enabled, "(a) Save enabled again: {:?}", g.reason);
    assert_eq!(g.reason, None, "(a)");
    assert_eq!(api.calls().len(), mr_calls, "(a) no api::create");
    assert_eq!(sc.calls().len(), core_calls, "(a) no Core call");
    assert!(node.running().is_none(), "(a) no job");
    assert_eq!(m.minted().unwrap().set_id, "feebc72efa90662a", "(a)");
    assert_eq!(m.save(&path, false), SaveResult::Saved, "(a)");
    // (b) Advanced to Guided on `2of3-heir`, slot table `none`: the tick
    // drops with no step 1 change; returning to Advanced and ticking
    // restores Save.
    let mut m = minted_under_tick(&mut node);
    let (mr_calls, core_calls) = (api.calls().len(), sc.calls().len());
    m.set_level(Level::Guided);
    assert_eq!(m.preset(), Some("2of3-heir"));
    assert!(!m.consent_ticked(Consent::SameSeed));
    assert_eq!(
        m.minted().map(|v| v.set_id.as_str()),
        Some("feebc72efa90662a"),
        "(b) the card is kept"
    );
    assert!(m.step_open(6), "(b) step 6 open");
    assert_eq!(m.current_step(), 6, "(b)");
    assert_eq!(m.keys_values(), keys, "(b) key fields kept");
    let g = m.save_gate();
    assert!(!g.enabled, "(b) Save waits");
    assert_eq!(g.reason.as_deref(), Some(WAITS_GUIDED), "(b)");
    m.set_level(Level::Advanced);
    let g = m.save_gate();
    assert!(!g.enabled, "(b) still waits in Advanced before the tick");
    assert_eq!(g.reason.as_deref(), Some(WAITS), "(b)");
    let offers = m.consent_offers(&node);
    assert_eq!(offers.len(), 1, "(b)");
    assert_eq!(offers[0].consent, Consent::SameSeed, "(b)");
    assert!(!offers[0].ticked, "(b)");
    retick(&mut m, &mut node);
    let g = m.save_gate();
    assert!(g.enabled, "(b) Save enabled again: {:?}", g.reason);
    assert_eq!(api.calls().len(), mr_calls, "(b) no api::create");
    assert_eq!(sc.calls().len(), core_calls, "(b) no Core call");
    assert_eq!(m.minted().unwrap().set_id, "feebc72efa90662a", "(b)");
    // (c) Advanced to Guided that drops no tick and changes no step 1 field
    // changes nothing: the card stays and Save is enabled.
    let mut m = example();
    m.set_level(Level::Advanced);
    mint(&mut m, &mut node, &sc, &Recorder::default());
    assert!(m.open_step(6));
    m.set_level(Level::Guided);
    assert_eq!(m.minted().unwrap().set_id, "881b843e8775d317", "(c)");
    assert!(m.step_open(6), "(c)");
    assert!(m.save_gate().enabled, "(c)");
}

/// STOP 4 (BOUND, option A): the unticked sibling box is an answer: step 2
/// is complete without the tick (mr's refusal then stands:
/// `create_step2_sibling_list`).
#[test]
fn stop_4_unticked_sibling_is_an_answer() {
    let mut m = owner_heir();
    ask_other_cards(&mut m);
    m.set_sibling_tick(false);
    assert!(m.people_gate().enabled);
    assert!(m.open_step(4));
    m.set_sibling_tick(true);
    assert!(m.people_gate().enabled);
}

// ---- H-14: the Mint button reads Minted until a change needs a new mint -------------

#[test]
fn h14_minted_button_reads_minted_and_is_disabled() {
    use create::BarButton;
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let mut m = example();
    assert!(m.open_step(5));
    mint(&mut m, &mut node, &sc, &api);
    let bar = m.action_bar(&node);
    assert_eq!(
        bar.mint_secondary,
        Some(BarButton {
            label: "Minted".to_owned(),
            opens: None,
            enabled: false
        })
    );
    assert_eq!(
        bar.reason.as_deref(),
        Some("Minted. Change the setup to mint again.")
    );
}

#[test]
fn h14_invalidating_edit_returns_mint_enabled() {
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let mut m = example();
    assert!(m.open_step(5));
    mint(&mut m, &mut node, &sc, &api);
    m.edit_key(1, "x");
    m.edit_key(1, REC1);
    assert!(m.minted().is_none());
    assert!(m.open_step(5));
    let bar = m.action_bar(&node);
    let p = bar.primary.expect("primary");
    assert_eq!((p.label.as_str(), p.enabled), ("Mint", true));
    assert!(bar.mint_secondary.is_none());
}

#[test]
fn h14_non_invalidating_actions_keep_minted() {
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let mut m = example();
    assert!(m.open_step(5));
    mint(&mut m, &mut node, &sc, &api);
    m.toggle_details(create::Disclosure::Minted);
    let bar = m.action_bar(&node);
    let b = bar.mint_secondary.expect("Minted");
    assert_eq!((b.label.as_str(), b.enabled), ("Minted", false));
    let dir = scratch("h14-save");
    assert_eq!(m.save(&dir.join("card.txt"), false), SaveResult::Saved);
    let bar = m.action_bar(&node);
    let b = bar.mint_secondary.expect("Minted after Save");
    assert_eq!((b.label.as_str(), b.enabled), ("Minted", false));
}

#[test]
fn h14_a_consent_unticked_since_the_mint_needs_a_new_mint() {
    let api = Recorder::default();
    api.gate_same_seed();
    let (mut node, sc) = connected(100);
    let mut m = same_seed_fixture("2of3-heir");
    mint(&mut m, &mut node, &sc, &api);
    tick_at(&mut m, Consent::SameSeed, &mut node, &sc, &api, TIP);
    assert!(m.minted().is_some());
    assert!(m.open_step(5));
    let b = m.action_bar(&node).mint_secondary.expect("button");
    assert_eq!((b.label.as_str(), b.enabled), ("Minted", false));
    m.untick_consent(Consent::SameSeed);
    let b = m.action_bar(&node).mint_secondary.expect("button");
    assert_eq!((b.label.as_str(), b.enabled), ("Mint", true));
    // The re-Mint is refused; the card is kept and Mint stays offered.
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.refused().is_some());
    let b = m.action_bar(&node).mint_secondary.expect("button");
    assert_eq!((b.label.as_str(), b.enabled), ("Mint", true));
}

#[test]
fn h14_a_refused_re_mint_keeps_mint_offered_after_a_retick() {
    let api = Recorder::default();
    api.gate_same_seed();
    let (mut node, sc) = connected(100);
    let mut m = same_seed_fixture("2of3-heir");
    mint(&mut m, &mut node, &sc, &api);
    tick_at(&mut m, Consent::SameSeed, &mut node, &sc, &api, TIP);
    m.untick_consent(Consent::SameSeed);
    mint(&mut m, &mut node, &sc, &api);
    assert!(m.refused().is_some());
    // Re-ticking runs no job: the consent clause is quiet, the refusal still stands.
    tick_at(&mut m, Consent::SameSeed, &mut node, &sc, &api, TIP);
    assert!(m.refused().is_some());
    assert!(m.open_step(5));
    let b = m.action_bar(&node).mint_secondary.expect("button");
    assert_eq!((b.label.as_str(), b.enabled), ("Mint", true));
}

#[allow(dead_code)]
#[path = "support/port_compat.rs"]
mod port_compat;
use port_compat::PortCompat as _;
