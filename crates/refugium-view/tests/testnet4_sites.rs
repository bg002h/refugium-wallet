//! rw#238 s2 I-1: a Testnet4 window sends each codec-network call to mr as `Testnet`, never the
//! old `Signet` constant. Each test binds Testnet4 first and drives one call site through a
//! recording stand-in (or the text it prints); nextest runs each test in its own process, which
//! the process-wide session binding needs.
//!
//! Not covered here (mr answers identically on `Signet` and `Testnet` for these calls, so no
//! outcome tells them apart): `create/finish.rs` `held_inputs` and `create/late.rs` `MrPlates`
//! (`record_plates`), `create/menu/checks.rs` `too_many_paths` (`parse_template`),
//! `restore/watch.rs` `rescan_rule(..)[1]` (the blockfilter line has no network in it).
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/c69.rs"]
mod c69;
#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
#[allow(dead_code)]
mod support;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use mr_codec::api::{
    CreateRequest, Failure as MrFailure, Io, MintedCard, Network as MrNetwork, Outcome, Report,
};
use refugium_node::node::Network;
use refugium_view::create::sitting::ExportOutcome;
use refugium_view::create::{CreateApi, CreateModel, RealApi as CreateRealApi};

use c69::{CLOCK, big, connected, tip_reply};

fn bind() {
    assert!(Network::testnet4().bind_session());
}

/// The codec network of each call a stand-in saw, by kind.
#[derive(Default)]
struct Seen {
    create: Mutex<Vec<MrNetwork>>,
}

impl Seen {
    fn of(v: &Mutex<Vec<MrNetwork>>) -> Vec<MrNetwork> {
        v.lock().unwrap().clone()
    }
}

struct RecCreate(Arc<Seen>);

impl CreateApi for RecCreate {
    fn create(
        &self,
        req: CreateRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        self.0.create.lock().unwrap().push(network);
        CreateRealApi.create(req, network, io)
    }
}

/// `create/run.rs` `call`: Mint asks mr's `create` on the session's codec network.
#[test]
fn testnet4_mint_calls_create_on_testnet() {
    bind();
    let seen = Arc::new(Seen::default());
    let mut m = c69::preset_example();
    let (mut node, sc) = connected(324_700);
    sc.reply(
        refugium_node::core::Method::GetBlockchainInfo,
        tip_reply(324_700, u64::from(support::TIP_TIME)),
    );
    let mut core = sc.clone();
    big(|| m.mint(&mut node, &mut core, &CLOCK, &RecCreate(Arc::clone(&seen)))).unwrap();
    assert!(m.minted().is_some());
    assert_eq!(Seen::of(&seen.create), [MrNetwork::Testnet]);
}

/// Records the codec network of each epoch, export and address call, and answers like mr.
struct RecWalkApi(Arc<WalkSeen>);

#[derive(Default)]
struct WalkSeen {
    epoch: Mutex<Vec<MrNetwork>>,
    export: Mutex<Vec<MrNetwork>>,
    address: Mutex<Vec<MrNetwork>>,
}

