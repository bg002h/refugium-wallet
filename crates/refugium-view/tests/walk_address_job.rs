//! Review s2 I-3 (rw#281): rows that fail on the logic of RW-2 gap 2a, the OP-ADDR job
//! (`create/walk_address.rs`): Core's own derivation disagreeing with mr's address (P13), the
//! first deadline too close to hand out an address (P14), and the job starting without a
//! connected node (P15). Each runs the real job on a scripted node with a stand-in address API.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/c69.rs"]
mod c69;
#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
#[allow(dead_code)]
mod support;

use mr_codec::api::{AddressRequest, Io, Network as MrNetwork, Outcome, Report};
use refugium_node::core::Method;
use refugium_view::balance::{AddressApi, FirstEpoch, disagree_for};
use refugium_view::create::CreateModel;
use refugium_view::create::walk::{SeedScreen, Walk, WalkInput, WalkPath, WalkRefuge, WalkSeed};
use refugium_view::create::walk_address::run_walk_address;
use refugium_view::restore::check::RealApi as RestoreRealApi;

use c69::{CLOCK, big, connected, tip_reply};

/// mr's address as the stand-in gives it.
const MR_ADDRESS: &str = "tb1qmraddressfixture0000000000000000000000";

/// Answers the epoch as `first` and the address as `MR_ADDRESS`.
struct Api {
    first: u64,
}

impl AddressApi for Api {
    fn address(
        &self,
        _req: AddressRequest,
        _network: MrNetwork,
        _io: &mut dyn Io,
    ) -> Outcome<Option<String>> {
        Outcome {
            report: Report::default(),
            result: Ok((0, Some(MR_ADDRESS.to_owned()))),
        }
    }

    fn first_receivable_epoch(
        &self,
        _req: mr_codec::api::FirstReceivableEpochRequest,
        _network: MrNetwork,
        _io: &mut dyn Io,
    ) -> FirstEpoch {
        FirstEpoch::Epoch(self.first)
    }
}

fn walk_input(connected: bool) -> WalkInput {
    WalkInput {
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
        connected,
        skip: false,
        network: "signet".to_owned(),
        words_qr: false,
        unchecked_warn: false,
    }
}

/// The preset card, Minted, with the one-seed walk resumed on it.
fn model(connected: bool) -> CreateModel {
    let mut m = c69::preset_minted();
    let w = Walk::new(walk_input(connected));
    assert!(m.resume_walk(&w.input().to_bytes(), &w.record().to_bytes()));
    m
}

/// Run the job for refuge 0 with `api`, Core deriving `core_address`; what OP-ADDR then shows.
fn op_addr_after_job(api: &Api, core_address: &str) -> String {
    let mut m = model(true);
    let (mut node, sc) = connected(324_700);
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(324_700, u64::from(support::TIP_TIME)),
    );
    sc.reply(Method::DeriveAddresses, serde_json::json!([core_address]));
    let call = m.begin_walk_address(&mut node, 0).expect("the job starts");
    let mut core = sc.clone();
    let done = big(|| run_walk_address(call, &mut core, &CLOCK, api, &RestoreRealApi));
    m.finish_walk_address(&mut node, done);
    let w = m.walk().unwrap();
    w.seed_text(SeedScreen::Addr('A', 0))
}

/// Gap 2a: Core's own derivation of index 0 differs from mr's, so the page shows T-RH-05 and not
/// the address (the old `codex_rw_change_unverified_step9_refuses_a_differing_change_address`
/// guard); equal, the address is shown.
#[test]
fn rw2_gap2a_job_shows_the_address_only_when_core_agrees() {
    let api = Api { first: 0 };
    assert_eq!(
        op_addr_after_job(&api, "tb1qcorederivation"),
        disagree_for("Savings", 0)
    );
    let shown = op_addr_after_job(&api, MR_ADDRESS);
    assert!(shown.ends_with(MR_ADDRESS), "{shown}");
}

