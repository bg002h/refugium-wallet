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

use mr_codec::api::WatchDescriptor;
use mr_codec::api::{
    AddressRequest, CreateRequest, ExportRequest, Failure as MrFailure,
    FirstReceivableEpochRequest, Io, MintedCard, Network as MrNetwork, Outcome, Report,
    VerifyRequest,
};
use refugium_node::node::Network;
use refugium_view::balance::{AddressApi, FirstEpoch, RealAddressApi};
use refugium_view::create::sitting::ExportOutcome;
use refugium_view::create::{CreateApi, CreateModel, RealApi as CreateRealApi};
use refugium_view::restore::check::{RealApi as RestoreRealApi, RestoreApi};

use c69::{CLOCK, big, connected, tip_reply};

fn bind() {
    assert!(Network::testnet4().bind_session());
}

/// The codec network of each call a stand-in saw, by kind.
#[derive(Default)]
struct Seen {
    create: Mutex<Vec<MrNetwork>>,
    epoch: Mutex<Vec<MrNetwork>>,
    address: Mutex<Vec<MrNetwork>>,
    export: Mutex<Vec<MrNetwork>>,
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

struct RecAddress(Arc<Seen>);

impl AddressApi for RecAddress {
    fn address(
        &self,
        req: AddressRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<String>> {
        self.0.address.lock().unwrap().push(network);
        RealAddressApi.address(req, network, io)
    }
    fn first_receivable_epoch(
        &self,
        req: FirstReceivableEpochRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> FirstEpoch {
        self.0.epoch.lock().unwrap().push(network);
        RealAddressApi.first_receivable_epoch(req, network, io)
    }
}

struct RecRestore(Arc<Seen>);

impl RestoreApi for RecRestore {
    fn verify(&self, req: VerifyRequest, network: MrNetwork, io: &mut dyn Io) -> Outcome<()> {
        RestoreRealApi.verify(req, network, io)
    }
    fn export(
        &self,
        req: ExportRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Vec<WatchDescriptor>> {
        self.0.export.lock().unwrap().push(network);
        RestoreRealApi.export(req, network, io)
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

fn tick_all(m: &mut CreateModel) {
    m.set_card_checked(true);
    for r in m.engrave_rows() {
        m.set_engraved(r.kit, &r.string, true);
    }
    for r in m.seed_rows() {
        m.set_seed_ticked(r.kit, &r.name, true);
    }
    m.set_end_choice(refugium_view::create::late::EndChoice::Wiped);
}

fn match_every_range(m: &mut CreateModel) {
    for row in m.spot_rows() {
        for (i, rg) in row.ranges.iter().enumerate() {
            let want = refugium_view::create::late::range_chars(&row.string, rg.first);
            m.set_spot_range_text(row.kit, &row.string, i, &want);
        }
    }
}

fn tick_closing(m: &mut CreateModel) {
    for r in m.closing_checklist().0 {
        m.set_closing_tick(&r.line, true);
    }
}

/// The preset example, Minted, with `api` as the epoch seam, at step 9 (First address).
fn at_first_address(api: Arc<dyn AddressApi>) -> CreateModel {
    let mut m = c69::preset_minted();
    m.set_epoch_api(api);
    tick_all(&mut m);
    assert!(m.open_step(m.first_late_step() + 1));
    match_every_range(&mut m);
    tick_closing(&mut m);
    assert!(m.open_step(m.first_late_step() + 2));
    for s in 0..m.seat_count() {
        m.set_seat_registration(s, Some(refugium_view::create::Registration::Registered));
    }
    let step = m.first_address_step();
    assert!(m.open_step(step));
    m
}

/// `create/register.rs` `ask_epoch`: step 8 works out e on the session's codec network.
#[test]
fn testnet4_register_epoch_is_asked_on_testnet() {
    bind();
    let seen = Arc::new(Seen::default());
    let _m = at_first_address(Arc::new(RecAddress(Arc::clone(&seen))));
    let epochs = Seen::of(&seen.epoch);
    assert!(!epochs.is_empty(), "step 8 asked mr for the epoch");
    assert!(
        epochs.iter().all(|n| *n == MrNetwork::Testnet),
        "{epochs:?}"
    );
}

/// `create/first_address.rs`: the epoch, the export and the address are each asked on the
/// session's codec network.
#[test]
fn testnet4_first_address_job_asks_mr_on_testnet() {
    bind();
    let seen = Arc::new(Seen::default());
    let mut m = at_first_address(Arc::new(RealAddressApi));
    let (mut node, sc) = connected(324_700);
    sc.reply(
        refugium_node::core::Method::GetBlockchainInfo,
        tip_reply(324_700, u64::from(support::TIP_TIME)),
    );
    sc.reply(
        refugium_node::core::Method::DeriveAddresses,
        serde_json::json!(["tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx"]),
    );
    let call = m.begin_first_address(&mut node).expect("the job starts");
    let mut core = sc.clone();
    let (rec_a, rec_r) = (RecAddress(Arc::clone(&seen)), RecRestore(Arc::clone(&seen)));
    big(|| {
        refugium_view::create::first_address::run_first_address(
            call, &mut core, &CLOCK, &rec_a, &rec_r,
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

/// `create/mod.rs` `seat_blocks`: a Build my own seat's record command names the session's
/// network, `testnet`, not `signet`.
#[test]
fn testnet4_seat_record_commands_name_testnet() {
    bind();
    let m = c69::extras_minted();
    let (node, _sc) = connected(324_700);
    let blocks = m.seat_blocks(&node);
    let records: Vec<String> = blocks.into_iter().filter_map(|b| b.record).collect();
    assert!(!records.is_empty());
    for r in &records {
        assert!(r.contains("--network testnet <"), "{r}");
        assert!(!r.contains("--network signet"), "{r}");
    }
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
    assert!(m.choose_build_my_own());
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
    let ExportOutcome::Written(p) = m.export_plan(&node, &api) else {
        panic!("Export wrote no file")
    };
    let text = String::from_utf8(std::fs::read(&p).unwrap()).unwrap();
    let _ = std::fs::remove_file(&p);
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
