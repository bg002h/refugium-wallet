//! MOH (minimal owner-heir journey), owner restore rows of the view model:
//! R2 (W11), R3 (W12), R4's birth core (W8) and the Watch (W13, W14).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::path::PathBuf;

use refugium_node::birth::{h_of_t, median_time_at};
use refugium_node::core::{Core, CoreFactory, Failure, Method};
use refugium_node::discover::{self, Candidate, Discovery};
use refugium_node::fake::{ScriptedCore, synced_chain_info};
use refugium_node::node::{Clock, Network, Node, NodeState, NodeValues};
use refugium_view::create::RailStatus;
use refugium_view::restore::RestoreModel;
use refugium_view::restore::birth::{Birth, BirthCode, BirthError};
use refugium_view::restore::r2::{R2Page, R2Row};
use support::{CARD, PLATE0, PLATE1, SC0, SC1};

#[allow(dead_code)]
mod support;

const NOW: u64 = 1_790_986_000;
const SIGNET_GENESIS: &str = "00000008819873e925422c1ff0f99f7cc9bbb232af63a077a480a3633bee1ef6";

struct FixedClock;
impl Clock for FixedClock {
    fn now(&self) -> u64 {
        NOW
    }
}

fn resolve() -> PathBuf {
    PathBuf::from("/nonexistent/signet/.cookie")
}

fn cand(folder: &str, port: u16) -> Candidate {
    Candidate {
        cookie_file: PathBuf::from(format!("{folder}/signet/.cookie")),
        port,
        data_folder: PathBuf::from(folder),
    }
}

/// A fake node: its chain, its genesis block, and whether it is synced.
struct Fake {
    chain: &'static str,
    genesis: &'static str,
    synced: bool,
}

fn script(f: &Fake) -> ScriptedCore {
    let sc = ScriptedCore::new();
    sc.cookie("__cookie__:aaaa");
    sc.reply(
        Method::GetNetworkInfo,
        serde_json::json!({ "version": 310_100, "subversion": "/Satoshi:31.1.0/" }),
    );
    let mut info = synced_chain_info(NOW);
    info["chain"] = serde_json::json!(f.chain);
    if !f.synced {
        info["blocks"] = serde_json::json!(100);
        info["initialblockdownload"] = serde_json::json!(true);
    }
    sc.reply(Method::GetBlockchainInfo, info);
    if f.synced && f.chain == "signet" {
        sc.reply(Method::ListWallets, serde_json::json!([]));
    }
    if f.chain == "signet" {
        sc.reply(Method::GetBlockHash, serde_json::json!(f.genesis));
    }
    sc
}

/// A factory that answers each candidate (by its cookie file) from its own script.
fn fleet(nodes: &[(&Candidate, Fake)]) -> Box<CoreFactory> {
    let mut by: HashMap<PathBuf, ScriptedCore> = HashMap::new();
    for (c, f) in nodes {
        by.insert(c.cookie_file.clone(), script(f));
    }
    Box::new(move |v: &NodeValues| -> Box<dyn Core + Send> {
        match by.get(&v.cookie_file) {
            Some(sc) => Box::new(sc.clone()),
            None => Box::new(ScriptedCore::new()),
        }
    })
}

fn good() -> Fake {
    Fake {
        chain: "signet",
        genesis: SIGNET_GENESIS,
        synced: true,
    }
}