#[test]
fn walk_address_refusal_expires_with_its_epoch() {
    let mut m = model(true);
    let (node, _sc) = connected(324_700);
    m.walk_mut().unwrap().set_address_line(0, "refused");
    m.walk_mut().unwrap().set_epoch(0, 0);
    assert!(!m.walk_address_due(0, &node));
    m.walk_mut().unwrap().set_epoch(0, 1);
    assert!(m.walk_address_due(0, &node));
}

/// A reply for the previous member cannot supply a new member's address or prevent its read.
#[test]
fn walk_address_result_belongs_to_its_requested_epoch() {
    for address in [MR_ADDRESS, "tb1qcorederivation"] {
        let mut m = model(true);
        let (mut node, sc) = connected(324_700);
        sc.reply(
            Method::GetBlockchainInfo,
            tip_reply(324_700, u64::from(support::TIP_TIME)),
        );
        sc.reply(Method::DeriveAddresses, serde_json::json!([address]));
        let call = m.begin_walk_address(&mut node, 0).unwrap();
        let mut core = sc.clone();
        let done =
            big(|| run_walk_address(call, &mut core, &CLOCK, &Api { first: 0 }, &RestoreRealApi));
        m.walk_mut().unwrap().set_epoch(0, 1);
        m.finish_walk_address(&mut node, done);
        assert!(m.walk_address_due(0, &node));
    }
}

/// Another wallet is opened while its first address is read: the address shows in that wallet's
/// walk only, and the node is free.
#[test]
fn left_wallet_walk_address() {
    for left in [false, true] {
        let mut m = model(true);
        let (mut node, sc) = connected(324_700);
        sc.reply(
            Method::GetBlockchainInfo,
            tip_reply(324_700, u64::from(support::TIP_TIME)),
        );
        sc.reply(Method::DeriveAddresses, serde_json::json!([MR_ADDRESS]));
        let call = m.begin_walk_address(&mut node, 0).unwrap();
        if left {
            // The next wallet's model has been through the same steps.
            m = model(true);
        }
        let mut core = sc.clone();
        let done =
            big(|| run_walk_address(call, &mut core, &CLOCK, &Api { first: 0 }, &RestoreRealApi));
        m.finish_walk_address(&mut node, done);
        let shown = m.walk().unwrap().seed_text(SeedScreen::Addr('A', 0));
        assert_eq!(shown.ends_with(MR_ADDRESS), !left, "{shown}");
        assert_eq!(m.walk_address_due(0, &node), left);
        assert_eq!(node.running(), None);
    }
}

/// Gap 2a: the wallet's first deadline is too close (mr's first receivable epoch is later than
/// the walk's): the page says that the wallet moved on, never an address of the old epoch (the
/// old `c69_register_epoch_refused_at_mint_tip`).
#[test]
fn rw2_gap2a_job_refuses_a_too_close_epoch() {
    let api = Api { first: 1 };
    // Core agrees with mr: only the epoch can be what stops the address.
    assert_eq!(
        op_addr_after_job(&api, MR_ADDRESS),
        "Savings moved to new addresses (a new lock period). Press Back and register Savings on this device again, with the registration file that page gives now. After that its new first address shows here."
    );
}

/// mr's own answer for the epoch, `MR_ADDRESS` for the address.
struct RealEpoch;

