//! MOH (minimal owner-heir journey), owner restore rows of the view model:
//! R2 (W11), R3 (W12), R4's birth core (W8) and the Watch (W13, W14).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::path::PathBuf;
use std::str::FromStr;

use bitcoin::Address;
use refugium_node::birth::{h_of_t, median_time_at};
use refugium_node::core::{Core, CoreFactory, Failure, Method};
use refugium_node::discover::{self, Candidate, Discovery};
use refugium_node::fake::{FakeChain, FakeEvent, ScriptedCore, synced_chain_info};
use refugium_node::node::{Clock, Network, Node, NodeState, NodeValues};
use refugium_view::create::RailStatus;
use refugium_view::local::address_of;
use refugium_view::restore::RestoreModel;
use refugium_view::restore::birth::{Birth, BirthCode, BirthError};
use refugium_view::restore::r2::{R2Page, R2Row};
use support::{CARD, PLATE0, PLATE1, SC0, SC1};

#[allow(dead_code)]
mod support;

const NOW: u64 = 1_790_986_000;
const SIGNET_BLOCK_1: &str = "00000086d6b2636cb2a392d45edc4ec544a10024d30141c9adf4bfd9de533b53";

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

/// A fake node: its chain, its block 1, and whether it is synced.
struct Fake {
    chain: &'static str,
    block_1: &'static str,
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
    // Every chain answers getblockhash 1, so a drop by chain is not hidden by the block 1 drop.
    sc.reply(Method::GetBlockHash, serde_json::json!(f.block_1));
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
        block_1: SIGNET_BLOCK_1,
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
    m.open_step(3);
    assert_eq!(m.current_step(), 3);
    let late = discover::discover(
        net,
        std::slice::from_ref(&a),
        &*fleet(&[(&a, good())]),
        &FixedClock,
    );
    assert!(matches!(late, Discovery::One(_)));
    m.apply_discovery(&mut node, net, late);
    assert_eq!(
        m.current_step(),
        3,
        "late discovery must not rewind Restore"
    );
    m.open_step(2);
    // Back reaches R2, showing it connected.
    assert!(m.back());
    assert_eq!(m.current_step(), 1);
    assert_eq!(m.r2_page(&node), R2Page::Connected);