#[test]
fn moh_r2_connects_alone_lists_several_drops_other_chain() {
    let net = Network::signet();
    let (a, b, c, d) = (
        cand("/a", 38332),
        cand("/b", 38333),
        cand("/c", 38334),
        cand("/d", 38335),
    );

    // One synced node: connected alone, R2 passed by, the rail shows Node done.
    let make = fleet(&[(&a, good())]);
    let found = discover::discover(net, std::slice::from_ref(&a), &*make, &FixedClock);
    assert!(matches!(found, Discovery::One(_)), "{found:?}");
    let mut node = Node::new(net, resolve());
    let mut m = RestoreModel::new();
    m.apply_discovery(&mut node, net, found);
    assert_eq!(node.state(), &NodeState::Synced);
    assert_eq!(m.current_step(), 2);
    assert_eq!(m.rail_status(&node, 1), RailStatus::Done);
    // Back reaches R2, showing it connected.
    assert!(m.back());
    assert_eq!(m.current_step(), 1);
    assert_eq!(m.r2_page(&node), R2Page::Connected);

    // A testnet4 node, a custom signet (chain signet, another genesis) and a
    // node that does not answer are dropped: the one good node is connected alone.
    let make = fleet(&[
        (
            &a,
            Fake {
                chain: "testnet4",
                genesis: SIGNET_GENESIS,
                synced: true,
            },
        ),
        (
            &b,
            Fake {
                chain: "signet",
                genesis: "00000000000000000000000000000000000000000000000000000000000000aa",
                synced: true,
            },
        ),
        (&d, good()),
    ]);
    let found = discover::discover(
        net,
        &[a.clone(), b.clone(), c.clone(), d.clone()],
        &*make,
        &FixedClock,
    );
    let Discovery::One(one) = &found else {
        panic!("{found:?}");
    };
    assert_eq!(one.candidate, d);

    // Two that count: R2 lists both, the first preselected, one radio each.
    let make = fleet(&[(&a, good()), (&b, good())]);
    let found = discover::discover(net, &[a.clone(), b.clone()], &*make, &FixedClock);
    let Discovery::Several(list) = &found else {
        panic!("{found:?}");
    };
    assert_eq!(list.len(), 2);
    let mut node = Node::new(net, resolve());
    let mut m = RestoreModel::new();
    m.apply_discovery(&mut node, net, found);
    assert_eq!(m.current_step(), 1, "a list is not passed by");
    assert_eq!(
        m.r2_page(&node),
        R2Page::List {
            instruction: "Several Bitcoin Core nodes run on this computer. Choose the one this Refugium uses.",
            rows: vec![
                R2Row {
                    label: "/a (port 38332)".into(),
                    selected: true
                },
                R2Row {
                    label: "/b (port 38333)".into(),
                    selected: false
                },
            ],
        }
    );
    // Choosing the second and pressing Connect connects it and passes R2 by.
    m.r2_select(1);
    let cookie = m.r2_connect(&mut node).unwrap();
    assert_eq!(cookie, PathBuf::from("/b/signet/.cookie"));
    assert_eq!(node.state(), &NodeState::Synced);
    assert_eq!(node.connected_to().unwrap().0, 38333);
    assert_eq!(m.current_step(), 2);

    // Nothing counts: today's form, with the two lines above it.
    let make = fleet(&[]);
    let found = discover::discover(net, std::slice::from_ref(&a), &*make, &FixedClock);
    assert_eq!(found, Discovery::None);
    let mut node = Node::new(net, resolve());
    let mut m = RestoreModel::new();
    assert_eq!(m.r2_page(&node), R2Page::Form { lines: vec![] });
    m.apply_discovery(&mut node, net, found);
    assert_eq!(
        m.r2_page(&node),
        R2Page::Form {
            lines: vec![
                "No Bitcoin Core node was found on this computer for signet.".into(),
                "Start Bitcoin Core, then press Try again, or fill in its details below.".into(),
            ]
        }
    );
    assert_eq!(m.current_step(), 1);
}

// ---- W12: R3 ------------------------------------------------------------------

const BIRTH: &str = "wallet birth: signet 301234 2026-12-14 Owner and Heir";

fn signet() -> Node {
    Node::new(Network::signet(), resolve())
}

fn parts(plate: &str) -> Vec<&str> {
    plate.split_whitespace().collect()
}

/// The panel line of one scan: what follows the "<n> added · <m> already entered. " lead.
fn panel(r: Result<String, String>) -> String {
    let s = r.unwrap();
    s.split_once("entered. ")
        .map(|(_, p)| p.to_owned())
        .unwrap_or(s)
}