impl AddressApi for RealEpoch {
    fn address(
        &self,
        req: AddressRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<String>> {
        Api { first: 0 }.address(req, network, io)
    }

    fn first_receivable_epoch(
        &self,
        req: mr_codec::api::FirstReceivableEpochRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> FirstEpoch {
        refugium_view::balance::RealAddressApi.first_receivable_epoch(req, network, io)
    }
}

/// 25,000 blocks before the preset's first deadline (block 1,260,000), which is within the 180
/// days of 25,920 blocks: mr's first receivable epoch is then 1.
const LATE: u64 = 1_235_000;

/// Run the address job for refuge 0 of `m` at `tip`.
fn run_job_at(m: &mut CreateModel, tip: u64) {
    let time = u64::from(support::TIP_TIME) + (tip - 324_700) * 600;
    let (mut node, sc) = connected(tip);
    sc.reply(Method::GetBlockchainInfo, tip_reply(tip, time));
    sc.reply(Method::DeriveAddresses, serde_json::json!([MR_ADDRESS]));
    let call = m
        .begin_walk_address(&mut node, 0)
        .expect("the address of the page is read");
    let mut core = sc.clone();
    let done = big(|| run_walk_address(call, &mut core, &CLOCK, &RealEpoch, &RestoreRealApi));
    m.finish_walk_address(&mut node, done);
}

/// Pre-release review of 8979d649: half a year before the first deadline Receive moves to the next
/// epoch. The devices are registered again there, on the page the wallet has for it: the page says
/// what happened, its registration file is the new epoch's, and once the new first address matches,
/// Receive's limit lifts. If not, the wallet hands out one single address for ever. A wallet whose
/// devices were all registered before holds the old first address: that is read again.
#[test]
fn a_wallet_that_moved_to_its_next_epoch_is_registered_there() {
    use refugium_view::create::walk_ui::WalkUi;
    let press = |ui: &mut WalkUi, m: &mut CreateModel, row: Option<usize>, label: &str| {
        let v = ui.view(m.walk().unwrap(), &[]);
        let all = row.map_or(&v.buttons, |r| &v.rows[r].buttons);
        let i = all
            .iter()
            .position(|b| b == label)
            .unwrap_or_else(|| panic!("no {label}: {all:?} under {:?}", v.text));
        ui.press(m.walk_mut().unwrap(), &[], row, i);
    };
    let mut m = model(true);
    let mut ui = WalkUi::new();
    press(&mut ui, &mut m, Some(0), "Load and register");
    press(&mut ui, &mut m, None, "My device now holds my seed");
    press(&mut ui, &mut m, None, "It matches");
    press(&mut ui, &mut m, None, "Done");
    assert_eq!(ui.address_wanted(m.walk().unwrap()), Some(0));
    run_job_at(&mut m, 324_700);
    press(&mut ui, &mut m, None, "Yes, it matches");
    press(&mut ui, &mut m, None, "Skip");
    assert_eq!(
        m.walk().unwrap().limit_note(0, 0),
        None,
        "all is registered"
    );
    press(&mut ui, &mut m, None, "Done");
    press(&mut ui, &mut m, None, "Done");
    assert!(
        m.walk().unwrap().limit_note(0, 1).is_some(),
        "not for epoch 1"
    );
    press(&mut ui, &mut m, None, "Signing devices");
    press(&mut ui, &mut m, Some(0), "Register another refuge");
    press(&mut ui, &mut m, None, "It matches");
    press(&mut ui, &mut m, None, "Done");
    run_job_at(&mut m, LATE);
    let v = ui.view(m.walk().unwrap(), &[]);
    assert!(
        v.text.starts_with("Savings moved to new addresses"),
        "the page says: {}",
        v.text
    );
    assert_eq!(v.buttons, ["Skip", "Back"], "nothing to compare yet");
    press(&mut ui, &mut m, None, "Back");
    let file = m.walk_registration_file(0).unwrap().file_name;
    assert!(
        file.ends_with("-r0e1s0.json"),
        "the new epoch's file: {file}"
    );
    press(&mut ui, &mut m, None, "Done");
    run_job_at(&mut m, LATE);
    press(&mut ui, &mut m, None, "Yes, it matches");
    let w = m.walk().unwrap();
    assert!(w.is_counted('A', 0));
    assert_eq!(w.limit_note(0, 1), None, "Receive's limit lifts");
}

/// Gap 2a: with the walk not connected to a node, no job starts, even on a Synced node (the
/// reason line stays: fail closed); connected, the job starts.
#[test]
fn rw2_gap2a_job_does_not_start_without_a_connection() {
    let (mut node, _sc) = connected(324_700);
    let mut off = model(false);
    assert!(off.begin_walk_address(&mut node, 0).is_none());
    let (mut node, _sc) = connected(324_700);
    let mut on = model(true);
    assert!(on.begin_walk_address(&mut node, 0).is_some());
}