    // A testnet4 node, a custom signet (chain signet, another block 1) and a
    // node that does not answer are dropped: the one good node is connected alone.
    let make = fleet(&[
        (
            &a,
            Fake {
                chain: "testnet4",
                block_1: SIGNET_BLOCK_1,
                synced: true,
            },
        ),
        (
            &b,
            Fake {
                chain: "signet",
                block_1: "00000000000000000000000000000000000000000000000000000000000000aa",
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
    // SP-2.2: each file is read together with its refugium-words file.
    for (name, text) in [
        (
            "create/texts.rs",
            [
                include_str!("../../refugium-words/src/create.rs"),
                include_str!("../src/create/texts.rs"),
            ]
            .concat(),
        ),
        (
            "restore/texts.rs",
            [
                include_str!("../../refugium-words/src/restore.rs"),
                include_str!("../src/restore/texts.rs"),
            ]
            .concat(),
        ),
        (
            "texts.rs",
            [
                include_str!("../../refugium-words/src/shell.rs"),
                include_str!("../src/texts.rs"),
            ]
            .concat(),
        ),
    ] {
        assert!(
            !text.to_ascii_lowercase().contains("public page"),
            "{name} still holds \"public page\""
        );
    }
    let kits = include_str!("../../mr-gui-ui/ui/round/create.slint");
    for label in ["Show wallet restore page", "Print wallet restore page"] {
        assert!(kits.contains(&format!("label: \"{label}\"")));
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

    let unknown = "wallet birth: main unknown yet watch-52f7710e";
    let code = BirthCode {
        chain: "main".into(),
        birth: Birth::Unknown,
        name: "watch-52f7710e".into(),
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

/// H(t) on the fake chain up to `tip`.
fn h_at(tip: u64, t: u64) -> u64 {
    h_of_t(&mut |h| Ok(mt(h)), tip, t).unwrap()
}

/// The fake chain up to `tip`, with one payment to the Refugium in each block of `paid`, or in
/// the mempool for `None`.
fn chain_at(tip: u64, paid: &[Option<u64>]) -> FakeChain {
    let to = address_of(&ws::descriptors()[0].descriptor, 0).unwrap();
    let to = Address::from_str(&to).unwrap().assume_checked();
    let script = to.script_pubkey().to_hex_string();
    FakeChain {
        time: mt(tip),
        events: (paid.iter().zip(1u32..))
            .map(|(height, n)| FakeEvent::Receive {
                height: *height,
                txid: format!("{n:064x}"),
                vout: 0,
                amount: "0.00100000".to_owned(),
                script: script.clone(),
                coinbase: false,
            })
            .collect(),
        ..ws::empty_chain(tip)
    }
}

/// The node's answers to one run on [`chain_at`]: the reading asks for the tip twice, the birth
/// observation once more.
fn script_chain(sc: &ScriptedCore, tip: u64, paid: &[Option<u64>]) {
    sc.clear();
    sc.chain(chain_at(tip, paid));
    for _ in 0..3 {
        sc.reply(Method::GetBlockchainInfo, ws::tip_reply(tip, mt(tip)));
    }
}

/// The first block that the run after event `skip` read.
fn first_read(sc: &ScriptedCore, skip: usize) -> Option<u64> {
    sc.events().into_iter().skip(skip).find_map(|e| match e {
        Event::Call {
            method: Method::GetDescriptorActivity,
            params,
            ..
        } if params[0] != json!([]) => {
            let hash = params[0][0].as_str().unwrap();
            // Block 1 has the hash that every signet has; it does not fit in 64 bits.
            Some(u64::from_str_radix(hash, 16).unwrap_or(1))
        }
        _ => None,
    })
}

/// "Watch this Refugium" on [`chain_at`]; the first block read.
fn run_at(
    m: &mut RestoreModel,
    node: &mut Node,
    sc: &ScriptedCore,
    tip: u64,
    paid: &[Option<u64>],
) -> Option<u64> {
    let skip = sc.events().len();
    script_chain(sc, tip, paid);
    ws::watch(m, node, sc);
    first_read(sc, skip)
}

/// Check, with the node's last block at `tip`: the restore set's first receive and change chain.
fn check_tip(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore, tip: u64) {
    let api = ws::SetApi::restore().first(2);
    ws::check_at_time(m, node, sc, &api, tip, mt(tip));
    assert!(m.step5(node).state.watchable());
}

/// The restore set read by scanning, with `code1` when given, checked.
fn read_and_check(code1: Option<&str>, node: &mut Node, sc: &ScriptedCore) -> RestoreModel {
    let mut m = read_codes(code1, node);
    ws::check_other(&mut m, node, sc, &ws::SetApi::restore().first(2));
    m
}

/// [`read_and_check`] on a node whose last block is at `tip`.
fn read_at(code1: Option<&str>, tip: u64) -> (Node, ScriptedCore, RestoreModel) {
    let (mut node, sc) = node_at(tip);
    let mut m = read_codes(code1, &mut node);
    check_tip(&mut m, &mut node, &sc, tip);
    (node, sc, m)
}

/// [`read_and_check`] with the Check's tip at the fake chain's own time, 2027-05-27: a month up to
/// May 2027 has come.
fn read_and_check_in_may(code1: Option<&str>, node: &mut Node, sc: &ScriptedCore) -> RestoreModel {
    let mut m = read_codes(code1, node);
    check_tip(&mut m, node, sc, TIP);
    m
}

fn read_codes(code1: Option<&str>, node: &mut Node) -> RestoreModel {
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
    m
}

/// A record of an earlier build can hold a name as it was typed. Restore's code 1 is then the
/// line the wallet restore page printed: one line that code 1's reader takes, with that name.
#[test]
fn moh_state_code1_is_the_pages_line_for_a_name_as_typed() {
    let approval = json!({
        "network": "signet", "height": 301_234, "tip_source": "node",
        "median_time": utc(2026, 12, 14) + 3_600,
    });
    for name in [
        " Owner and Heir ",
        "Owner\nand Heir",
        "\tOwner and Heir\r\n",
    ] {
        let record =
            refugium_view::create::a8::wallet_state_record(&approval, name, ws::NOW).unwrap();
        let state = WalletState::from_record(&record).unwrap();
        assert_eq!(state.code1().as_deref(), Some(BIRTH), "{name:?}");
    }
    let record = refugium_view::create::a8::wallet_state_record(&approval, " \n ", ws::NOW);
    let state = WalletState::from_record(&record.unwrap()).unwrap();
    assert_eq!(state.code1(), None, "a name with no letter makes no code 1");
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
    assert_eq!(h_at(TIP, utc(2026, 12, 14)), 301_099);
    let start = run_at(&mut m, &mut node, &sc, TIP, &[]);
    assert_eq!(start, Some(301_099 - 144), "the reading starts at S");

    // A height below H(d): S = h - 144.
    let low = "wallet birth: signet 300500 2026-12-14 Owner and Heir";
    let (mut node, sc) = node_at(TIP);
    let mut m = read_and_check(Some(low), &mut node, &sc);
    let start = run_at(&mut m, &mut node, &sc, TIP, &[]);
    assert_eq!(start, Some(300_356));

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
        Some(
            "Code 1 was not read. In which month did you make this wallet? Leave empty if unsure."
        )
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
    // Its blocks are read to where the test stops them: 90,000 blocks add nothing here.
    m.set_month(3, "2026");
    let s = h_at(TIP, utc(2026, 2, 1)) - 144;
    let skip = sc.events().len();
    script_chain(&sc, TIP, &[]);
    let call = m.begin_watch(&mut node).unwrap();
    let mut core = sc.clone();
    let mut stop = |p| {
        if let refugium_view::restore::Progress::Started { from, tip } = p {
            assert_eq!((from, tip), (s, TIP));
            sc.clear();
            sc.fail(Method::GetBlockchainInfo, Failure::NoReply);
        }
    };
    let done = refugium_view::restore::run_watch(call, &mut core, &ws::CLOCK, &mut stop);
    m.finish_run(&mut node, done);
    assert_eq!(
        first_read(&sc, skip),
        None,
        "stopped before its first block"
    );

    // Empty, on signet: S is the floor, 300,000.
    let (mut node, sc) = node_at(TIP);
    let mut e = read_and_check(None, &mut node, &sc);
    let start = run_at(&mut e, &mut node, &sc, TIP, &[]);
    assert_eq!(start, Some(300_000));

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

/// A birth month after the current one is a slip of the keys: Watch refuses it in one line, and no
/// scan starts so late that it would miss the payments before it.
#[test]
fn a_birth_month_that_has_not_come_is_refused() {
    const NOT_YET: &str = "That month has not come yet. Type the month in which the wallet was made, or leave it empty.";
    // "Current" is the node's median time, here in May 2027, whatever the computer's clock says.
    let (mut node, sc) = node_at(TIP);
    assert!((utc(2027, 5, 1)..utc(2027, 6, 1)).contains(&mt(TIP)));
    let mut m = read_and_check_in_may(None, &mut node, &sc);
    let refused = |m: &RestoreModel, node: &Node| {
        for clock in [0, utc(2080, 1, 1)] {
            assert_eq!(m.month_refusal(node, clock), Some(NOT_YET));
        }
        let g = m.watch_gate(node);
        assert_eq!((g.enabled, g.reason.as_deref()), (false, Some(NOT_YET)));
    };
    let accepted = |m: &RestoreModel, node: &Node| {
        assert_eq!(m.month_refusal(node, 0), None);
        assert!(m.watch_gate(node).enabled);
    };
    // 2072 typed for 2027.
    m.set_month(5, "2072");
    refused(&m, &node);
    let asked = sc.calls().len();
    let g = m.begin_watch(&mut node).expect_err("no watch begins");
    assert_eq!(g.reason.as_deref(), Some(NOT_YET));
    assert_eq!(sc.calls().len(), asked, "nothing was asked of Core");
    // The next month is too late, the current one is not; an empty or half-typed one is none.
    m.set_month(6, "2027");
    refused(&m, &node);
    for (month, year) in [(5, "2027"), (12, "2026"), (0, "2072"), (5, "207"), (5, "")] {
        m.set_month(month, year);
        accepted(&m, &node);
    }
    // With code 1 read the month is not asked, so it stops nothing.
    let mut known = read_and_check_in_may(Some(BIRTH), &mut node, &sc);
    known.set_month(5, "2072");
    accepted(&known, &node);
    // No synced node: the computer's clock says which month it is, a day of leeway before it.
    let off = Node::new(Network::signet(), resolve());
    m.set_month(3, "2027");
    assert_eq!(m.month_refusal(&off, utc(2027, 2, 27)), Some(NOT_YET));
    assert_eq!(m.month_refusal(&off, utc(2027, 3, 1)), None);
}

#[test]
fn moh_p_watch_saves_birth_and_scan_from() {
    // The last block is 301,300: T - 144 is below the held birth, so it stays.
    let (mut node, sc, mut m) = read_at(Some(BIRTH), 301_300);
    run_at(&mut m, &mut node, &sc, 301_300, &[]);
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
        "wallet birth: signet unknown yet watch-52f7710e"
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

// ---- W14: the birth at the check, rolling forward, the missing-payments line ----

use refugium_view::saveload::format::KIND_WALLET_STATE;

/// The UTC date of block `h`'s median time on the fake chain.
fn date_of(h: u64) -> String {
    let (y, m, d) = ymd(h);
    format!("{y:04}-{m:02}-{d:02}")
}

fn ymd(h: u64) -> (i32, u32, u32) {
    use chrono::Datelike;
    let t = chrono::DateTime::from_timestamp(mt(h) as i64, 0).unwrap();
    (t.year(), t.month(), t.day())
}

/// The birth of `h` in the wallet-state record, for the wallet `ws::N`.
fn birth_json(h: u64, fixed: bool) -> Value {
    json!({"chain": "signet", "height": h, "date": date_of(h), "name": ws::N, "fixed": fixed})
}

fn state(m: &RestoreModel) -> Value {
    serde_json::from_slice(&m.wallet_state_record().unwrap()).unwrap()
}

/// A restored wallet's first reading with an empty month: S is the floor, a check event.
fn first_scan(tip: u64, paid: &[Option<u64>]) -> (Node, ScriptedCore, RestoreModel) {
    let (mut node, sc) = node_at(TIP);
    let mut m = read_and_check(None, &mut node, &sc);
    assert_eq!(run_at(&mut m, &mut node, &sc, tip, paid), Some(300_000));
    (node, sc, m)
}

/// A reopened wallet: the saved records loaded into a new model on a new node, checked, through
/// the path the product takes for a watched wallet (A5's save is finished into a setup item, so
/// "Open saved work" loads it with `from_setup`, rw#327 C1). The file holds no record of the chain.
fn reopen(m: &RestoreModel) -> (Node, ScriptedCore, RestoreModel) {
    reopen_at(m, TIP)
}

/// [`reopen`] on a node whose last block is at `tip`.
fn reopen_at(m: &RestoreModel, tip: u64) -> (Node, ScriptedCore, RestoreModel) {
    let (mut node, sc) = node_at(tip);
    let mut r = RestoreModel::new();
    assert!(r.from_setup(&m.to_draft()));
    check_tip(&mut r, &mut node, &sc, tip);
    (node, sc, r)
}

/// "Scan again from block <floor>" on a wallet that has been watched; the first block read.
fn scan_again_at(
    m: &mut RestoreModel,
    node: &mut Node,
    sc: &ScriptedCore,
    tip: u64,
    paid: &[Option<u64>],
) -> Option<u64> {
    let skip = sc.events().len();
    script_chain(sc, tip, paid);
    let mut core = sc.clone();
    m.scan_again(node, &mut core, &ws::CLOCK, Duration::ZERO)
        .unwrap();
    first_read(sc, skip)
}

/// A run that Bitcoin Core refuses to go on with after its last block.
fn cut_off(sc: &ScriptedCore, tip: u64, paid: &[Option<u64>]) {
    script_chain(sc, tip, paid);
    sc.clear();
    sc.reply(Method::GetBlockchainInfo, ws::tip_reply(tip, mt(tip)));
    sc.fail(
        Method::GetBlockchainInfo,
        Failure::Rpc {
            code: -1,
            message: "no blocks".to_owned(),
        },
    );
}

/// "Nothing is missing", with one payment in block 321,000.
fn press_nothing(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    script_chain(sc, TIP, &[Some(321_000)]);
    let mut core = sc.clone();
    m.nothing_is_missing(node, &mut core, &ws::CLOCK, Duration::ZERO)
        .unwrap();
}

use std::time::Duration;

/// A month well after the floor: S is above it.
const LATE_MONTH: (u8, &str) = (5, "2027");

/// A first reading from that month's start, with a payment at `early`, before it, and one in block
/// 321,000.
fn late_first_scan(early: Option<u64>) -> (Node, ScriptedCore, RestoreModel) {
    let (mut node, sc) = node_at(TIP);
    let mut m = read_and_check_in_may(None, &mut node, &sc);
    m.set_month(LATE_MONTH.0, LATE_MONTH.1);
    let s = h_at(TIP, utc(2027, 4, 1)) - 144;
    assert!(s > 300_000);
    let paid: Vec<Option<u64>> = early.map(Some).into_iter().chain([Some(321_000)]).collect();
    assert_eq!(run_at(&mut m, &mut node, &sc, TIP, &paid), Some(s));
    (node, sc, m)
}

/// R-53 (RW-7, RW-9b).
#[test]
fn moh_missing_payments_line() {
    let line =
        "Does a payment seem to be missing? Scan again from block 300,000 to look further back.";
    // An empty month: S is the floor, no line.
    let (node, _sc, m) = first_scan(TIP, &[]);
    assert_eq!(m.missing_line(&node), None);
    assert_eq!(state(&m)["missing"], Value::Null);

    // S above the floor: the line, with its two buttons, persisted as open.
    let (mut node, sc, mut m) = late_first_scan(None);
    let l = m.missing_line(&node).expect("the line shows");
    assert_eq!(l.text, line);
    assert_eq!(l.scan_again, "Scan again from block 300,000");
    assert_eq!(l.nothing, "Nothing is missing");
    assert_eq!(state(&m)["missing"], json!("open"));

    // Neither pressed: it shows again after save and reopen, once the chain is read.
    let (mut node2, sc2, mut again) = reopen(&m);
    assert_eq!(again.missing_line(&node2), None);
    run_at(&mut again, &mut node2, &sc2, TIP, &[]);
    assert_eq!(
        again.missing_line(&node2).map(|l| l.text),
        Some(line.to_owned())
    );

    // "Nothing is missing" removes it, and it stays removed after reopen, with what the file holds
    // of the chain.
    press_nothing(&mut m, &mut node, &sc);
    assert_eq!(m.missing_line(&node), None);
    assert_eq!(state(&m)["missing"], json!("dismissed"));
    let (mut node3, sc3, mut back) = reopen(&m);
    let item = (PathBuf::from("/nonexistent/wallet"), [7; 16]);
    m.set_item(&node, None, Some(item.clone()));
    let read = m.local_wallet().due_for(&item, None, false);
    back.set_held(read, Some(item));
    run_at(&mut back, &mut node3, &sc3, TIP, &[]);
    assert_eq!(back.missing_line(&node3), None);

    // "Scan again" reads from 300,000 and removes the line.
    let start = scan_again_at(&mut again, &mut node2, &sc2, TIP, &[]);
    assert_eq!(start, Some(300_000));
    assert_eq!(again.missing_line(&node2), None);
    assert_eq!(state(&again)["missing"], json!("rescanned"));
}

/// R-63 (fold STOP 1): the birth is set at the check, a day before the first transaction.
#[test]
fn moh_birth_set_at_check_day_before_first_tx() {
    // (a) an empty month, one transaction at block 300,500.
    let (node, _sc, m) = first_scan(TIP, &[Some(300_500)]);
    assert_eq!(state(&m)["birth"], birth_json(300_356, true));
    let code1 = format!("wallet birth: signet 300356 {} {}", date_of(300_356), ws::N);
    assert_eq!(m.restored_page(&node).unwrap().codes[0].string, code1);
    // A restore from that page starts at or before 300,212.
    let (mut node2, sc2) = node_at(TIP);
    let mut again = read_and_check(Some(&code1), &mut node2, &sc2);
    let start = run_at(&mut again, &mut node2, &sc2, TIP, &[Some(300_500)]);
    assert!(start.unwrap() <= 300_212, "{start:?}");

    // (b) a month typed: S above the floor; the birth stays null, code 1 reads unknown yet,
    // then "Nothing is missing" sets it.
    let (mut node, sc, mut m) = late_first_scan(None);
    assert_eq!(state(&m)["birth"], Value::Null);
    assert_eq!(
        m.restored_page(&node).unwrap().codes[0].string,
        format!("wallet birth: signet unknown yet {}", ws::N)
    );
    press_nothing(&mut m, &mut node, &sc);
    assert_eq!(state(&m)["birth"], birth_json(320_856, true));

    // (c) as (b), but "Scan again from block 300,000" sets it at the rescan's end.
    let (mut node, sc, mut m) = late_first_scan(Some(300_500));
    assert_eq!(state(&m)["birth"], Value::Null);
    let paid = [Some(300_500), Some(321_000)];
    scan_again_at(&mut m, &mut node, &sc, TIP, &paid);
    assert_eq!(state(&m)["birth"], birth_json(300_356, true));

    // (d) a reading cut off before its end sets nothing.
    let (mut node, sc) = node_at(TIP);
    let mut m = read_and_check(None, &mut node, &sc);
    cut_off(&sc, TIP, &[Some(300_500)]);
    ws::watch(&mut m, &mut node, &sc);
    assert_eq!(state(&m)["birth"], Value::Null);
}

/// A restored wallet after its check with no transaction at tip 310,000: birth 309,856.
fn rolled() -> (Node, ScriptedCore, RestoreModel) {
    let (node, sc, m) = first_scan(310_000, &[None]);
    assert_eq!(state(&m)["birth"], birth_json(309_856, false));
    (node, sc, m)
}

/// R-64 (Brian): no transaction yet, the birth rolls forward.
#[test]
fn moh_birth_rolls_forward_while_no_transaction() {
    let (node, _sc, m) = rolled();
    // The check set it; K1 prints it.
    let code1 = |m: &RestoreModel, node: &Node, h: u64| {
        assert_eq!(
            m.restored_page(node).unwrap().codes[0].string,
            format!("wallet birth: signet {h} {} {}", date_of(h), ws::N)
        );
    };
    code1(&m, &node, 309_856);

    // Reopened and read to 310,288: 310,144.
    let (mut node1, sc1, mut r) = reopen_at(&m, 310_288);
    run_at(&mut r, &mut node1, &sc1, 310_288, &[]);
    assert_eq!(state(&r)["birth"], birth_json(310_144, false));
    code1(&r, &node1, 310_144);

    // Unchanged: a lower tip (310,100).
    let (mut node, sc, mut low) = reopen_at(&r, 310_100);
    run_at(&mut low, &mut node, &sc, 310_100, &[]);
    assert_eq!(state(&low)["birth"], birth_json(310_144, false));

    // Unchanged: `initialblockdownload` true, with all but the last blocks read before.
    let (mut node, sc, mut ibd) = reopen(&r);
    let item = (PathBuf::from("/nonexistent/wallet"), [7; 16]);
    r.set_item(&node1, None, Some(item.clone()));
    let read = r.local_wallet().due_for(&item, None, false);
    ibd.set_held(read, Some(item));
    script_chain(&sc, 320_000, &[]);
    sc.clear();
    for _ in 0..3 {
        let mut info = ws::tip_reply(320_000, mt(320_000));
        info["initialblockdownload"] = json!(true);
        sc.reply(Method::GetBlockchainInfo, info);
    }
    let skip = sc.events().len();
    ws::watch(&mut ibd, &mut node, &sc);
    assert_eq!(first_read(&sc, skip), Some(310_289));
    assert_eq!(state(&ibd)["birth"], birth_json(310_144, false));

    // Unchanged: a run with no node.
    let mut r2 = RestoreModel::new();
    assert!(r2.from_setup(&r.to_draft()));
    let mut off = Node::new(Network::signet(), resolve());
    let sc_off = ScriptedCore::new();
    let mut core = sc_off.clone();
    assert!(
        r2.watch(&mut off, &mut core, &ws::CLOCK, Duration::ZERO)
            .is_err()
    );
    assert_eq!(state(&r2)["birth"], birth_json(310_144, false));

    // Unchanged: a reading cut off before its end.
    let (mut node, sc, mut cut) = reopen(&r);
    run_at(&mut cut, &mut node, &sc, 310_288, &[]);
    cut_off(&sc, TIP, &[Some(300_500)]);
    let mut core = sc.clone();
    cut.scan_again(&mut node, &mut core, &ws::CLOCK, Duration::ZERO)
        .unwrap();
    assert_eq!(state(&cut)["birth"], birth_json(310_144, false));
}

/// R-65 (Brian): the first transaction fixes the birth, and it never changes.
#[test]
fn moh_birth_fixes_at_first_transaction_and_never_changes() {
    let (mut node, sc, mut m) = rolled();
    // A transaction at 310,400, tip 310,500: the next completed scan fixes 310,256.
    scan_again_at(&mut m, &mut node, &sc, 310_500, &[Some(310_400)]);
    assert_eq!(state(&m)["birth"], birth_json(310_256, true));
    // A later scan at tip 320,000 leaves it.
    scan_again_at(&mut m, &mut node, &sc, 320_000, &[Some(310_400)]);
    assert_eq!(state(&m)["birth"], birth_json(310_256, true));
    // The transaction reorged out of the chain: unchanged (E35).
    scan_again_at(&mut m, &mut node, &sc, 320_100, &[]);
    assert_eq!(state(&m)["birth"], birth_json(310_256, true));

    // A wallet whose code 1 read 301,234 and whose first scan finds a transaction at 301,500.
    let (mut node, sc, mut c) = read_at(Some(BIRTH), TIP);
    let start = run_at(&mut c, &mut node, &sc, TIP, &[Some(301_500)]);
    assert_eq!(start, Some(301_099 - 144));
    let b = state(&c)["birth"].clone();
    assert_eq!(b["height"], json!(301_356));
    assert_eq!(b["fixed"], json!(true));
    assert_eq!(b["name"], json!("Owner and Heir"));

    // A floor rescan finds a payment at 305,000 below a rolled birth of 309,856 (E36).
    let (mut node, sc, mut m) = rolled();
    scan_again_at(&mut m, &mut node, &sc, TIP, &[Some(305_000)]);
    assert_eq!(state(&m)["birth"], birth_json(304_856, true));
}

/// R-66 (Brian: every wallet): a created wallet and a code 1 birth roll too.
#[test]
fn moh_created_and_code1_births_roll_forward() {
    // A created wallet's record (A8 birth 301,234, not fixed), loaded into a restore model.
    let approval = json!({
        "network": "signet", "height": 301_234, "tip_source": "node",
        "median_time": utc(2026, 12, 14) + 3_600,
    });
    let record =
        refugium_view::create::a8::wallet_state_record(&approval, "Owner and Heir", ws::NOW)
            .unwrap();
    let created = |tip: u64, paid: &[Option<u64>]| {
        let (mut node, sc, base) = read_at(None, tip);
        let mut draft = base.to_draft();
        draft.retain(|r| r.kind != KIND_WALLET_STATE);
        draft.push(refugium_view::saveload::format::Record {
            kind: KIND_WALLET_STATE,
            tier: 2,
            data: record.clone(),
        });
        let mut m = RestoreModel::new();
        assert!(m.from_setup(&draft));
        check_tip(&mut m, &mut node, &sc, tip);
        assert_eq!(m.restored_page(&node).unwrap().codes[0].string, BIRTH);
        run_at(&mut m, &mut node, &sc, tip, paid);
        (node, m)
    };
    // A completed catch-up at tip 311,000, no transaction: 310,856, K1 prints it.
    let (node, m) = created(311_000, &[]);
    let b = state(&m)["birth"].clone();
    assert_eq!(
        (b["height"].clone(), b["fixed"].clone()),
        (json!(310_856), json!(false))
    );
    assert_eq!(
        m.restored_page(&node).unwrap().codes[0].string,
        format!(
            "wallet birth: signet 310856 {} Owner and Heir",
            date_of(310_856)
        )
    );
    // A restore from the string printed at the sitting still reads: S is earlier than the
    // new birth's.
    let (mut node2, sc2, mut from_print) = read_at(Some(BIRTH), 311_000);
    let start = run_at(&mut from_print, &mut node2, &sc2, 311_000, &[]);
    assert_eq!(start, Some(301_099 - 144));
    assert!(start.unwrap() < 310_856 - 144);

    // A created wallet that receives a transaction at 311,100 fixes at 310,956.
    let (_n, m) = created(311_200, &[Some(311_100)]);
    let b = state(&m)["birth"].clone();
    assert_eq!(
        (b["height"].clone(), b["fixed"].clone()),
        (json!(310_956), json!(true))
    );

    // A birth read from code 1 at R3 rolls after Watch's first scan with no transaction ...
    let (mut node3, sc3, mut c) = read_at(Some(BIRTH), 311_000);
    let start = run_at(&mut c, &mut node3, &sc3, 311_000, &[]);
    assert_eq!(start, Some(301_099 - 144));
    let b = state(&c)["birth"].clone();
    assert_eq!(
        (b["height"].clone(), b["fixed"].clone()),
        (json!(310_856), json!(false))
    );
    // ... and fixes at F - 144 with one.
    let (mut node4, sc4, mut f) = read_at(Some(BIRTH), 311_200);
    let start = run_at(&mut f, &mut node4, &sc4, 311_200, &[Some(311_100)]);
    assert_eq!(start, Some(301_099 - 144));
    let b = state(&f)["birth"].clone();
    assert_eq!(
        (b["height"].clone(), b["fixed"].clone()),
        (json!(310_956), json!(true))
    );
}

#[test]
fn moh_p_code1_single_digit_dates_round_trip_and_digit_only_fields() {
    // The writer pads: a parser needs YYYY-MM-DD, so an unpadded line would be unreadable.
    let code = BirthCode {
        chain: "signet".into(),
        birth: Birth::Known {
            height: 7,
            year: 2026,
            month: 2,
            day: 5,
        },
        name: "N".into(),
    };
    assert_eq!(code.write(), "wallet birth: signet 7 2026-02-05 N");
    assert_eq!(BirthCode::parse(&code.write(), "signet"), Ok(code));
    // Digits only: a sign is not part of a height or a date field.
    for bad in [
        "wallet birth: signet +5 2026-12-14 Name",
        "wallet birth: signet 5 2026-+1-14 Name",
        "wallet birth: signet 5 2026-12-+4 Name",
        "wallet birth: signet 5 +026-12-14 Name",
    ] {
        assert_eq!(
            BirthCode::parse(bad, "signet"),
            Err(BirthError::Unreadable),
            "{bad:?}"
        );
    }
}

#[test]
fn moh_p_r2_one_unsynced_node_shows_syncing() {
    let net = Network::signet();
    let a = cand("/a", 38332);
    let make = fleet(&[(
        &a,
        Fake {
            chain: "signet",
            block_1: SIGNET_BLOCK_1,
            synced: false,
        },
    )]);
    let found = discover::discover(net, std::slice::from_ref(&a), &*make, &FixedClock);
    assert!(matches!(found, Discovery::Unsynced(_)), "{found:?}");
    let mut node = Node::new(net, resolve());
    let mut m = RestoreModel::new();
    m.apply_discovery(&mut node, net, found);
    // Today's syncing line: the node is connected and syncing, and R2 is not passed by.
    assert!(
        matches!(node.state(), NodeState::Syncing { .. }),
        "{:?}",
        node.state()
    );
    assert_eq!(m.current_step(), 1);
    assert_eq!(node.connected_to().unwrap().0, 38332);
}

#[test]
fn moh_p_r3_incomplete_plate_holds_the_check_and_birth_repeat_and_conflict() {
    let n = signet();
    let (p0, p1) = (parts(PLATE0), parts(PLATE1));
    // Both seat checks and every plate part but one: not due until the last part.
    let mut m = RestoreModel::new();
    for s in [CARD, p0[0], p0[1], p1[0], SC0, SC1] {
        m.scan_public_records(&n, s).unwrap();
    }
    assert!(!m.auto_check_due(), "key plate part 2 of 2 is missing");
    m.scan_public_records(&n, p1[1]).unwrap();
    assert!(m.auto_check_due());

    // The same code 1 twice: the repeat is not counted as added. A later one replaces it.
    let mut m = RestoreModel::new();
    let first = m.scan_public_records(&n, BIRTH).unwrap();
    assert!(first.contains("1 added · 0 already entered."), "{first}");
    assert_eq!(
        m.scan_public_records(&n, "wallet birth: signet bad date Owner"),
        Err("The wallet birth line cannot be read. Scan or copy the complete Wallet birth code again.".into())
    );
    assert_eq!(m.birth_code(), Some(BIRTH));
    let again = m.scan_public_records(&n, BIRTH).unwrap();
    assert!(again.contains("0 added · 1 already entered."), "{again}");
    // A different one replaces it, with no refusal (Brian 2026-12-14, "Later replaces").
    let other = "wallet birth: signet 301235 2026-12-14 Owner and Heir";
    m.scan_public_records(&n, other).unwrap();
    assert_eq!(m.birth_code(), Some(other));
}

const BIRTH_B: &str = "wallet birth: signet 301235 2026-12-14 Owner and Heir";

// rw#323 fold, s1 I-2: Close ends the item, and code 1 goes with it.
#[test]
fn moh_r3_close_drops_code1() {
    let n = signet();
    let mut m = RestoreModel::new();
    m.scan_public_records(&n, BIRTH).unwrap();
    assert_eq!(m.birth_code(), Some(BIRTH));
    m.clear();
    assert_eq!(m.birth_code(), None, "Close kept wallet A's code 1");
    // Wallet B's code 1 is then read like any first one.
    let r = m.scan_public_records(&n, BIRTH_B).unwrap();
    assert!(r.contains("1 added · 0 already entered."), "{r}");
    assert_eq!(m.birth_code(), Some(BIRTH_B));
}

// rw#323 fold, s1 I-2: Create's finish holds the holder's code 1 and gives it back.
#[test]
fn moh_r3_hold_release_keeps_code1() {
    let n = signet();
    let mut m = RestoreModel::new();
    m.scan_public_records(&n, BIRTH).unwrap();
    m.hold(refugium_view::restore::HeldInputs {
        card: vec![CARD.into()],
        digest: String::new(),
        plates: vec![],
        seat_checks: vec![],
        born: None,
    });
    assert_eq!(m.birth_code(), None, "the finish's inputs carry no code 1");
    m.release_held();
    assert_eq!(m.birth_code(), Some(BIRTH));
}

// rw#323 fold, Brian 2026-12-14 ("Later replaces"): a second code 1 replaces the first.
#[test]
fn moh_r3_second_code1_replaces() {
    let n = signet();
    let mut m = RestoreModel::new();
    m.scan_public_records(&n, BIRTH).unwrap();
    let r = m.scan_public_records(&n, BIRTH_B).unwrap();
    assert!(r.contains("1 added · 0 already entered."), "{r}");
    assert_eq!(m.birth_code(), Some(BIRTH_B));
    m.scan_public_records(&n, CARD).unwrap();
    let line = panel(m.scan_public_records(&n, SC0));
    // Code 1 counts once (birth, card, one seat check) and is not listed as missing.
    assert!(line.starts_with("Read 3 codes so far."), "{line}");
    assert!(!line.contains("Wallet birth"), "{line}");
}

// rw#323 fold: a code 1 line that does not parse is refused, whatever the wording.
#[test]
fn moh_r3_unparseable_code1_refused() {
    let n = signet();
    let mut m = RestoreModel::new();
    for bad in [
        "wallet birth: signet 12x 2026-12-14 Owner",
        "wallet birth: signet 301234 2026-13-14 Owner",
    ] {
        assert!(m.scan_public_records(&n, bad).is_err(), "{bad}");
        assert_eq!(m.birth_code(), None);
    }
}

// ---- rw#327 I2: R5 binds the deposit epoch (architect-rw327-i2-epoch-1215) ----------------

/// rw#327 I2 (spec 5.3 R5): R5's epoch is d(0) at the session tip, and a seat counts only at the
/// epoch its W4 matched at; a seat entry without "epoch" (written before this rule) is epoch 0's.
#[test]
fn moh_r5_count_follows_the_deposit_epoch() {
    let with_seat = |epoch: Option<u64>| {
        let mut seat = json!({ "letter": "P", "fp": "5d388376", "fp_at": "2026-12-15",
            "registered_at": "2026-12-15", "address_at": "2026-12-15" });
        if let Some(e) = epoch {
            seat["epoch"] = json!(e);
        }
        let record = json!({ "schema": 1, "birth": null, "scan_from": 300_000,
            "missing": null, "seats": [seat] });
        let mut draft = ws::restore_set().to_draft();
        draft.retain(|r| r.kind != KIND_WALLET_STATE);
        draft.push(refugium_view::saveload::format::Record {
            kind: KIND_WALLET_STATE,
            tier: 2,
            data: serde_json::to_vec(&record).unwrap(),
        });
        let mut m = RestoreModel::new();
        assert!(m.from_draft(&draft));
        m
    };
    for (h, d) in [(TIP, 0u64), (1_235_000, 1), (1_300_000, 2)] {
        let (node, _sc) = node_at(h);
        for (entry, at) in [(None, 0u64), (Some(0), 0), (Some(1), 1), (Some(2), 2)] {
            let mut m = with_seat(entry);
            m.device_epoch_refresh(&node);
            assert_eq!(m.device_epoch(), Some(d), "d(0) at tip {h}");
            assert_eq!(m.device_counted('P'), at == d, "entry {entry:?} at tip {h}");
            let offer = m.device_offer().expect("R5 is offered");
            assert_eq!(offer.line.is_some(), at != d, "entry {entry:?} at tip {h}");
            assert_eq!(offer.primary, at != d);
        }
    }
    // The epoch is read again when the card changes at the same tip (the GUI draws while the card
    // is typed, before the Check's tip read, which can be the same block).
    let (node, _sc) = node_at(1_300_000);
    let mut m = RestoreModel::new();
    m.device_epoch_refresh(&node);
    assert_eq!(m.device_epoch(), None, "no card, no epoch");
    assert!(!m.edit_card(CARD));
    m.device_epoch_refresh(&node);
    assert_eq!(
        m.device_epoch(),
        Some(2),
        "the typed card's d(0) at the same tip"
    );
    // W3's registration file is member (2, 0)'s policy at tip 1,300,000 (mr refuses epoch 0's there).
    let (node, _sc) = node_at(1_300_000);
    let mut m = ws::restore_set();
    m.device_epoch_refresh(&node);
    let file = m
        .device_registration_file(&node)
        .expect("d(0)'s policy registers");
    let file: Value = serde_json::from_slice(&file.bytes).unwrap();
    assert!(
        file["desc_template"]
            .as_str()
            .unwrap()
            .contains("after(1391072)"),
        "{file}"
    );
    // No session tip: no deposit epoch, so no R5 (it names no lock it cannot read).
    let node = Node::new(Network::signet(), resolve());
    assert_eq!(node.session_tip(), None);
    let mut m = with_seat(Some(0));
    m.device_epoch_refresh(&node);
    assert_eq!(m.device_epoch(), None);
    assert!(m.device_offer().is_none());
}

/// A device key, scanned or in a `seat key:` line, registers its device and
/// shows the first address as the seat's `mk1` plate does.
#[test]
fn moh_restore_device_key_registers() {
    let marked = ws::REC1;
    let record = ws::REC1.strip_prefix("@1=").unwrap();
    let (origin, key) = record.split_once(']').unwrap();
    let (fp, path) = origin[1..].split_once('/').unwrap();
    let line = format!(
        "seat key: seat @1 (letter P): origin path m/{}, xpub {key}, fingerprint {fp}",
        path.replace('h', "'")
    );
    let run = |own: &str| {
        let (mut node, sc) = node_at(TIP);
        let mut m = ws::model(CARD, &[&format!("@0={PLATE0}")], &[SC0, SC1]);
        m.scan_public_records(&node, own).unwrap();
        m.device_epoch_refresh(&node);
        let file = m
            .device_registration_file(&node)
            .unwrap_or_else(|e| panic!("{own}: {e}"));
        m.device_open();
        let press = |m: &mut RestoreModel, node: &Node, label: &str| {
            let v = m.device_view(node).unwrap();
            let i = v.buttons.iter().position(|b| b == label).unwrap();
            m.device_press(node, i, ws::NOW);
        };
        m.device_press(&node, 1, ws::NOW);
        m.device_edit("5d388376");
        press(&mut m, &node, "Check");
        press(&mut m, &node, "Done");
        let call = m.begin_device_address(&mut node).expect("an address job");
        sc.reply(Method::GetBlockchainInfo, ws::tip_reply(TIP, mt(TIP)));
        sc.reply(Method::DeriveAddresses, json!(["tb1qcore"]));
        let mut core = sc.clone();
        let done = ws::big(|| {
            refugium_view::create::walk_address::run_walk_address(
                call,
                &mut core,
                &ws::CLOCK,
                &refugium_view::balance::RealAddressApi,
                &refugium_view::restore::RealApi,
            )
        });
        m.finish_device_address(&mut node, done);
        (file, format!("{:?}", m.device_view(&node)))
    };
    let want = run(&format!("@1={PLATE1}"));
    for own in [record, marked, line.as_str()] {
        assert_eq!(run(own), want, "{own}");
    }
}

#[test]
fn pre_unix_wallet_birth_scans_from_genesis() {
    for date in ["0000-01-01", "1969-12-31", "1970-01-01"] {
        let code = format!("wallet birth: signet 301234 {date} Owner and Heir");
        let (mut node, sc, mut m) = read_at(Some(&code), 500);
        assert_eq!(m.birth_code(), Some(code.as_str()));
        // Block 0 pays nobody: the whole chain is read from block 1.
        let start = run_at(&mut m, &mut node, &sc, 500, &[]);
        assert_eq!(start, Some(1), "{date}");
        assert_eq!(state(&m)["scan_from"], json!(0), "{date}");
    }
}

/// A search that ends after the holder connected a node by hand keeps the holder's node, whatever
/// it found: at any step the node would change with no word, and a node still syncing would take
/// the place of a synced one.
#[test]
fn moh_r2_late_search_keeps_the_holders_own_node() {
    let net = Network::signet();
    let (own, a, b) = (cand("/own", 38400), cand("/a", 38332), cand("/b", 38333));
    let syncing = || Fake {
        synced: false,
        ..good()
    };
    let make = |x: Fake, y: Fake| fleet(&[(&own, good()), (&a, x), (&b, y)]);
    let find =
        |cs: &[Candidate], x: Fake| discover::discover(net, cs, &*make(x, good()), &FixedClock);
    for (what, late) in [
        ("one", find(std::slice::from_ref(&a), good())),
        (
            "one still syncing",
            find(std::slice::from_ref(&a), syncing()),
        ),
        ("two", find(&[a.clone(), b.clone()], good())),
        ("none", find(&[], good())),
    ] {
        for step in [1, 2, 3, 5] {
            let mut node = Node::new(net, resolve());
            let mut m = RestoreModel::new();
            node.edit_port("38400");
            node.edit_cookie_file("/own/signet/.cookie");
            node.connect_with(&*make(good(), good()), &FixedClock, &resolve)
                .unwrap();
            assert_eq!(node.state(), &NodeState::Synced);
            assert!(m.open_step(step));
            let epoch = node.results_epoch();
            m.apply_discovery(&mut node, net, late.clone());
            assert_eq!(node.state(), &NodeState::Synced, "{what} at step {step}");
            assert_eq!(
                node.connected_to().unwrap().0,
                38400,
                "{what} at step {step}"
            );
            assert_eq!(node.results_epoch(), epoch, "{what} at step {step}");
            assert_eq!(m.current_step(), step, "{what} at step {step}");
            assert_eq!(m.r2_page(&node), R2Page::Connected, "{what} at step {step}");
        }
    }
}

/// The same for a node typed or connected while the search runs and not (yet) synced: neither the
/// node nor its fields change. A search that starts after the typing is the holder's own.
#[test]
fn moh_r2_late_search_keeps_a_node_typed_meanwhile() {
    let net = Network::signet();
    let (own, a) = (cand("/own", 38400), cand("/a", 38332));
    let found = discover::discover(
        net,
        std::slice::from_ref(&a),
        &*fleet(&[(&a, good())]),
        &FixedClock,
    );
    let syncing = Fake {
        synced: false,
        ..good()
    };
    for (what, answers) in [
        ("not connected yet", None),
        ("connecting", Some(None)),
        ("still syncing", Some(Some(syncing))),
        ("no answer", Some(Some(Fake { ..good() }))),
    ] {
        let mut node = Node::new(net, resolve());
        let mut m = RestoreModel::new();
        m.begin_search(&node);
        node.edit_port("38400");
        node.edit_cookie_file("/own/signet/.cookie");
        let mut running = None;
        match answers {
            None => {}
            Some(None) => running = Some(node.begin_connect(&resolve).unwrap()),
            Some(Some(f)) => {
                let nodes = [(&own, f)];
                let nodes = if what == "no answer" {
                    &[][..]
                } else {
                    &nodes[..]
                };
                node.connect_with(&*fleet(nodes), &FixedClock, &resolve)
                    .unwrap();
            }
        }
        let before = (node.state().clone(), node.connected_to().map(|c| c.0));
        m.apply_discovery(&mut node, net, found.clone());
        assert_eq!(node.port_field(), "38400", "{what}");
        assert_eq!(node.cookie_field(), "/own/signet/.cookie", "{what}");
        assert_eq!(
            (node.state().clone(), node.connected_to().map(|c| c.0)),
            before,
            "{what}"
        );
        assert_eq!(m.current_step(), 1, "{what}");
        assert_eq!(node.running().is_some(), running.is_some(), "{what}");
    }
    let mut node = Node::new(net, resolve());
    let mut m = RestoreModel::new();
    node.edit_port("38400");
    m.begin_search(&node);
    m.apply_discovery(&mut node, net, found);
    assert_eq!(node.connected_to().map(|c| c.0), Some(38332));
}

/// Create's finish watches its own wallet with the holder's wallet set aside: neither the birth
/// nor the scan start it finds may enter the holder's saved work. That wallet, restored on
/// another Core, would start its scan after its first payments.
#[test]
fn moh_5_3_create_finish_leaves_the_holders_wallet_state() {
    use refugium_view::restore::HeldInputs;
    use refugium_view::saveload::format::Record;
    let mut birth = birth_json(301_234, false);
    birth["name"] = json!("Wallet A");
    let mine = json!({"schema": 1, "birth": birth, "scan_from": 301_090, "missing": null,
        "seats": []});
    let state_of = |m: &RestoreModel| -> Option<Value> {
        m.to_draft()
            .iter()
            .find(|r| r.kind == KIND_WALLET_STATE)
            .map(|r| serde_json::from_slice(&r.data).unwrap())
    };
    let restored_scan = |saved: &[Record]| {
        let (mut node, sc) = node_at(TIP);
        let mut m = RestoreModel::new();
        assert!(m.from_draft(saved));
        check_tip(&mut m, &mut node, &sc, TIP);
        run_at(&mut m, &mut node, &sc, TIP, &[])
    };
    for saved in [true, false] {
        let what = format!("saved {saved}");
        let (mut node, sc, base) = read_at(None, 311_000);
        let texts = |v: Vec<&refugium_view::field_guard::GuardedText>| -> Vec<String> {
            v.iter().map(|t| t.text().to_owned()).collect()
        };
        let given = HeldInputs {
            card: base.card_values(),
            digest: base.digest_value().unwrap_or_default(),
            plates: texts(base.plates()),
            seat_checks: texts(base.seat_checks()),
            born: None,
        };
        let mut draft = base.to_draft();
        if saved {
            draft.push(Record {
                kind: KIND_WALLET_STATE,
                tier: 2,
                data: serde_json::to_vec(&mine).unwrap(),
            });
        }
        let mut m = RestoreModel::new();
        assert!(m.from_draft(&draft), "{what}");
        let before = state_of(&m);
        assert_eq!(before.is_some(), saved, "{what}");
        m.hold(given);
        check_tip(&mut m, &mut node, &sc, 311_000);
        run_at(&mut m, &mut node, &sc, 311_000, &[]);
        let during = m.to_draft();
        if saved {
            assert_eq!(restored_scan(&during), Some(300_955), "{what}");
        }
        assert_eq!(state_of(&m), before, "{what}: saved during the finish");
        m.release_held();
        assert_eq!(state_of(&m), before, "{what}: after it");
    }
}

// ---- deep-read rw-restore 2026-12-25 ------------------------------------------------------

/// A reading cut off counts for nothing (spec 5.3): the birth stays code 1's, and the next session
/// reads from the same block.
#[test]
fn deep_read_cut_first_scan_never_rolls_the_birth() {
    let (mut node, sc) = node_at(TIP);
    let mut m = read_and_check(Some(BIRTH), &mut node, &sc);
    cut_off(&sc, TIP, &[]);
    ws::watch(&mut m, &mut node, &sc);
    let page = m.restored_page(&node).unwrap();
    assert_eq!(page.codes[0].string, BIRTH, "the page's code 1");

    // The next session: the same page is scanned again.
    let (mut node, sc) = node_at(TIP);
    let mut m = read_and_check(Some(BIRTH), &mut node, &sc);
    let start = run_at(&mut m, &mut node, &sc, TIP, &[]);
    assert_eq!(start, Some(301_099 - 144));
}

/// A registered device counts for the seat and the key it was registered for: an entry with
/// another fingerprint is another card's.
#[test]
fn deep_read_device_of_another_key_never_counts() {
    for (fp, counts) in [("5d388376", true), ("9a6a2580", false)] {
        let seat = json!({ "letter": "P", "fp": fp, "fp_at": "2026-12-15", "epoch": 0,
            "registered_at": "2026-12-15", "address_at": "2026-12-15" });
        let record = json!({ "schema": 1, "birth": null, "scan_from": 300_000,
            "missing": null, "seats": [seat] });
        let mut draft = ws::restore_set().to_draft();
        draft.retain(|r| r.kind != KIND_WALLET_STATE);
        draft.push(refugium_view::saveload::format::Record {
            kind: KIND_WALLET_STATE,
            tier: 2,
            data: serde_json::to_vec(&record).unwrap(),
        });
        let (node, _sc) = node_at(TIP);
        let mut m = RestoreModel::new();
        assert!(m.from_draft(&draft));
        m.device_epoch_refresh(&node);
        assert_eq!(m.device_counted('P'), counts, "{fp}");
        assert_eq!(m.device_offer().unwrap().primary, !counts, "{fp}");
        assert_eq!(m.device_dates('P')[2].is_some(), counts, "{fp}");
    }
}

/// W4's address is one of the deposit epoch it was read at: when the epoch changes while the
/// panel is open, or while the address is being read, it is read again.
#[test]
fn deep_read_w4_reads_the_address_again_at_another_epoch() {
    for late in [false, true] {
        let (mut node, sc) = node_at(TIP);
        let mut m = ws::restore_set();
        m.device_epoch_refresh(&node);
        assert_eq!(m.device_epoch(), Some(0));
        m.device_open();
        m.device_press(&node, 1, ws::NOW);
        m.device_edit("5d388376");
        for label in ["Check", "Done"] {
            let v = m.device_view(&node).unwrap();
            let i = v.buttons.iter().position(|b| b == label).unwrap();
            m.device_press(&node, i, ws::NOW);
        }
        let call = m.begin_device_address(&mut node).expect("an address job");
        let (next, _) = node_at(1_300_000);
        if late {
            m.device_epoch_refresh(&next);
        }
        sc.reply(Method::GetBlockchainInfo, ws::tip_reply(TIP, mt(TIP)));
        sc.reply(Method::DeriveAddresses, json!(["tb1qcore"]));
        let done = ws::big(|| {
            refugium_view::create::walk_address::run_walk_address(
                call,
                &mut sc.clone(),
                &ws::CLOCK,
                &refugium_view::balance::RealAddressApi,
                &refugium_view::restore::RealApi,
            )
        });
        m.finish_device_address(&mut node, done);
        if !late {
            assert!(!m.device_address_due(&node), "W4 shows what was read");
            m.device_epoch_refresh(&next);
        }
        assert_eq!(m.device_epoch(), Some(2));
        assert!(m.device_address_due(&next), "late: {late}");
    }
}

/// A device that showed the address once and shows another one today counts no longer, and the
/// page never asks for coins at an address a device has just contradicted.
#[test]
fn a_device_that_differs_today_counts_no_longer() {
    let (mut node, sc) = node_at(TIP);
    let mut m = ws::restore_set();
    m.device_epoch_refresh(&node);
    for (answer, counts) in [("Yes, it matches", true), ("No, it is different", false)] {
        m.device_open();
        m.device_press(&node, 1, ws::NOW);
        m.device_edit("5d388376");
        for label in ["Check", "Done"] {
            let v = m.device_view(&node).unwrap();
            let i = v.buttons.iter().position(|b| b == label).unwrap();
            m.device_press(&node, i, ws::NOW);
        }
        let call = m.begin_device_address(&mut node).expect("an address job");
        sc.reply(Method::GetBlockchainInfo, ws::tip_reply(TIP, mt(TIP)));
        let core = ws::big(|| {
            mr_codec::api::address(
                support::address_restore_set_index0(),
                mr_codec::api::Network::Signet,
                &mut mr_codec::api::ScriptedIo::new(""),
            )
            .result
            .unwrap()
            .1
            .expect("the first address")
        });
        sc.reply(Method::DeriveAddresses, json!([core]));
        let done = ws::big(|| {
            refugium_view::create::walk_address::run_walk_address(
                call,
                &mut sc.clone(),
                &ws::CLOCK,
                &refugium_view::balance::RealAddressApi,
                &refugium_view::restore::RealApi,
            )
        });
        m.finish_device_address(&mut node, done);
        let v = m.device_view(&node).unwrap();
        let i = v
            .buttons
            .iter()
            .position(|b| b == answer)
            .unwrap_or_else(|| panic!("{:?} {:?}", v.text, v.buttons));
        m.device_press(&node, i, ws::NOW);
        if !counts {
            let v = m.device_view(&node).unwrap();
            let line = v.lines.first().expect("the line on the difference");
            assert!(line.contains("differs"), "{line}");
            assert!(!line.contains("send only to"), "{line}");
        }
        assert_eq!(m.device_counted('P'), counts, "{answer}");
        assert_eq!(m.device_offer().unwrap().line.is_some(), !counts);
        m.device_close();
    }
}

/// Another card typed over an opened wallet's: that wallet's birth, name and devices go with it.
#[test]
fn deep_read_another_card_drops_the_opened_wallets_state() {
    // Another wallet's card over the same two keys (scan_public_kit.rs, `OTHER_CARD`).
    const OTHER: &str =
        "mr1ppgqs30yd2rzqqgl74anyqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmkjra00f9wjrukv";
    let (_node, _sc, a) = rolled();
    let (mut node, sc, mut m) = reopen(&a);
    let old = a.wallet_state().unwrap().code1().unwrap();
    let set_a = m.step5(&node).set_id;
    assert!(!m.edit_card(OTHER));
    m.edit_digest("");
    for i in 0..m.plates().len() {
        m.edit_plate(i, "");
    }
    for i in 0..m.seat_checks().len() {
        m.edit_seat_check(i, "");
    }
    for record in [support::REC0, support::REC1] {
        let i = m.add_plate();
        assert!(!m.edit_plate(i, record));
    }
    ws::check(&mut m, &mut node, &sc);
    let set_b = m.step5(&node).set_id;
    assert_ne!(set_a, set_b);
    assert_ne!(m.birth_code(), Some(old.as_str()), "wallet A's code 1");
    assert_eq!(m.wallet_state(), None, "wallet A's state");
    // The name stands for "open the file again", until another wallet is opened.
    assert_eq!(m.left_name(), Some(ws::N));
    assert!(m.from_setup(&a.to_draft()));
    assert_eq!(m.left_name(), None);
    // The same card typed again is no other card.
    let card = m.card_field().text().to_owned();
    assert!(!m.edit_card(&format!("{card} ")));
    assert!(m.wallet_state().is_some() && m.left_name().is_none());
}

/// A slip in the card field of an opened wallet, and the card typed back: the wallet's state
/// (birth, name, devices) is there again, and a first Watch on another computer keeps the birth.
#[test]
fn deep_read_card_typed_back_brings_its_state_back() {
    let (mut node, sc, mut m) = read_at(Some(BIRTH), 301_300);
    run_at(&mut m, &mut node, &sc, 301_300, &[]);
    let before = state(&m);
    assert_eq!(before["birth"]["name"], "Owner and Heir");

    let (mut node, sc, mut r) = reopen(&m);
    let card = r.card_field().text().to_owned();
    r.edit_card(&format!("{card}q"));
    assert!(
        r.wallet_state_record().is_none(),
        "another card has no state"
    );
    assert_eq!(r.left_name(), Some("Owner and Heir"));
    // A second slip still names the wallet of the file.
    r.edit_card(&format!("{card}qq"));
    assert_eq!(r.left_name(), Some("Owner and Heir"));
    r.edit_card(&card);
    let back = (r.left_name().map(str::to_owned), r.wallet_state_record());
    check_tip(&mut r, &mut node, &sc, 301_300);
    run_at(&mut r, &mut node, &sc, 301_300, &[]);
    assert_eq!(state(&r)["birth"], before["birth"], "after the next Watch");
    assert_eq!(back, (None, m.wallet_state_record()), "before it");
}

/// The card field was cleared, or holds the same card in capitals: the card scanned again is the
/// opened wallet's own, and its state comes back as it does when the card is typed.
#[test]
fn card_scanned_back_brings_its_state_back() {
    let (mut node, sc, mut m) = read_at(Some(BIRTH), 301_300);
    run_at(&mut m, &mut node, &sc, 301_300, &[]);
    let (node, _sc, mut r) = reopen(&m);
    r.edit_card("");
    assert_eq!(r.left_name(), Some("Owner and Heir"));
    r.scan_public_records(&node, CARD).unwrap();
    assert_eq!(r.left_name(), None, "it is the same card");
    assert_eq!(r.wallet_state_record(), m.wallet_state_record());
    // Letters of another size are the same card: nothing goes.
    let card = r.card_field().text().to_owned();
    r.edit_card(&card.to_uppercase());
    assert_eq!(r.left_name(), None, "capitals");
    assert_eq!(r.wallet_state_record(), m.wallet_state_record());
}

/// A node still behind the block the wallet's first scan started at: the run asks it for no block
/// it does not have, and it still watches.
#[test]
fn deep_read_a_start_above_the_nodes_tip_asks_for_no_block() {
    let (_, _, m) = rolled();
    let born = state(&m)["birth"].clone();
    let (mut node, sc) = node_at(200_000);
    let mut r = RestoreModel::new();
    assert!(r.from_setup(&m.to_draft()));
    check_tip(&mut r, &mut node, &sc, 200_000);
    run_at(&mut r, &mut node, &sc, 200_000, &[]);
    assert_eq!(state(&r)["birth"], born);
    let asked = |e: &Event| match e {
        Event::Call {
            method: Method::GetBlockHash,
            params,
            ..
        } => params[0].as_u64(),
        _ => None,
    };
    let highest = sc.events().iter().filter_map(asked).max();
    assert!(
        highest <= Some(200_000),
        "a block the node lacks: {highest:?}"
    );
}

/// A wallet's file that knows no code 1. Its card is cleared, another wallet's code 1 and card are
/// scanned and cleared again, and then its own card is scanned: the other wallet's birth is not its own.
#[test]
fn card_scanned_back_takes_no_other_wallets_code_1() {
    // Another wallet's card over the same two keys (scan_public_kit.rs, `OTHER_CARD`).
    const OTHER: &str =
        "mr1ppgqs30yd2rzqqgl74anyqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmkjra00f9wjrukv";
    let (_, _, m) = late_first_scan(None);
    assert_eq!(state(&m)["birth"], Value::Null);
    let (node, _sc, mut r) = reopen(&m);
    r.edit_card("");
    r.edit_digest("");
    for i in 0..r.plates().len() {
        r.edit_plate(i, "");
    }
    for i in 0..r.seat_checks().len() {
        r.edit_seat_check(i, "");
    }
    r.scan_public_records(&node, BIRTH).unwrap();
    r.scan_public_records(&node, OTHER).unwrap();
    r.edit_card("");
    r.scan_public_records(&node, CARD).unwrap();
    assert_eq!(r.left_name(), None, "it is the same card");
    assert_eq!(r.birth_code(), None, "the other wallet's code 1");
    assert!(r.month_prompt().is_some(), "the scan's start is asked for");
    // A code 1 read with the card itself is the card's.
    r.edit_card("");
    r.scan_public_records(&node, &format!("{BIRTH_B}\n{CARD}"))
        .unwrap();
    assert_eq!(r.birth_code(), Some(BIRTH_B));
}

/// The same with no wallet opened: a code 1 read with one card is not the next card's, whether the
/// first card is cleared or written over. One read before the card is typed stays.
#[test]
fn a_code_1_read_with_one_card_is_not_the_next_cards() {
    const OTHER: &str =
        "mr1ppgqs30yd2rzqqgl74anyqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmkjra00f9wjrukv";
    let (node, _sc) = node_at(TIP);
    for cleared in [true, false] {
        let mut m = RestoreModel::new();
        m.scan_public_records(&node, BIRTH).unwrap();
        m.scan_public_records(&node, OTHER).unwrap();
        if cleared {
            m.edit_card("");
            m.scan_public_records(&node, CARD).unwrap();
        } else {
            m.edit_card(CARD);
        }
        assert_eq!(m.birth_code(), None, "cleared {cleared}");
    }
    let mut m = RestoreModel::new();
    m.scan_public_records(&node, BIRTH).unwrap();
    for n in 1..=CARD.len() {
        m.edit_card(&CARD[..n]);
    }
    m.edit_card(&format!("{CARD}q"));
    m.edit_card(CARD);
    assert_eq!(m.birth_code(), Some(BIRTH), "typed after its code 1");
}

/// Another wallet's card over the same two keys (scan_public_kit.rs, `OTHER_CARD`).
const OTHER_CARD: &str =
    "mr1ppgqs30yd2rzqqgl74anyqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmkjra00f9wjrukv";

/// No wallet opened, or one opened from a file that knows no code 1, with every field emptied.
fn empty_fields(opened: bool) -> (Node, ScriptedCore, RestoreModel) {
    if !opened {
        let (node, sc) = node_at(TIP);
        return (node, sc, RestoreModel::new());
    }
    let (_, _, file) = late_first_scan(None);
    assert_eq!(state(&file)["birth"], Value::Null);
    let (node, sc, mut m) = reopen(&file);
    m.edit_card("");
    m.edit_digest("");
    for i in 0..m.plates().len() {
        m.edit_plate(i, "");
    }
    for i in 0..m.seat_checks().len() {
        m.edit_seat_check(i, "");
    }
    (node, sc, m)
}

/// Take letters off the end of the card field until `keep` are left, one edit for each, as the
/// screen reports each keystroke.
fn delete_card_to(m: &mut RestoreModel, keep: usize) {
    let text = m.card_field().text().to_owned();
    for n in (keep..text.len()).rev() {
        m.edit_card(&text[..n]);
    }
}

/// A card deleted letter by letter passes through cut strings before the field is empty: its code 1
/// goes all the same.
#[test]
fn a_code_1_goes_when_its_card_is_deleted_letter_by_letter() {
    let got = [false, true].map(|opened| {
        let (node, _sc, mut m) = empty_fields(opened);
        m.scan_public_records(&node, BIRTH_B).unwrap();
        m.scan_public_records(&node, OTHER_CARD).unwrap();
        delete_card_to(&mut m, 0);
        assert_eq!(m.card_field().text(), "");
        m.scan_public_records(&node, CARD).unwrap();
        (
            m.birth_code().map(str::to_owned),
            m.month_prompt().is_some(),
        )
    });
    assert_eq!(got, [(None, true), (None, true)], "[no wallet, a file's]");
}

/// A cut rest of one card with another written over it, and a card added below with the first
/// one's line then taken away: the code 1 is the first card's alone.
#[test]
fn a_code_1_goes_when_its_card_is_written_over() {
    let got = [false, true].map(|opened| {
        [false, true].map(|below| {
            let (node, _sc, mut m) = empty_fields(opened);
            m.scan_public_records(&node, BIRTH_B).unwrap();
            m.scan_public_records(&node, OTHER_CARD).unwrap();
            if below {
                m.edit_card(&format!("{OTHER_CARD}\n{CARD}"));
            } else {
                delete_card_to(&mut m, OTHER_CARD.len() / 2);
            }
            m.edit_card(CARD);
            m.birth_code().map(str::to_owned)
        })
    });
    assert_eq!(
        got,
        [[None, None], [None, None]],
        "[no wallet, a file's] of [cut, below]"
    );
}

/// A letter off and on again, or the end of the card deleted and typed again, keeps the code 1;
/// the card it goes with is still this one.
#[test]
fn a_slip_in_the_card_keeps_its_code_1() {
    let (node, _sc) = node_at(TIP);
    let mut m = RestoreModel::new();
    m.scan_public_records(&node, &format!("{BIRTH}\n{CARD}"))
        .unwrap();
    let off = format!("{}q", &CARD[..CARD.len() - 1]);
    assert_ne!(off, CARD);
    m.edit_card(&off);
    assert_eq!(m.birth_code(), Some(BIRTH), "a letter off");
    m.edit_card(CARD);
    delete_card_to(&mut m, CARD.len() / 2);
    assert_eq!(m.birth_code(), Some(BIRTH), "half deleted");
    for n in CARD.len() / 2..=CARD.len() {
        m.edit_card(&CARD[..n]);
    }
    assert_eq!(m.birth_code(), Some(BIRTH), "typed again");
    m.edit_card("");
    assert_eq!(m.birth_code(), None, "the card taken away");
}

/// A card of two strings is one card: a slip in one, or one taken out, keeps the code 1. Another
/// card written over it string by string takes the code with it.
#[test]
fn a_code_1_goes_with_both_strings_of_its_card() {
    let strings = |card: &str| {
        let card = mr_codec::card::decode_string(card, mr_codec::Network::Signet).unwrap();
        mr_codec::chunked::encode_card_chunked(
            &card.header,
            card.descriptor(),
            mr_codec::Network::Signet,
            Some(2),
        )
        .unwrap()
    };
    let (a, b) = (strings(CARD), strings(OTHER_CARD));
    let both = format!("{}\n{}", a[0], a[1]);
    let (node, _sc) = node_at(TIP);
    let mut m = RestoreModel::new();
    m.scan_public_records(&node, BIRTH).unwrap();
    m.edit_card(&a[0]);
    m.edit_card(&both);
    for (field, what) in [
        (format!("{}q\n{}", a[0], a[1]), "a slip in the first string"),
        (a[1].clone(), "the first string taken out"),
        (both.clone(), "both again"),
    ] {
        m.edit_card(&field);
        assert_eq!(m.birth_code(), Some(BIRTH), "{what}");
    }
    m.edit_card(&format!("{}\n{}", a[0], b[1]));
    m.edit_card(&format!("{}\n{}", b[0], b[1]));
    assert_eq!(m.birth_code(), None, "the other card");
}

/// A wallet's state that holds a code 1 comes back with its card while another code 1 is offered:
/// its own wins.
#[test]
fn a_state_with_a_code_1_keeps_it_over_one_offered() {
    let (mut node, sc, mut m) = read_at(Some(BIRTH), 301_300);
    run_at(&mut m, &mut node, &sc, 301_300, &[]);
    let (node, _sc, mut r) = reopen(&m);
    let own = r.birth_code().map(str::to_owned);
    assert!(own.is_some());
    assert_ne!(own.as_deref(), Some(BIRTH_B));
    r.edit_card("");
    r.scan_public_records(&node, BIRTH_B).unwrap();
    r.scan_public_records(&node, CARD).unwrap();
    assert_eq!(r.left_name(), None, "it is the same card");
    assert_eq!(r.birth_code().map(str::to_owned), own);
}

/// A seeded walk over two wallets' cards and codes: scans and typing, cards cleared at once and
/// letter by letter, written over, slipped in, and files opened again. The walk keeps its own
/// record of the card each code 1 was read with: a code 1 held beside a whole card is never one
/// read with the other card.
#[test]
fn walk_a_code_1_is_never_held_beside_another_card() {
    use refugium_view::saveload::format::Record;

    const CARDS: [&str; 2] = [CARD, OTHER_CARD];
    const STEPS: usize = 12_000;

    /// The wallet whose card is whole in the field, when exactly one is.
    fn whole(field: &str) -> Option<usize> {
        let rows: Vec<String> = field
            .lines()
            .map(|l| {
                l.chars()
                    .filter(|c| !c.is_whitespace() && *c != '-')
                    .collect::<String>()
                    .to_ascii_lowercase()
            })
            .collect();
        let held = [0, 1].map(|w| rows.iter().any(|r| r == CARDS[w]));
        match held {
            [true, false] => Some(0),
            [false, true] => Some(1),
            _ => None,
        }
    }

    #[derive(Default)]
    struct Oracle {
        /// The card each code 1 was read with.
        read_with: HashMap<String, usize>,
        /// The last code 1 read that no whole card has been beside yet.
        unmet: Option<String>,
        looks: usize,
        with_a_code: usize,
        faults: Vec<String>,
    }

    impl Oracle {
        fn look(&mut self, m: &RestoreModel, step: usize) {
            let Some(w) = whole(m.card_field().text()) else {
                return;
            };
            if let Some(code) = self.unmet.take() {
                self.read_with.insert(code, w);
            }
            self.looks += 1;
            if let Some(code) = m.birth_code() {
                self.with_a_code += 1;
                if self.read_with.get(code) != Some(&w) {
                    self.faults
                        .push(format!("step {step}: {code} beside card {w}"));
                }
            }
        }

        fn edit(&mut self, m: &mut RestoreModel, text: &str, step: usize) {
            m.edit_card(text);
            self.look(m, step);
        }
    }

    let born = |name: &str| {
        let approval = json!({
            "network": "signet", "height": 301_234, "tip_source": "node",
            "median_time": mt(301_234),
        });
        refugium_view::create::a8::wallet_state_record(&approval, name, ws::NOW).unwrap()
    };
    let unborn = late_first_scan(None).2.wallet_state_record().unwrap();
    let file = |w: usize, data: Vec<u8>| -> Vec<Record> {
        let mut m = RestoreModel::new();
        m.edit_card(CARDS[w]);
        let mut records = m.to_draft();
        records.retain(|r| r.kind != KIND_WALLET_STATE);
        records.push(Record {
            kind: KIND_WALLET_STATE,
            tier: 2,
            data,
        });
        records
    };

    let mut seen = Oracle::default();
    let mut files = Vec::new();
    for w in 0..2 {
        let own = file(w, born(&format!("file {w}")));
        let mut m = RestoreModel::new();
        assert!(m.from_setup(&own));
        seen.read_with.insert(m.birth_code().unwrap().to_owned(), w);
        files.push(own);
        files.push(file(w, unborn.clone()));
    }

    // xorshift64, so that every run walks the same way.
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut pick = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        usize::try_from(seed % n as u64).unwrap()
    };

    let (node, _sc) = node_at(TIP);
    let mut m = RestoreModel::new();
    let mut reads = 0;
    let mut brought_back = 0;
    for step in 0..STEPS {
        let w = pick(2);
        let text = m.card_field().text().to_owned();
        let left = m.left_name().is_some();
        let mut reopened = false;
        match pick(10) {
            // A scan of a code 1, of a card, or of both.
            0..=2 => {
                let what = pick(3);
                reads += 1;
                let code = format!("wallet birth: signet 301234 2026-12-14 read {reads}");
                let records = match what {
                    0 => code.clone(),
                    1 => CARDS[w].to_owned(),
                    _ => format!("{code}\n{}", CARDS[w]),
                };
                if m.scan_public_records(&node, &records).is_ok() && what != 1 {
                    seen.unmet = Some(code);
                }
                seen.look(&m, step);
            }
            // The card cleared, or written over, at once.
            3 => seen.edit(&mut m, "", step),
            4 => seen.edit(&mut m, CARDS[w], step),
            // A card typed from its first letter over whatever is there.
            5 => {
                for n in 1..=CARDS[w].len() {
                    seen.edit(&mut m, &CARDS[w][..n], step);
                }
            }
            // Letters taken off the end: all of them, or some.
            6 => {
                let keep = if pick(2) == 0 {
                    0
                } else {
                    pick(text.len() + 1)
                };
                for n in (keep..text.len()).rev() {
                    seen.edit(&mut m, &text[..n], step);
                }
            }
            // A slip, mended.
            7 => {
                if !text.is_empty() {
                    let at = pick(text.len());
                    let off = format!("{}b{}", &text[..at], &text[at + 1..]);
                    seen.edit(&mut m, &off, step);
                    seen.edit(&mut m, &text, step);
                }
            }
            // A card added below, and the lines above it taken away.
            8 => {
                seen.edit(&mut m, &format!("{text}\n{}", CARDS[w]), step);
                seen.edit(&mut m, CARDS[w], step);
            }
            // A file opened, or the wallet saved and opened again.
            _ => {
                let own = m.to_draft();
                let which = pick(files.len() + 1);
                assert!(m.from_setup(files.get(which).unwrap_or(&own)));
                seen.unmet = None;
                reopened = true;
                seen.look(&m, step);
            }
        }
        brought_back += usize::from(!reopened && left && m.left_name().is_none());
    }
    assert!(
        seen.faults.is_empty(),
        "{} faults in {} looks, the first: {:?}",
        seen.faults.len(),
        seen.looks,
        seen.faults.first()
    );
    println!(
        "looks {}, with a code 1 {}, states brought back {brought_back}",
        seen.looks, seen.with_a_code
    );
    // The walk does reach what it is for.
    assert!(seen.looks > 500, "{}", seen.looks);
    assert!(seen.with_a_code > 100, "{}", seen.with_a_code);
    assert!(brought_back > 20, "{brought_back}");
}

/// A request before the floor rereads from the requested month, including after a reopen.
#[test]
fn moh_earlier_month_after_a_floor_scan_is_read() {
    for close in [false, true] {
        let (mut node, sc, mut m) = first_scan(TIP, &[]);
        if close {
            m.clear();
            m.open(&node);
            m = read_and_check(None, &mut node, &sc);
        }
        m.set_month(9, "2026");
        let start = h_at(TIP, utc(2026, 8, 1)) - 144;
        assert!(start < 300_000);
        assert_eq!(run_at(&mut m, &mut node, &sc, TIP, &[]), Some(start));
    }
}

#[test]
fn moh_earlier_month_after_scan_again_from_the_floor_is_read() {
    let (mut node, sc) = node_at(TIP);
    let mut m = read_and_check_in_may(None, &mut node, &sc);
    m.set_month(LATE_MONTH.0, LATE_MONTH.1);
    run_at(&mut m, &mut node, &sc, TIP, &[]);
    assert_eq!(
        scan_again_at(&mut m, &mut node, &sc, TIP, &[]),
        Some(300_000)
    );
    m.set_month(9, "2026");
    assert_eq!(
        run_at(&mut m, &mut node, &sc, TIP, &[]),
        Some(h_at(TIP, utc(2026, 8, 1)) - 144)
    );
}

#[test]
fn moh_a_month_the_held_scan_covers_does_not_restart() {
    for initial in [0, 3] {
        let (mut node, sc) = node_at(TIP);
        let mut m = read_and_check_in_may(None, &mut node, &sc);
        if initial != 0 {
            m.set_month(initial, "2027");
        }
        let start = run_at(&mut m, &mut node, &sc, TIP, &[]).unwrap();
        assert_eq!(
            start,
            if initial == 0 {
                300_000
            } else {
                h_at(TIP, utc(2027, 2, 1)) - 144
            }
        );
        for month in [initial, 5] {
            if month != 0 {
                m.set_month(month, "2027");
            }
            assert_eq!(run_at(&mut m, &mut node, &sc, TIP, &[]), None);
            assert_eq!(m.missing_line(&node).is_some(), initial != 0);
        }
    }
}