#[test]
fn moh_restore_page_named_and_headlined() {
    // No rw holder-visible constant names the page "public page", in any case.
    for (name, text) in [
        ("create/texts.rs", include_str!("../src/create/texts.rs")),
        ("restore/texts.rs", include_str!("../src/restore/texts.rs")),
        ("texts.rs", include_str!("../src/texts.rs")),
    ] {
        assert!(
            !text.to_ascii_lowercase().contains("public page"),
            "{name} still holds \"public page\""
        );
    }
    // R3's instruction names the page.
    assert_eq!(
        refugium_view::restore::R3_SCAN_INSTRUCTION,
        "Scan each QR code on your kit's wallet restore page, or type the string under it."
    );
}

#[test]
fn moh_r3_panel_names_missing_codes() {
    let n = signet();
    let (p0, p1) = (parts(PLATE0), parts(PLATE1));
    assert_eq!((p0.len(), p1.len()), (2, 2));

    // Before the card: the card is the item named, bare.
    let mut m = RestoreModel::new();
    m.scan_public_records(&n, BIRTH).unwrap();
    let line = panel(m.scan_public_records(&n, SC0));
    assert_eq!(line, "Read 2 codes so far. Still needed: Wallet card.");
    assert!(!line.contains("minted card digest"));

    // Out of order, with a repeat and two misses: 8 codes, 6 read.
    let mut m = RestoreModel::new();
    for s in [p1[0], p0[1], p0[0], CARD] {
        m.scan_public_records(&n, s).unwrap();
    }
    let repeat = m.scan_public_records(&n, CARD).unwrap();
    assert!(
        repeat.starts_with("Wallet card, part 1 of 1. 0 added · 1 already entered. "),
        "{repeat}"
    );
    m.scan_public_records(&n, BIRTH).unwrap();
    let line = panel(m.scan_public_records(&n, SC0));
    assert_eq!(
        line,
        "Read 6 of 8 codes. Still needed: code 4 (Seat check P), code 8 (Key plate P, part 2 of 2)."
    );

    // Code 1 is listed while unread but never holds the check back.
    let mut m = RestoreModel::new();
    for s in [CARD, p0[0], p0[1], p1[0], p1[1], SC0, SC1] {
        m.scan_public_records(&n, s).unwrap();
    }
    assert!(m.auto_check_due());
    let again = m.scan_public_records(&n, SC1).unwrap();
    assert!(
        again.ends_with("Read 7 of 8 codes. Still needed: code 1 (Wallet birth)."),
        "{again}"
    );
}

#[test]
fn moh_p_r3_other_chain_line() {
    let n = signet();
    let mut m = RestoreModel::new();
    // A code 1 for the session's own chain shows no chain line.
    let ok = m.scan_public_records(&n, BIRTH).unwrap();
    assert!(!ok.contains("That code is for"), "{ok}");
    // Another chain's code 1 is refused with the line, and nothing is added.
    let mut m = RestoreModel::new();
    let err = m
        .scan_public_records(
            &n,
            "wallet birth: testnet4 301234 2026-12-14 Owner and Heir",
        )
        .unwrap_err();
    assert_eq!(
        err,
        "That code is for a testnet4 wallet, and this Refugium runs on signet."
    );
    let after = m.scan_public_records(&n, SC0).unwrap();
    assert!(after.starts_with("Mint-issued check"), "{after}");
    assert!(after.contains("Read 1 code so far."), "{after}");
}

// ---- W8: the birth core --------------------------------------------------------

/// Median times by height; blocks 3 to 5 tie at 300, blocks 7 and 8 at 500.
const MEDIANS: [u64; 10] = [100, 100, 200, 300, 300, 300, 400, 500, 500, 600];

