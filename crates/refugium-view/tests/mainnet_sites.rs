//! A Mainnet window: each site that treats networks differently, with Bitcoin's main network bound
//! first. nextest runs each test in its own process, which the process-wide binding needs. The
//! keys are the signet fixtures' public keys written as mainnet records: nobody pays to them.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/c69.rs"]
mod c69;
#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
#[allow(dead_code)]
mod support;

use std::path::{Path, PathBuf};
use std::str::FromStr;

use miniscript::bitcoin::NetworkKind;
use miniscript::bitcoin::bip32::Xpub;
use mr_codec::api::Network as MrNetwork;
use mr_codec::sitting::handback;
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Network, Node, NodeState};
use refugium_view::create::{CreateModel, RealApi, sitting, texts};
use refugium_view::restore::config_dir::{ConfigEnv, ConfigOs, config_dir};
use refugium_view::restore::{self, RestoreModel};
use refugium_view::saveload::format::{Body, Item, KIND_CREATE_DRAFT, KIND_NETWORK, Record};
use refugium_view::saveload::items::foreign_among;

use c69::{CLOCK, big};

/// SLIP-132 test vector 1, BIP 84.
const ZPUB: &str = "zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs";
const TIP: u64 = 968_900;
const TIP_TIME: u64 = 1_790_985_704;

fn bind() {
    assert!(Network::mainnet().bind_session());
}

/// A fixture's `[fp/270028h/1h/..]tpub…` record as the same key's mainnet record.
fn main_record(record: &str) -> String {
    let (origin, key) = record.split_once(']').unwrap();
    let mut key = Xpub::from_str(key).unwrap();
    key.network = NetworkKind::Main;
    let origin = origin
        .replacen("/1h/", "/0h/", 1)
        .replacen("/1'/", "/0'/", 1);
    format!("{origin}]{key}")
}

fn tip_reply(chain: &str) -> serde_json::Value {
    serde_json::json!({"chain": chain, "blocks": TIP, "headers": TIP, "time": c69::NOW,
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false})
}

fn connected() -> (Node, ScriptedCore) {
    let sc = ScriptedCore::new().synced_but(c69::NOW, Method::GetBlockchainInfo, tip_reply("main"));
    let resolve = || PathBuf::from("/nonexistent/.cookie");
    let mut node = Node::new(Network::mainnet(), resolve());
    node.connect_with(&sc.factory(), &CLOCK, &resolve).unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
    (node, sc)
}

fn mint(m: &mut CreateModel) {
    let (mut node, sc) = connected();
    sc.reply(Method::GetBlockchainInfo, tip_reply("main"));
    let mut core = sc.clone();
    big(|| m.mint(&mut node, &mut core, &CLOCK, &RealApi)).unwrap();
}

/// Mint makes a card from `xpub` records at coin type 0, through the real codec.
#[test]
fn mainnet_mint_makes_a_card() {
    bind();
    let mut m = c69::preset_example();
    assert!(!m.edit_key(0, &main_record(support::REC0)));
    m.edit_key(1, &main_record(support::REC1));
    mint(&mut m);
    assert!(m.minted().is_some(), "{:?}", m.refused());
}

/// `xpub` records at coin type 1 are refused by the codec, with no card.
#[test]
fn mainnet_mint_refuses_coin_type_1() {
    bind();
    let mut m = c69::preset_example();
    for (seat, record) in [support::REC0, support::REC1].into_iter().enumerate() {
        m.edit_key(seat, &main_record(record).replacen("/0h/", "/1h/", 1));
    }
    mint(&mut m);
    assert!(m.minted().is_none());
    let lead = m.mint_shown().unwrap().lead().join("\n");
    assert!(
        lead.contains("mr: every key is at its seat's path on a test network"),
        "{lead}"
    );
}

/// A test network's keys are refused by the codec, with no card.
#[test]
fn mainnet_mint_refuses_tpub_keys() {
    bind();
    let mut m = c69::preset_example();
    for (seat, record) in [support::REC0, support::REC1].into_iter().enumerate() {
        m.edit_key(seat, &record.replacen("/1h/", "/0h/", 1));
    }
    mint(&mut m);
    assert!(m.minted().is_none());
    let lead = m.mint_shown().unwrap().lead().join("\n");
    assert!(
        lead.contains("but `--network` is main: export each key named again"),
        "{lead}"
    );
}

