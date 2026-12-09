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
}

impl Recorder {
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