#[test]
fn moh_p_core_methods_and_h_of_t() {
    assert_eq!(Method::GetBlockHash.name(), "getblockhash");
    assert_eq!(Method::GetBlockHeader.name(), "getblockheader");
    let tip = 9;
    let search = |t: u64| {
        let mut asked = Vec::new();
        let h = h_of_t(
            &mut |h| {
                asked.push(h);
                Ok(MEDIANS[h as usize])
            },
            tip,
            t,
        )
        .unwrap();
        (h, asked)
    };
    // The highest block whose median time is BEFORE t: a tie at t is not before it.
    assert_eq!(search(300).0, 2, "an exact tie at t is not before t");
    assert_eq!(search(301).0, 5);
    assert_eq!(search(500).0, 6);
    assert_eq!(search(501).0, 8);
    assert_eq!(search(200).0, 1);
    assert_eq!(search(100).0, 0, "no block before t gives 0");
    assert_eq!(search(1).0, 0);
    assert_eq!(search(10_000).0, 9, "never above the tip");
    // A binary search, not a walk: it reads far fewer blocks than the chain has.
    let (_, asked) = search(301);
    assert!(asked.len() <= 5, "{asked:?}");

    // The same search over Core: getblockhash [height], then getblockheader [hash].
    let (want, asked) = search(301);
    let sc = ScriptedCore::new();
    for h in &asked {
        sc.reply(Method::GetBlockHash, serde_json::json!(format!("{h:064x}")));
        sc.reply(
            Method::GetBlockHeader,
            serde_json::json!({ "height": h, "mediantime": MEDIANS[*h as usize] }),
        );
    }
    let mut core = sc.clone();
    let got = h_of_t(&mut |h| median_time_at(&mut core, h), tip, 301).unwrap();
    assert_eq!(got, want);
    let calls = sc.calls();
    assert_eq!(calls.len(), 2 * asked.len());
    assert!(
        calls
            .chunks(2)
            .all(|p| p == [Method::GetBlockHash, Method::GetBlockHeader])
    );

    // A failed call ends the search with that failure; an unreadable header is a failure too.
    let sc = ScriptedCore::new();
    sc.fail(Method::GetBlockHash, Failure::NoReply);
    let mut core = sc.clone();
    assert_eq!(median_time_at(&mut core, 5), Err(Failure::NoReply));
    let sc = ScriptedCore::new();
    sc.reply(Method::GetBlockHash, serde_json::json!("00"));
    sc.reply(Method::GetBlockHeader, serde_json::json!({ "height": 5 }));
    let mut core = sc.clone();
    assert!(median_time_at(&mut core, 5).is_err());
}

#[test]
fn moh_p_code1_writer_and_parser() {
    let line = "wallet birth: signet 301234 2026-12-14 Owner and Heir";
    let code = BirthCode {
        chain: "signet".into(),
        birth: Birth::Known {
            height: 301_234,
            year: 2026,
            month: 12,
            day: 14,
        },
        name: "Owner and Heir".into(),
    };
    assert_eq!(code.write(), line);
    assert_eq!(BirthCode::parse(line, "signet"), Ok(code));

    let unknown = "wallet birth: main unknown yet watch-2137a84b";
    let code = BirthCode {
        chain: "main".into(),
        birth: Birth::Unknown,
        name: "watch-2137a84b".into(),
    };
    assert_eq!(code.write(), unknown);
    assert_eq!(BirthCode::parse(unknown, "main"), Ok(code));

    // The chain is compared: another chain's code names its chain.
    assert_eq!(
        BirthCode::parse(line, "testnet4"),
        Err(BirthError::OtherChain("signet".into()))
    );
    // A name that starts with digits or "unknown yet" is still a name.
    let odd = "wallet birth: regtest 0 2026-02-28 unknown yet 12";
    assert_eq!(
        BirthCode::parse(odd, "regtest").unwrap().name,
        "unknown yet 12"
    );

    // Everything else is unreadable: control characters, an empty name, a bad date or
    // height, an unknown chain, "unknown" without "yet", another prefix.
    for bad in [
        "wallet birth: signet 301234 2026-12-14 Owner\u{7}Heir",
        "wallet birth: signet 301234 2026-12-14 Owner\tHeir",
        "wallet birth: signet 301234 2026-12-14 Owner\nHeir",
        "wallet birth: signet 301234 2026-12-14 ",
        "wallet birth: signet 301234 2026-12-14",
        "wallet birth: signet 301234 2026-13-01 Name",
        "wallet birth: signet 301234 2026-02-30 Name",
        "wallet birth: signet 301234 2026-1-14 Name",
        "wallet birth: signet 30x234 2026-12-14 Name",
        "wallet birth: signet -5 2026-12-14 Name",
        "wallet birth: signet 99999999999999999999999 2026-12-14 Name",
        "wallet birth: bitcoin 301234 2026-12-14 Name",
        "wallet birth: signet unknown Name",
        "wallet birth: signet unknown yet ",
        "wallet birth:signet 301234 2026-12-14 Name",
        "wallet birt: signet 301234 2026-12-14 Name",
        "",
    ] {
        assert_eq!(
            BirthCode::parse(bad, "signet"),
            Err(BirthError::Unreadable),
            "{bad:?}"
        );
    }
    // A leap day is a date.
    assert!(BirthCode::parse("wallet birth: signet 5 2028-02-29 N", "signet").is_ok());
    assert!(BirthCode::parse("wallet birth: signet 5 2027-02-29 N", "signet").is_err());
}