/// The Build my own example of the sitting rows: Alice Creator, Bob Co-signer, Carol Heir; one
/// vault with Alice and Bob's Multisig path and Carol's Primary heir path.
fn sitting_example() -> CreateModel {
    use refugium_view::create::Role;
    use refugium_view::create::menu::path::PathKind;
    use refugium_view::create::menu::{Band, RefugeId};
    fn person(m: &mut CreateModel, name: &str, role: Role) -> refugium_view::create::RowId {
        let id = m.add_person();
        m.set_person_name(id, name);
        m.tick_role(id, role, true);
        id
    }
    fn add_path(
        m: &mut CreateModel,
        r: RefugeId,
        ticked: &[refugium_view::create::RowId],
        kind: PathKind,
    ) {
        m.open_picker(r);
        for t in ticked {
            m.picker_tick(*t, true);
        }
        m.picker_choose(kind);
        m.picker_add().expect("the path is added");
    }
    let mut m = CreateModel::new();
    m.set_now(1_790_985_704);
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = person(&mut m, "Bob", Role::Cosigner);
    let c = person(&mut m, "Carol", Role::Heir);
    let vault = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, vault, &[a, b], PathKind::Multisig);
    add_path(&mut m, vault, &[c], PathKind::PrimaryHeir);
    m
}

