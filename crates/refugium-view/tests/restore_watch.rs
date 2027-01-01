//! Plan lane D23, D23-5, `restore_watch.rs`: Restore step 6's watching,
//! "One setup per session", the elapsed-time display and the inputs every
//! job disables (UI spec §12.1, §4.2.1), over a scripted Core (plan "Test
//! seams"), with step 5 on the real `api::verify` and `api::export`.
//!
//! The model is `refugium_view::restore`; each test drives it as the screens
//! do and reads back what step 6 shows. A run with no reply held runs on the
//! test's thread; a run whose reply a test holds open runs on its own thread
//! (`watch_support::Live`), its progress fed to the model by hand.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod watch_support;

use std::sync::Mutex;
use std::time::Duration;

use mr_codec::api::{self, ExportRequest, Io, Network as MrNetwork, Outcome, VerifyRequest};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::{Event, ScriptedCore};
use refugium_node::job::JobKind;
use refugium_node::node::Node;
use refugium_view::create::{Consent, Level};
use refugium_view::restore::{self, Amounts, RestoreApi, RestoreModel, Step6State};
use serde_json::Value;
use watch_support::*;

fn labels(s: &restore::Step6) -> Vec<&'static str> {
    s.actions.iter().map(|a| a.label).collect()
}

// ---- the name, the session's setup -------------------------------------------------

#[test]
fn watch_item1_name() {
    assert_eq!(restore::wallet_name(SET_ID), N);
    assert_eq!(restore::wallet_name(OTHER_ID), OTHER_N);
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    let before = sc.events().len();
    script_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
    assert_eq!(m.kept(&node).unwrap().wallet, N);
    // The name is this program's own: every call is on the node, and none carries it.
    for e in events_from(&sc, before) {
        match &e {
            Event::Call { wallet, params, .. } => {
                assert_eq!(wallet, &None, "{e:?}");
                assert!(
                    !Value::from(params.clone()).to_string().contains(N),
                    "{e:?}"
                );
            }
            Event::CookieCheck => {}
            _ => panic!("{e:?}"),
        }
    }
}

/// The first run sets the session's setup, even when it ends before Watching; a Check sets none.
#[test]
fn watch_reading_sets_session_setup() {
    let other = SetApi::other(2);
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    assert_eq!(m.session_setup(), None, "a Check sets none");
    script_failing(
        &sc,
        Method::GetDescriptorActivity,
        Failure::Rpc {
            code: -1,
            message: "no".into(),
        },
    );
    watch(&mut m, &mut node, &sc);
    sc.clear();
    assert_eq!(
        m.step6(&node, Duration::ZERO).state,
        Step6State::CoreRefused
    );
    assert_eq!(m.session_setup(), Some(SET_ID));
    // Another setup's Check is now refused "Watch this Refugium" (row E29).
    check_other(&mut m, &mut node, &sc, &other);
    assert!(!m.watch_gate(&node).enabled);

    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    assert_eq!(m.session_setup(), None, "a Check sets none");
    check_other(&mut m, &mut node, &sc, &other);
    let g = m.watch_gate(&node);
    assert!(g.enabled, "another set id may be watched: {:?}", g.reason);
    watched(&mut m, &mut node);
    assert_eq!(m.session_setup(), Some(OTHER_ID));
}

// ---- item 8 ---------------------------------------------------------------------

#[test]
fn watch_item8_watching() {
    let (m, node, _sc) = watching();
    let s = m.step6(&node, Duration::ZERO);
    assert_eq!(s.state, Step6State::Watching);
    assert!(s.continue_enabled, "Continue opens §12.2");
    assert_eq!(labels(&s), ["Read the chain again"]);
    assert!(s.elapsed.is_empty());
    assert_eq!(m.amounts(&node), Amounts::Watching);
}

/// `api::export`'s `height` and `time` per call; the real mr answers.
#[derive(Default)]
struct Heights(Mutex<Vec<(Option<u32>, Option<u32>)>>);