// ---- W13: R4 Watch, the month field, the scan start --------------------------------

#[allow(dead_code)]
#[path = "watch_support/mod.rs"]
mod ws;

use refugium_node::fake::Event;
use refugium_view::restore::state::{WalletState, floor_for};
use serde_json::{Value, json};

fn utc(y: i32, m: u32, d: u32) -> u64 {
    chrono::NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc()
        .timestamp() as u64
}

/// Median time of block `h` on the fake chain: block 301,099 is the last one before
/// 2026-12-14 00:00 UTC (block 301,100's median time is exactly that day's start).
fn mt(h: u64) -> u64 {
    utc(2026, 12, 14) - 301_100 * 600 + h * 600
}

const TIP: u64 = 324_700;

/// A node a Connect gave Synced with a session tip of `blocks`.
fn node_at(blocks: u64) -> (Node, ScriptedCore) {
    let sc = ScriptedCore::new().synced_but(
        ws::NOW,
        Method::GetBlockchainInfo,
        ws::tip_reply(blocks, mt(blocks)),
    );
    let mut node = Node::new(Network::signet(), resolve());
    node.connect_with(&sc.factory(), &ws::CLOCK, &resolve)
        .unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
    (node, sc)
}

/// The blocks one H(t) search asks Core for, scripted; the height it finds.
fn script_h(sc: &ScriptedCore, tip: u64, t: u64) -> u64 {
    let mut asked = Vec::new();
    let h = h_of_t(
        &mut |h| {
            asked.push(h);
            Ok(mt(h))
        },
        tip,
        t,
    )
    .unwrap();
    for h in asked {
        script_block(sc, h);
    }
    h
}

/// One `getblockhash` and `getblockheader` pair for block `h`.
fn script_block(sc: &ScriptedCore, h: u64) {
    sc.reply(Method::GetBlockHash, json!(format!("{h:064x}")));
    sc.reply(
        Method::GetBlockHeader,
        json!({ "height": h, "mediantime": mt(h) }),
    );
}

/// The restore set read by scanning, with `code1` when given, checked on the real mr.
fn read_and_check(code1: Option<&str>, node: &mut Node, sc: &ScriptedCore) -> RestoreModel {
    let mut m = RestoreModel::new();
    let all = [
        code1.unwrap_or(""),
        CARD,
        parts(PLATE0)[0],
        parts(PLATE0)[1],
        parts(PLATE1)[0],
        parts(PLATE1)[1],
        SC0,
        SC1,
    ];
    for s in all.into_iter().filter(|s| !s.is_empty()) {
        m.scan_public_records(node, s).unwrap();
    }
    ws::check(&mut m, node, sc);
    m
}