/// The exported plan names `main`, and its anchor call is on the codec's main network.
#[test]
fn mainnet_sitting_plan_names_main() {
    bind();
    let mut m = sitting_example();
    let dir = std::env::temp_dir().join(format!("mainnet-sites-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    m.choose_sitting_folder(dir.clone());
    let node = Node::new(Network::mainnet(), PathBuf::from("/nonexistent/.cookie"));
    let out = big(|| m.export_plan(&node, &RealApi));
    let _ = std::fs::remove_dir(&dir);
    assert!(matches!(out, sitting::ExportOutcome::Written(_)), "{out:?}");
    let text = String::from_utf8(m.exported_plan().unwrap().to_vec()).unwrap();
    assert_eq!(text.lines().nth(1), Some("network main"));
}

#[test]
fn mainnet_phone_paths_are_coin_type_0() {
    use refugium_view::create::phone::phone_paths;
    assert_eq!(
        phone_paths(MrNetwork::Main),
        ["m/86h/0h/0h", "m/84h/0h/0h", "m/49h/0h/0h", "m/44h/0h/0h"]
    );
    assert_eq!(
        phone_paths(MrNetwork::Signet),
        ["m/86h/1h/0h", "m/84h/1h/0h", "m/49h/1h/0h", "m/44h/1h/0h"]
    );
}

#[test]
fn mainnet_window_facts() {
    bind();
    assert_eq!(restore::session_network(), MrNetwork::Main);
    assert_eq!(refugium_view::balance::sbtc(1), "0.00000001 BTC");
    let env = ConfigEnv {
        xdg_config_home: Some("/app".into()),
        ..Default::default()
    };
    assert_eq!(
        config_dir(ConfigOs::Unix, &env).unwrap(),
        Path::new("/app/refugium/main")
    );
}

#[test]
fn mainnet_drafts_keep_to_their_network() {
    bind();
    let mut create = CreateModel::new();
    let draft = create.to_draft();
    assert!(create.from_draft(&draft));
    let mut data: serde_json::Value = serde_json::from_slice(&draft).unwrap();
    assert_eq!(data["network"], "main");
    data["network"] = "signet".into();
    assert!(!create.from_draft(&serde_json::to_vec(&data).unwrap()));

    let mut restore = RestoreModel::new();
    let records = restore.to_draft();
    assert!(restore.from_draft(&records));
    let mark = |data: &[&[u8]]| -> Vec<Record> {
        let mut v = records.clone();
        v.retain(|r| r.kind != KIND_NETWORK);
        v.extend(data.iter().map(|d| Record {
            kind: KIND_NETWORK,
            tier: 1,
            data: d.to_vec(),
        }));
        v
    };
    assert!(restore.from_draft(&mark(&[b"main"])));
    for (case, bad) in [
        ("no mark", mark(&[])),
        ("two marks", mark(&[b"main", b"main"])),
        ("signet", mark(&[b"signet"])),
        ("the other spelling", mark(&[b"mainnet"])),
        ("not text", mark(&[&[0xff]])),
    ] {
        assert!(!restore.from_draft(&bad), "{case}: draft");
        assert!(!restore.from_setup(&bad), "{case}: setup");
    }
}

#[test]
fn mainnet_file_of_another_network_is_named() {
    bind();
    let item = |kind: u8, record: Record| Item {
        id: [1; 16],
        kind,
        saved_at: 1,
        records: vec![record],
    };
    let create = |chain: &str| {
        item(
            1,
            Record {
                kind: KIND_CREATE_DRAFT,
                tier: 2,
                data: format!("{{\"network\":\"{chain}\"}}").into_bytes(),
            },
        )
    };
    let restore = |kind: u8, chain: &str| {
        item(
            kind,
            Record {
                kind: KIND_NETWORK,
                tier: 1,
                data: chain.as_bytes().to_vec(),
            },
        )
    };
    for (items, want) in [
        (vec![create("signet")], Some("Signet")),
        (vec![restore(2, "testnet4")], Some("Testnet4")),
        (vec![restore(3, "signet")], Some("Signet")),
        (
            vec![create("main"), restore(3, "testnet4"), create("signet")],
            Some("Testnet4"),
        ),
        (vec![create("main")], None),
        (vec![restore(2, "regtest")], None),
        (vec![], None),
    ] {
        assert_eq!(foreign_among(&Body { items }, true), want);
    }
}

/// The same in a signet window: a mainnet item is named only by a program that offers mainnet.
#[test]
fn signet_file_of_mainnet_is_named_only_where_offered() {
    let body = Body {
        items: vec![Item {
            id: [1; 16],
            kind: 3,
            saved_at: 1,
            records: vec![Record {
                kind: KIND_NETWORK,
                tier: 2,
                data: b"main".to_vec(),
            }],
        }],
    };
    assert_eq!(foreign_among(&body, true), Some("Mainnet"));
    assert_eq!(foreign_among(&body, false), None);
}

#[test]
fn mainnet_texts() {
    use refugium_view::balance::no_signer_text;
    let (main, signet, testnet4) = (Network::mainnet(), Network::signet(), Network::testnet4());
    let key = texts::key_record_text(main);
    assert!(
        key.starts_with("A key record looks like `[9a6a2580/270028h/0h/0h]xpub6CUGRUo…`: "),
        "{key}"
    );
    assert!(
        key.contains("then the extended public key (xpub on mainnet). "),
        "{key}"
    );
    assert!(!key.contains("tpub") && !key.contains("signet"), "{key}");
    assert!(texts::key_record_text(testnet4).contains("(tpub on testnet4)"));
    assert_eq!(texts::key_record_text(signet), texts::KEY_RECORD_TEXT);

    let reg = texts::register_refused(main);
    assert!(reg.contains("If it says \"wrong chain\", set Danger Zone > Testnet Mode to Bitcoin, then register again. If it says a wallet"), "{reg}");
    assert_eq!(texts::register_refused(signet), texts::REGISTER_REFUSED);
    assert!(texts::register_refused(testnet4).contains("(Testnet4 on signet)"));

    assert_eq!(
        no_signer_text(main, 7),
        "This version cannot show it on a signer. This is real money: before anyone sends to it, open this wallet on a signer it is registered on and check that its receive address at index 7 is this one."
    );
    assert_eq!(
        no_signer_text(testnet4, 7),
        "This version cannot show it on a signer. On testnet4 you may use it without that check."
    );
    assert_eq!(
        sitting::networked_text(main),
        "The sitting ran on a computer with a network (the hand-back says so). This wallet is for real money, and a seed made on such a computer can be stolen without a sign. Run a new sitting on the mr-sitting-stick or an offline computer, unless you accept that risk."
    );
    assert!(sitting::networked_text(testnet4).contains("On testnet4 this is allowed"));
}

#[test]
fn mainnet_practice_handback_is_refused() {
    for (practice, network, want) in [
        (true, Network::mainnet(), true),
        (false, Network::mainnet(), false),
        (true, Network::signet(), false),
        (true, Network::testnet4(), false),
    ] {
        assert_eq!(sitting::practice_refused(practice, network), want);
    }
}

/// The sitting's plan of [`sitting_example`], exported and approved, and its folder.
fn approved() -> (CreateModel, PathBuf) {
    let mut m = sitting_example();
    let dir = std::env::temp_dir().join(format!("mainnet-approved-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    m.choose_sitting_folder(dir.clone());
    let node = Node::new(Network::mainnet(), PathBuf::from("/nonexistent/.cookie"));
    let out = big(|| m.export_plan(&node, &RealApi));
    assert!(matches!(out, sitting::ExportOutcome::Written(_)), "{out:?}");
    (m, dir)
}

/// The fixture's hand-back, from a practice run or not.
fn hand_back(practice: bool) -> Vec<u8> {
    let mut h = handback::parse(include_bytes!("fixtures/w2/handback-example.txt")).unwrap();
    h.practice = practice;
    handback::write(&h)
}

/// A practice run's hand-back is refused by the offline program's call and in a result file.
#[test]
fn mainnet_practice_handback_is_refused_where_it_is_read() {
    bind();
    let (mut m, dir) = approved();
    m.set_sibling_tick(true);
    let tip = refugium_node::node::Tip {
        blocks: TIP,
        mediantime: TIP_TIME,
    };
    big(|| m.approve_offline_sitting(tip)).unwrap();
    let approval = m.retained_offline_approval().unwrap().clone();
    let result = m.offline_return_path().unwrap();
    let mut told = |practice| {
        let text = String::from_utf8(hand_back(practice)).unwrap();
        let finalizer = big(|| CreateModel::offline_request(&approval, Some(&text))).unwrap_err();
        // The result file is named after the approval's digest.
        let name = result.file_stem().unwrap().to_str().unwrap();
        let file = serde_json::json!({"format": "refugium-offline-result-2", "receipt": {},
            "core": {"approval": name.strip_prefix("refugium-result-").unwrap(), "handback": text}});
        std::fs::write(&result, file.to_string()).unwrap();
        let read = match big(|| m.read_handback(None)) {
            sitting::ReadOutcome::Refused(t) => t,
            other => panic!("{other:?}"),
        };
        [finalizer, read]
    };
    let (practice, real) = (told(true), told(false));
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(practice, [refugium_words::create::W2_HB_08; 2]);
    assert!(!real.iter().any(|t| t == refugium_words::create::W2_HB_08));
}

/// The offline program takes a mainnet approval only where mainnet is offered.
#[test]
fn mainnet_approval_follows_the_switch_in_the_finalizer() {
    bind();
    let (mut m, dir) = approved();
    m.set_sibling_tick(true);
    let tip = refugium_node::node::Tip {
        blocks: TIP,
        mediantime: TIP_TIME,
    };
    big(|| m.approve_offline_sitting(tip)).unwrap();
    let request = serde_json::json!({"approval": m.retained_offline_approval().unwrap(),
        "handback": null, "owner_heir": true});
    std::fs::remove_dir_all(&dir).unwrap();
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_mr-finalize-sitting"))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    std::io::Write::write_all(&mut stdin, request.to_string().as_bytes()).unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let (stdout, stderr) = (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    );
    if refugium_node::node::MAINNET {
        assert_eq!((stdout.as_str(), stderr.as_str()), ("\"ready\"", ""));
    } else {
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(stderr, "Unsupported offline wallet network.\n");
    }
}

/// Create's key field names the plain form of this network's keys.
#[test]
fn mainnet_create_key_in_a_wallet_form_names_xpub() {
    bind();
    let mut m = c69::preset_example();
    m.edit_key(0, ZPUB);
    assert_eq!(
        m.key_field(0).refusal().unwrap(),
        "This key is in a wallet-specific form (zpub…). Export it from your signer as a plain xpub key record, `[fingerprint/path]xpub…`, at this seat's path."
    );
}

/// Restore: a mainnet key reads, a test network's key and a wallet form are refused, each with
/// its own reason.
#[test]
fn mainnet_restore_key_reasons() {
    use refugium_words::restore as words;
    bind();
    let refusal = |entry: &str| {
        let mut m = RestoreModel::new();
        m.add_plate();
        m.edit_plate(0, entry);
        m.plate_refusal(0)
    };
    let told = |reason: &str| {
        Some(format!(
            "Entry 1 is a key from a signing device, but it does not read: {reason}. Enter it as [fingerprint/path] and then the key, with nothing after it."
        ))
    };
    assert_eq!(refusal(&main_record(support::REC0)), None);
    assert_eq!(refusal(support::REC0), told(words::DEVICE_KEY_TEST_NETWORK));
    assert_eq!(
        refusal(&format!("[9a6a2580/84'/0'/0']{ZPUB}")),
        told(&words::device_key_wallet_form_main("zpub"))
    );
    assert_eq!(
        refusal(
            "[9a6a2580/84'/1'/0']vpub5Y6cjg78GGuNLsaPhmYsiw4gYX3HoQiRBiSwDaBXKUafCt9bNwWQiitDk5VZ5BVxYnQdwoTyXSs2JHRPAgjAvtbBrf8ZhDYe2jWAqvZVnsc"
        ),
        told(words::DEVICE_KEY_TEST_NETWORK)
    );
}

#[test]
fn mainnet_restore_distinguishes_two_records_from_a_note() {
    use refugium_words::restore::{DEVICE_KEY_MULTIPLE, DEVICE_KEY_TEXT_AFTER};
    bind();
    let first = main_record(support::REC0);
    for (rest, reason) in [
        (main_record(support::REC1), DEVICE_KEY_MULTIPLE),
        ("owner".to_owned(), DEVICE_KEY_TEXT_AFTER),
    ] {
        let mut m = RestoreModel::new();
        m.add_plate();
        m.edit_plate(0, &format!("{first} {rest}"));
        assert!(
            m.plate_refusal(0)
                .is_some_and(|message| message.contains(reason))
        );
    }
}

#[test]
fn mainnet_signer_instruction_keeps_the_backup_warning() {
    for network in [Network::mainnet(), Network::signet(), Network::testnet4()] {
        assert!(texts::register_refused(network).contains(
            "on a new or empty signer, and not on this one unless its own seed is backed up"
        ));
    }
}