impl refugium_view::balance::AddressApi for RecWalkApi {
    fn address(
        &self,
        req: mr_codec::api::AddressRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<String>> {
        self.0.address.lock().unwrap().push(network);
        refugium_view::balance::RealAddressApi.address(req, network, io)
    }

    fn first_receivable_epoch(
        &self,
        _req: mr_codec::api::FirstReceivableEpochRequest,
        network: MrNetwork,
        _io: &mut dyn Io,
    ) -> refugium_view::balance::FirstEpoch {
        self.0.epoch.lock().unwrap().push(network);
        refugium_view::balance::FirstEpoch::Epoch(0)
    }
}

struct RecWalkRestore(Arc<WalkSeen>);

impl refugium_view::restore::check::RestoreApi for RecWalkRestore {
    fn verify(
        &self,
        req: mr_codec::api::VerifyRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<()> {
        refugium_view::restore::check::RealApi.verify(req, network, io)
    }

    fn export(
        &self,
        req: mr_codec::api::ExportRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Vec<mr_codec::api::WatchDescriptor>> {
        self.0.export.lock().unwrap().push(network);
        refugium_view::restore::check::RealApi.export(req, network, io)
    }
}

/// `create/walk_address.rs`: OP-ADDR's job asks the epoch, the export and the address on the
/// session's codec network (review s2 I-3, plant P19: a `Signet` constant on the address call).
#[test]
fn testnet4_walk_address_job_asks_mr_on_testnet() {
    use refugium_view::create::walk::{Walk, WalkInput, WalkPath, WalkRefuge, WalkSeed};
    bind();
    let seen = Arc::new(WalkSeen::default());
    let mut m = c69::preset_minted();
    let w = Walk::new(WalkInput {
        seeds: vec![WalkSeed {
            letter: 'A',
            person: "Ann".to_owned(),
            label: "SEED A".to_owned(),
            fp: "0a1b2c3d".to_owned(),
            root: None,
            brought: false,
            passphrase: false,
            device: String::new(),
        }],
        refuges: vec![WalkRefuge {
            name: "Savings".to_owned(),
            epoch: 0,
            first_address: String::new(),
            seat_letters: vec!['A'],
            paths: vec![WalkPath {
                quorum: mr_codec::paths::Quorum::Sets(vec![[0u8].into_iter().collect()]),
                keys: [0u8].into_iter().collect(),
                locked: false,
            }],
        }],
        hot: None,
        phone_label: None,
        connected: true,
        skip: false,
        network: "testnet".to_owned(),
        words_qr: false,
        unchecked_warn: false,
    });
    assert!(m.resume_walk(&w.input().to_bytes(), &w.record().to_bytes()));
    let (mut node, sc) = connected(324_700);
    sc.reply(
        refugium_node::core::Method::GetBlockchainInfo,
        tip_reply(324_700, u64::from(support::TIP_TIME)),
    );
    sc.reply(
        refugium_node::core::Method::DeriveAddresses,
        serde_json::json!(["tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx"]),
    );
    let call = m.begin_walk_address(&mut node, 0).expect("the job starts");
    let mut core = sc.clone();
    let (api, restore) = (
        RecWalkApi(Arc::clone(&seen)),
        RecWalkRestore(Arc::clone(&seen)),
    );
    big(|| {
        refugium_view::create::walk_address::run_walk_address(
            call, &mut core, &CLOCK, &api, &restore,
        )
    });
    assert_eq!(
        Seen::of(&seen.epoch),
        [MrNetwork::Testnet],
        "the epoch call"
    );
    assert_eq!(
        Seen::of(&seen.export),
        [MrNetwork::Testnet],
        "the export call"
    );
    assert_eq!(
        Seen::of(&seen.address),
        [MrNetwork::Testnet],
        "the address call"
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

/// mr's path line text, with `typed @0` to `@19`.
fn path_text() -> String {
    let typed: Vec<String> = (0..20)
        .map(|i| format!("typed @{i} at m/270028'/1'/{i}'"))
        .collect();
    format!(
        "create needs a key for every seat: {}; `mr` never generates a seed",
        typed.join(", ")
    )
}

/// A `CreateApi` that records each call's network, height and time and refuses with mr's path
/// line (the offline sitting's anchor call).
/// One anchor call: network, height, time.
type AnchorCall = (MrNetwork, Option<u32>, Option<u32>);

struct PathApi(Mutex<Vec<AnchorCall>>);

impl CreateApi for PathApi {
    fn create(
        &self,
        req: CreateRequest,
        network: MrNetwork,
        _io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        self.0.lock().unwrap().push((network, req.height, req.time));
        Outcome {
            report: Report::default(),
            result: Err(MrFailure::invalid(path_text())),
        }
    }
}

/// `create/sitting.rs` `build_plan` and `sitting_anchor`: the exported plan names the session's
/// network, `testnet`, and the anchor call is Testnet4's own (block 0, its genesis time).
#[test]
fn testnet4_sitting_plan_names_testnet() {
    bind();
    let mut m = sitting_example();
    let dir = std::env::temp_dir().join(format!("testnet4-sites-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    m.choose_sitting_folder(dir.clone());
    let node = refugium_node::node::Node::new(
        Network::testnet4(),
        PathBuf::from("/nonexistent/testnet4/.cookie"),
    );
    let api = PathApi(Mutex::new(Vec::new()));
    let ExportOutcome::Written(_) = m.export_plan(&node, &api) else {
        panic!("Export made no plan")
    };
    // RW-2 (spec 4.1): the plan is held for the approval; no text plan file is written.
    let text = String::from_utf8(m.exported_plan().unwrap().to_vec()).unwrap();
    let _ = std::fs::remove_dir(&dir);
    assert_eq!(
        text.lines().nth(1),
        Some("network testnet"),
        "the plan's network line"
    );
    assert_eq!(
        *api.0.lock().unwrap(),
        [(MrNetwork::Testnet, Some(0), Some(1_714_777_860))],
        "the one anchor call"
    );
}