/// The run's calls after a first import: the objects' timestamps and the passes' starts.
fn import_stamps_and_passes(sc: &ScriptedCore) -> (Vec<Value>, Vec<Value>) {
    let mut stamps = Vec::new();
    let mut passes = Vec::new();
    for e in sc.events() {
        if let Event::Call { method, params, .. } = e {
            match method {
                Method::ImportDescriptors => {
                    for o in params[0].as_array().unwrap() {
                        stamps.push(o["timestamp"].clone());
                    }
                }
                Method::RescanBlockchain => passes.push(params[0].clone()),
                _ => {}
            }
        }
    }
    (stamps, passes)
}

/// A first run on a loaded N with nothing in it, then one transaction found: `before` is what the
/// run asks Core first (the start search), then the import and the pass.
fn run_first(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore, before: impl FnOnce()) {
    ws::listed(sc);
    // Items 4 and 5 (ws::items_4_5 also scripts the floor's block, which a start search replaces).
    sc.reply(Method::GetWalletInfo, ws::walletinfo(0));
    sc.reply(Method::GetWalletInfo, ws::walletinfo(0));
    sc.reply(Method::ListDescriptors, ws::listdescriptors(&[]));
    before();
    sc.reply(Method::GetWalletInfo, ws::walletinfo(0));
    sc.reply(
        Method::ImportDescriptors,
        ws::import_ok(ws::descriptors().len()),
    );
    sc.reply(Method::GetWalletInfo, ws::walletinfo(1));
    sc.reply(Method::RescanBlockchain, ws::rescan_ok());
    sc.reply(Method::GetWalletInfo, ws::walletinfo(1));
    ws::watch(m, node, sc);
}

#[test]
fn moh_birth_code_written_and_scan_start() {
    // A created wallet's 0x0012 record writes code 1: the tip, the UTC date of its median
    // time, the name.
    let approval = json!({
        "network": "signet", "height": 301_234, "tip_source": "node",
        "median_time": utc(2026, 12, 14) + 3_600,
    });
    let record =
        refugium_view::create::a8::wallet_state_record(&approval, "Owner and Heir", ws::NOW)
            .unwrap();
    let state = WalletState::from_record(&record).unwrap();
    assert_eq!(state.code1().as_deref(), Some(BIRTH));
    assert!(BirthCode::parse(BIRTH, "signet").is_ok());

    // Restore reads it; the code's height 301,234 is above H(2026-12-14) = 301,099, so a typed
    // height too high gives S = H(d) - 144, never the height's own.
    let (mut node, sc) = node_at(TIP);
    let mut m = read_and_check(Some(BIRTH), &mut node, &sc);
    assert_eq!(m.birth_code(), Some(BIRTH));
    sc.clear();
    let want_s = 301_099 - 144;
    run_first(&mut m, &mut node, &sc, || {
        assert_eq!(script_h(&sc, TIP, utc(2026, 12, 14)), 301_099);
        script_block(&sc, want_s);
    });
    let (stamps, passes) = import_stamps_and_passes(&sc);
    assert!(!stamps.is_empty());
    assert!(
        stamps.iter().all(|t| *t == json!(mt(want_s))),
        "the import's timestamp is block S's median time, not the code's date: {stamps:?}"
    );
    assert_eq!(passes, vec![json!(want_s)], "the rescan starts at S");

    // A height below H(d): S = h - 144.
    let low = "wallet birth: signet 300500 2026-12-14 Owner and Heir";
    let (mut node, sc) = node_at(TIP);
    let mut m = read_and_check(Some(low), &mut node, &sc);
    sc.clear();
    run_first(&mut m, &mut node, &sc, || {
        assert_eq!(script_h(&sc, TIP, utc(2026, 12, 14)), 301_099);
        script_block(&sc, 300_356);
    });
    let (stamps, passes) = import_stamps_and_passes(&sc);
    assert!(stamps.iter().all(|t| *t == json!(mt(300_356))), "{stamps:?}");
    assert_eq!(passes, vec![json!(300_356)]);

    // A testnet4 code in a signet session is refused with the line.
    let mut m = RestoreModel::new();
    let err = m
        .scan_public_records(
            &node,
            "wallet birth: testnet4 301234 2026-12-14 Owner and Heir",
        )
        .unwrap_err();
    assert_eq!(
        err,
        "That code is for a testnet4 wallet, and this Refugium runs on signet."
    );
}

