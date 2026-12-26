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
use refugium_view::create::texts::FIRST_ADDRESS_TOO_CLOSE;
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
/// the walk's): the page shows `FIRST_ADDRESS_TOO_CLOSE` with the tip, never an address (the old
/// `c69_register_epoch_refused_at_mint_tip`).
#[test]
fn rw2_gap2a_job_refuses_a_too_close_epoch() {
    let api = Api { first: 1 };
    let want = FIRST_ADDRESS_TOO_CLOSE.replace("<H>", "324700").replace(
        "<date>",
        &refugium_view::create::approve::human_date(u64::from(support::TIP_TIME)),
    );
    // Core agrees with mr: only the epoch can be what stops the address.
    assert_eq!(op_addr_after_job(&api, MR_ADDRESS), want);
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
