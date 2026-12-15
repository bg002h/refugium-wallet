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
    // Every chain answers getblockhash 0, so a drop by chain is not hidden by the genesis drop.
    sc.reply(Method::GetBlockHash, serde_json::json!(f.genesis));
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
            genesis: SIGNET_GENESIS,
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

    // The same code 1 twice: the repeat is not counted as added; a different one is refused.
    let mut m = RestoreModel::new();
    let first = m.scan_public_records(&n, BIRTH).unwrap();
    assert!(first.contains("1 added · 0 already entered."), "{first}");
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