#[test]
fn moh_r4_month_year_and_floors() {
    // The line above Watch: code 1 not read, or `unknown yet`; none once a birth is read.
    let (mut node, sc) = node_at(TIP);
    let mut m = read_and_check(None, &mut node, &sc);
    assert_eq!(
        m.month_prompt(),
        Some("Code 1 was not read. In which month did you make this wallet? Leave empty if unsure.")
    );
    let unknown = "wallet birth: signet unknown yet Owner and Heir";
    let mut u = read_and_check(Some(unknown), &mut node, &sc);
    assert_eq!(
        u.month_prompt(),
        Some(
            "Code 1 has no birth date yet. In which month did you make this wallet? Leave empty if unsure."
        )
    );
    let known = read_and_check(Some(BIRTH), &mut node, &sc);
    assert_eq!(known.month_prompt(), None);

    // The floors, and a floor above the tip counts as 0.
    assert_eq!(floor_for("main", 1_100_000), 1_000_000);
    assert_eq!(floor_for("main", 900_000), 0);
    assert_eq!(floor_for("signet", TIP), 300_000);
    assert_eq!(floor_for("testnet4", TIP), 120_000);
    assert_eq!(floor_for("testnet4", 50_000), 0);
    assert_eq!(floor_for("regtest", 10), 0);

    // March 2026: S = H(2026-02-01) - 144.
    sc.clear();
    m.set_month(3, "2026");
    let h = std::cell::Cell::new(0);
    run_first(&mut m, &mut node, &sc, || {
        h.set(script_h(&sc, TIP, utc(2026, 2, 1)));
        script_block(&sc, h.get() - 144);
    });
    let (stamps, passes) = import_stamps_and_passes(&sc);
    assert!(stamps.iter().all(|t| *t == json!(mt(h.get() - 144))), "{stamps:?}");
    assert_eq!(passes, vec![json!(h.get() - 144)]);

    // Empty, on signet: S is the floor, 300,000.
    let (mut node, sc) = node_at(TIP);
    let mut e = read_and_check(None, &mut node, &sc);
    sc.clear();
    run_first(&mut e, &mut node, &sc, || script_block(&sc, 300_000));
    let (stamps, passes) = import_stamps_and_passes(&sc);
    assert!(stamps.iter().all(|t| *t == json!(mt(300_000))), "{stamps:?}");
    assert_eq!(passes, vec![json!(300_000)]);

    // A month before the floor is accepted (its S is that month's, not the floor's): January
    // 2020 is before block 0's median time here, so H is 0 and S is 0.
    let (mut node, sc) = node_at(TIP);
    let mut early = read_and_check(None, &mut node, &sc);
    sc.clear();
    early.set_month(1, "2020");
    assert_eq!(early.month_input(), Some((2020, 1)));
    // Year and month go together: a month with no year is empty.
    u.set_month(5, "");
    assert_eq!(u.month_input(), None);
    u.set_month(5, "26");
    assert_eq!(u.month_input(), None);
}