impl RestoreApi for Heights {
    fn verify(&self, req: VerifyRequest, network: MrNetwork, io: &mut dyn Io) -> Outcome<()> {
        api::verify(req, network, io)
    }
    fn export(
        &self,
        req: ExportRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Vec<mr_codec::api::WatchDescriptor>> {
        self.0.lock().unwrap().push((req.height, req.time));
        api::export(req, network, io)
    }
}

#[test]
fn watch_each_session_current_tip() {
    // Session 1 at 324,700.
    let api = Heights::default();
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_at(&mut m, &mut node, &sc, &api, TIP_HEIGHT);
    watched(&mut m, &mut node);
    // Session 2 (a new model and a new Connect) at 324,701: steps 5 and 6 run
    // again at that tip.
    let (mut node2, sc2) = connected();
    let mut m2 = restore_set();
    check_at(&mut m2, &mut node2, &sc2, &api, TIP_HEIGHT + 1);
    assert_eq!(
        *api.0.lock().unwrap(),
        [
            (Some(324_700), Some(TIP_TIME as u32)),
            (Some(324_701), Some(TIP_TIME as u32))
        ]
    );
    let before = sc2.calls().len();
    script_run(&sc2);
    watch(&mut m2, &mut node2, &sc2);
    assert!(
        calls_from(&sc2, before).contains(&Method::GetDescriptorActivity),
        "step 6 runs again"
    );
    assert_eq!(m2.step6(&node2, Duration::ZERO).state, Step6State::Watching);
}

// ---- the inputs each job disables ---------------------------------------------------

/// Step 5 Checked and the latest run at "Bitcoin Core refused" (kept results).
fn at_core_refused(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    check(m, node, sc);
    end_run(m, node, sc, "Core refused");
    assert_eq!(m.step6(node, Duration::ZERO).state, Step6State::CoreRefused);
}

fn assert_gates(
    case: &str,
    m: &RestoreModel,
    c: &refugium_view::create::CreateModel,
    node: &Node,
    line: Option<&str>,
) {
    let gates = [
        ("Restore's Check", m.check_gate(node)),
        ("Watch this Refugium", m.watch_gate(node)),
        ("Go on and Retry", m.again_gate(node)),
        ("Restore steps 2 to 4's fields", m.inputs_gate(node)),
        ("Create's Mint", c.mint_gate(node)),
        (
            "step 4's consent tick",
            c.consent_offers(node)[0].gate.clone(),
        ),
    ];
    match line {
        Some(line) => {
            assert!(
                !node.can_connect(),
                "{case}: the Node screen's Connect and every Retry"
            );
            assert_eq!(
                node.job_line(),
                Some(line),
                "{case}: the Node screen's fields"
            );
            for (what, g) in gates {
                assert!(!g.enabled, "{case}: {what} enabled");
                assert_eq!(g.reason.as_deref(), Some(line), "{case}: {what}'s line");
            }
        }
        None => {
            assert!(node.can_connect(), "{case}: Connect");
            assert_eq!(node.job_line(), None, "{case}: the fields");
            for (what, g) in gates {
                assert!(g.enabled, "{case}: {what} {:?}", g.reason);
            }
        }
    }
}

#[test]
fn run_inputs_disabled_per_job() {
    // Step 5 Checked, the latest run at "Core refused" (kept results), and
    // Create's example ready to mint with a consent tick offered.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    at_core_refused(&mut m, &mut node, &sc);
    let mut c = create_example();
    c.set_level(Level::Advanced);
    // A tick recorded, its Mint job given back (it never ran).
    let call = c
        .begin_consent(Consent::SameSeed, &mut node)
        .unwrap()
        .unwrap();
    call.abandon(&mut node);
    assert_eq!(c.consent_offers(&node).len(), 1);
    assert_gates("no job", &m, &c, &node, None);

    for kind in JobKind::ALL {
        let case = format!("{kind:?} runs");
        let line = kind.line();
        match kind {
            JobKind::Connect => {
                let t = node.begin_connect(&resolve).unwrap();
                assert_gates(&case, &m, &c, &node, Some(line));
                node.abandon(t);
                // Row E25 cleared steps 5 and 6's results: Check and run again.
                at_core_refused(&mut m, &mut node, &sc);
            }
            JobKind::Check => {
                let call = m.begin_check(&mut node).unwrap();
                assert_gates(&case, &m, &c, &node, Some(line));
                let mut core = sc.clone();
                sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
                let done = big(|| restore::run_check(call, &mut core, &CLOCK, &restore::RealApi));
                m.finish_check(&mut node, done);
                sc.clear();
            }
            JobKind::Run => {
                let (go, live) = held_run(&mut m, &mut node, &sc, 0, |m, n| m.begin_again(n));
                assert_gates(&case, &m, &c, &node, Some(line));
                go.send(()).unwrap();
                live.finish(&mut m, &mut node, Duration::ZERO);
                sc.clear();
                assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
                at_core_refused(&mut m, &mut node, &sc);
            }
            JobKind::Mint => {
                let call = c.begin_mint(&mut node).unwrap();
                assert_gates(&case, &m, &c, &node, Some(line));
                call.abandon(&mut node);
            }
            _ => {
                let t = node.begin_job(kind).unwrap();
                assert_gates(&case, &m, &c, &node, Some(line));
                node.abandon(t);
            }
        }
        assert_gates(&format!("after {kind:?}"), &m, &c, &node, None);
    }
}

// ---- the elapsed-time display ---------------------------------------------------------

#[test]
fn elapsed_display_text() {
    // From the first blocks read; none before them.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    let (go, live) = held_run(&mut m, &mut node, &sc, 0, |m, n| m.begin_watch(n));
    assert!(
        m.step6(&node, secs(100)).elapsed.is_empty(),
        "none before the first blocks are read"
    );
    go.send(()).unwrap();
    live.finish(&mut m, &mut node, secs(300));
    sc.clear();
    assert!(
        m.step6(&node, secs(300)).elapsed.is_empty(),
        "gone at the end"
    );

    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    // `held_run` stamps the first blocks with 0.
    let (go, live) = held_run(&mut m, &mut node, &sc, 1, |m, n| m.begin_watch(n));
    for (s, h, mm) in [
        (0, 0, 0),
        (59, 0, 0),
        (61, 0, 1),
        (3_599, 0, 59),
        (3_600, 1, 0),
        (37_380, 10, 23),
    ] {
        assert_eq!(
            m.step6(&node, secs(s)).elapsed,
            elapsed(h, mm),
            "{s} s after the first blocks"
        );
    }
    go.send(()).unwrap();
    live.finish(&mut m, &mut node, secs(5000));
    let s = m.step6(&node, secs(5000));
    assert_eq!(s.state, Step6State::Watching);
    assert!(s.elapsed.is_empty(), "gone at row E13");
    assert!(!s.lines.iter().any(|l| l == KEEP_OPEN));
}

// ---- the title line's refuge names (architect-title-line-texts.md §1, W2, W7) --------

/// A finished setup's records for the restore set: card, digest, plates, seat
/// checks, and the optional kit notes and Create draft.
fn setup_records(
    kit_notes: Option<&str>,
    draft: Option<Vec<u8>>,
) -> Vec<refugium_view::saveload::format::Record> {
    use refugium_view::saveload::format::{
        KIND_CARD_DIGEST, KIND_CARD_TEXT, KIND_CREATE_DRAFT, KIND_KIT_NOTES, KIND_NETWORK,
        KIND_PLATE, KIND_SEAT_CHECK, Record,
    };
    let rec = |kind: u16, tier: u8, text: &str| Record {
        kind,
        tier,
        data: text.as_bytes().to_vec(),
    };
    let mut v = vec![rec(KIND_CARD_TEXT, 2, CARD), rec(KIND_CARD_DIGEST, 2, "")];
    v.push(rec(KIND_PLATE, 1, &format!("@0={PLATE0}")));
    v.push(rec(KIND_PLATE, 1, &format!("@1={PLATE1}")));
    v.push(rec(KIND_SEAT_CHECK, 1, SC0));
    v.push(rec(KIND_SEAT_CHECK, 1, SC1));
    v.push(rec(KIND_NETWORK, 2, "signet"));
    if let Some(n) = kit_notes {
        v.push(rec(KIND_KIT_NOTES, 2, n));
    }
    if let Some(d) = draft {
        v.push(Record {
            kind: KIND_CREATE_DRAFT,
            tier: 2,
            data: d,
        });
    }
    v
}

/// The kept results' refuge titles after Watch, on a fresh node.
fn kept_refuges(m: RestoreModel) -> (RestoreModel, Vec<String>) {
    let (m, node, _sc) = watching_model(m, check_fast);
    let refuges = m.kept(&node).unwrap().refuges;
    (m, refuges)
}

#[test]
fn setup_roles_known_only_for_a_preset_draft() {
    use refugium_view::create::CreateModel;
    // A Build my own draft: its one-key paths may be an emergency key, so the
    // words keep "or emergency key" (SPEC_preset_multi_role PM-1).
    let own = CreateModel::new();
    let mut m = RestoreModel::new();
    assert!(m.from_setup(&setup_records(None, Some(own.to_draft()))));
    let (_, refuges) = kept_refuges(m);
    assert_eq!(refuges, ["Owner and heir or emergency key"]);
    // A draft that does not load decides nothing: roles stay unknown.
    let mut m = RestoreModel::new();
    assert!(m.from_setup(&setup_records(None, Some(b"not a draft".to_vec()))));
    let (_, refuges) = kept_refuges(m);
    assert_eq!(refuges, ["Owner and heir or emergency key"]);
}

#[test]
fn a_loaded_draft_drops_the_setups_names_and_roles() {
    use refugium_view::create::CreateModel;
    let notes = "  refuge 0 \"Savings\" (shape 0, id 3f2a9c01): 1 spending path";
    let mut m = RestoreModel::new();
    let draft = CreateModel::new().to_draft();
    assert!(m.from_setup(&setup_records(Some(notes), Some(draft))));
    // A Restore draft carries neither the kit notes nor the Create draft: the
    // refuge parts are the words, roles unknown (D24-E38).
    let saved = m.to_draft();
    assert!(m.from_draft(&saved));
    let (_, refuges) = kept_refuges(m);
    assert_eq!(refuges, ["Owner and heir or emergency key"]);
}

// ---- restored from 12e93ea5 (RW-1 port) ----

#[test]
fn setup_names_reach_kept() {
    use refugium_view::create::CreateModel;
    // A finished setup whose kit notes name refuge 0: its name.
    let notes = "  refuge 0 \"Savings\" (shape 0, id 3f2a9c01): 1 spending path";
    let mut m = RestoreModel::new();
    assert!(m.from_setup(&setup_records(Some(notes), None)));
    let (mut m, refuges) = kept_refuges(m);
    assert_eq!(refuges, ["Savings"]);
    // A card edit drops the name; roles are not known: the words, W-a.
    assert!(!m.edit_card(""));
    assert!(!m.edit_card(CARD));
    let (_, refuges) = kept_refuges(m);
    assert_eq!(refuges, ["Owner and heir or emergency key"]);
    // W7: a preset-made finished setup with no names: its shape in words,
    // the heirs' own (S-W2 (a)).
    let mut m = RestoreModel::new();
    let mut preset_made = CreateModel::new();
    assert!(preset_made.start_toggle_preset("owner-heir").is_ok());
    let draft = preset_made.to_draft();
    assert!(m.from_setup(&setup_records(None, Some(draft))));
    let (mut m, refuges) = kept_refuges(m);
    // RW-1 (SH-1a): a Shape has no preset entry, so no draft knows its roles (restore/draft.rs
    // sets roles_known false): the words of the unknown-roles case, not "Owner and heir".
    assert_eq!(refuges, ["Owner and heir or emergency key"]);
    assert!(!m.edit_card(""));
    assert!(!m.edit_card(CARD));
    let (_, refuges) = kept_refuges(m);
    assert_eq!(refuges, ["Owner and heir or emergency key"]);
}

#[test]
fn signet_setup_requires_one_explicit_network() {
    use refugium_view::saveload::format::{KIND_NETWORK, Record};
    assert!(refugium_node::node::Network::signet().bind_session());
    let mut records = setup_records(None, None);
    assert!(RestoreModel::new().from_setup(&records));
    records.retain(|r| r.kind != KIND_NETWORK);
    for markers in [
        vec![],
        vec!["unknown"],
        vec!["main"],
        vec!["testnet4"],
        vec!["signet", "signet"],
        vec!["signet", "main"],
    ] {
        let mut case = records.clone();
        case.extend(markers.iter().map(|chain| Record {
            kind: KIND_NETWORK,
            tier: 2,
            data: chain.as_bytes().to_vec(),
        }));
        assert!(!RestoreModel::new().from_setup(&case), "{markers:?}");
    }
}