#[test]
fn moh_p_watch_saves_birth_and_scan_from() {
    let (mut node, sc) = node_at(TIP);
    let mut m = read_and_check(Some(BIRTH), &mut node, &sc);
    sc.clear();
    run_first(&mut m, &mut node, &sc, || {
        script_h(&sc, TIP, utc(2026, 12, 14));
        script_block(&sc, 301_099 - 144);
    });
    let rec: Value = serde_json::from_slice(&m.wallet_state_record().unwrap()).unwrap();
    assert_eq!(rec["schema"], 1);
    assert_eq!(
        rec["birth"],
        json!({"chain": "signet", "height": 301_234, "date": "2026-12-14",
            "name": "Owner and Heir", "fixed": false})
    );
    // S, never the birth's own height; above the floor, so the missing line stands.
    assert_eq!(rec["scan_from"], json!(301_099 - 144));
    assert_eq!(rec["missing"], json!("open"));
    // The record reads back, and the draft carries it.
    assert!(WalletState::from_record(&m.wallet_state_record().unwrap()).is_some());
    let draft = m.to_draft();
    assert!(
        draft
            .iter()
            .any(|r| r.kind == refugium_view::saveload::format::KIND_WALLET_STATE)
    );
}

#[test]
fn moh_k1_restored_page_general_warning() {
    let (mut node, sc) = node_at(TIP);
    let m = read_and_check(Some(BIRTH), &mut node, &sc);
    let page = m.restored_page(&node).unwrap();
    let labels: Vec<String> = page.codes.iter().map(|c| c.label.clone()).collect();
    assert_eq!(
        labels,
        [
            "Wallet birth",
            "Wallet card, part 1 of 1",
            "Seat check B",
            "Seat check P",
            "Key plate B, part 1 of 2",
            "Key plate B, part 2 of 2",
            "Key plate P, part 1 of 2",
            "Key plate P, part 2 of 2",
        ]
    );
    for (i, c) in page.codes.iter().enumerate() {
        assert_eq!((c.number, c.total), (i + 1, 8));
    }
    assert_eq!(page.codes[0].string, BIRTH);
    assert_eq!(page.codes[1].string, CARD);
    assert_eq!(page.codes[2].string, SC0);
    assert_eq!(page.codes[3].string, SC1);
    assert_eq!(page.codes[4].string, parts(PLATE0)[0]);
    assert_eq!(page.codes[7].string, parts(PLATE1)[1]);
    // Exactly the plates read, and the one general warning, not a created wallet's per-seat line.
    assert_eq!(
        page.warning,
        "If a seed here has a passphrase, anyone holding this page and a backup that regrows that seed can test passphrase guesses offline. Use a long passphrase and never store it with the kit."
    );
    assert!(!page.warning.contains("Seed B has"));
}

#[test]
fn moh_restored_page_code1_unknown_yet() {
    let (mut node, sc) = node_at(TIP);
    // R3 read no code 1: the page prints the unknown-yet form with the Core wallet's name.
    let m = read_and_check(None, &mut node, &sc);
    let page = m.restored_page(&node).unwrap();
    assert_eq!(page.codes[0].label, "Wallet birth");
    assert_eq!(
        page.codes[0].string,
        "wallet birth: signet unknown yet watch-2137a84b"
    );
    assert_eq!((page.codes[0].number, page.codes[0].total), (1, 8));
    // The numbers equal a page with code 1 read.
    let with = read_and_check(Some(BIRTH), &mut node, &sc);
    let other = with.restored_page(&node).unwrap();
    let nums = |p: &refugium_view::restore::state::RestoredPage| -> Vec<(usize, usize, String)> {
        p.codes
            .iter()
            .map(|c| (c.number, c.total, c.label.clone()))
            .collect()
    };
    assert_eq!(nums(&page), nums(&other));
    // R3 reading that page lists no code 1 under "Still needed".
    let mut r = RestoreModel::new();
    let mut last = String::new();
    for c in &page.codes {
        last = panel(r.scan_public_records(&node, &c.string));
    }
    assert_eq!(last, "Read 8 of 8 codes.");
    assert!(!last.contains("code 1"));
    // And `unknown yet` is a code 1 that parses.
    assert!(BirthCode::parse(&page.codes[0].string, "signet").is_ok());
}
