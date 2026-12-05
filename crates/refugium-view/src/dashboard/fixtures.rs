//! Stand-in dashboard data for the shell's fixture profiles (plan U2, decided
//! scope "stand-in data").
//!
//! TODO(plan A2, A4, A1): the real data comes from A2's setup model (setups,
//! epochs, status tags, D-1 to D-5, the hand-out through M0c), A4's spending
//! wallet and pending-broadcast record, and A1's tip. Every rule-like value
//! here (status tags, D-2's items and their order, a refusal's ways out,
//! whether a send is offered) is written by hand to match UI §7's definitions
//! for the heights given; nothing here is computed by a rule. Never real data.
//!
//! The setups, by profile:
//! - Mainnet "Family vault": a 3-of-5 with two heirs (an epoch Move soon, a
//!   signer gap, funded, Receive ready with mr's hand-out line) and an
//!   owner-and-heir (unfunded, member not yet registered); the spending wallet
//!   above its ceiling.
//! - Signet: a Manual 2-of-3 template with one heir, an epoch Refresh soon
//!   (D-2's example of UI §7, verbatim), a reorder refusal at Receive; a
//!   second setup with a window refusal and mr's address at the longest lead.
//! - Testnet (testnet4): an owner-and-heir opened from its plates, asking for
//!   the consent lines before its first hand-out; a 3-of-5 with two heirs
//!   waiting for a holder's sitting; a compromised setup whose Receive is
//!   stopped; a setup whose next member is open (§10.2's confirmation); a
//!   pending broadcast found at start, its lookup waiting; and the profile's
//!   stored record holds a plate never marked "engraving completed" (UI §10.3).
//! - Testnet (testnet3): no setup yet.
//! - Regtest: no node, so no amounts; dates from the last tip seen, labelled
//!   "estimated, no node" (UI §4.2); a retired setup.

use super::format::Tip;
use super::{
    DashboardData, EpochActionKind, EpochData, EpochStatus, Lookup, NextAction, Opening, PathData,
    PlateCheck, PlateData, PlateKind, ReceiveData, Recheck, RefusalKind, Sats, SetupData,
    SetupState, SignerData, SignersData, SpendingData, SpendingReceive, WayOut,
};
use crate::network::Network;
use crate::node::NodeState;
use crate::profile::ProfileView;

const BTC: Sats = 100_000_000;

/// The *default* hot-balance ceiling, 0.01 BTC (UI §7).
pub const DEFAULT_CEILING: Sats = BTC / 100;

/// The *default* lead time, 180 days (UI §7).
pub const DEFAULT_LEAD_DAYS: u32 = 180;

/// A year at 9 minutes per block, the fixtures' epoch spacing.
const YEAR_BLOCKS: i64 = 58_400;

/// The mainnet fixture's tip: block 912,345 at 2025-08-24T00:00:00Z. The
/// wizard's sample dates are worded from it too.
pub const MAINNET_TIP: Tip = Tip {
    height: 912_345,
    time: 1_755_993_600,
};

/// mr's hand-out line for heir 1's `older(65535)` path (mr-codec
/// `current.rs` `older_lines`, at a63892c), as `current` prints it for a
/// 3-of-5 with two heirs: a sample of "every line mr's hand-out prints".
fn heir1_handout_line() -> String {
    format!(
        "path @5 opens about {} after each deposit confirms: spend or refresh each UTXO before then (§7a)",
        super::format::wait_text(65_535)
    )
}

fn path(who: &str, opening: Opening) -> PathData {
    PathData {
        who: who.to_owned(),
        opening,
    }
}

/// A plate row. Which re-check is offered is A2's verdict, written here by
/// hand: the card and mk1 plates the user holds are typed here, an ms1 plate
/// the user holds is checked in a sitting, another kit's plate has none.
fn plate(name: &str, kind: PlateKind, letter: Option<char>, check: PlateCheck) -> PlateData {
    let recheck = match (&check, letter) {
        (PlateCheck::HeldBy { .. }, _) => Recheck::None,
        (_, Some(l)) => Recheck::InSitting(l),
        (_, None) => Recheck::TypedHere,
    };
    PlateData {
        name: name.to_owned(),
        kind,
        letter,
        check,
        recheck,
        sealed: false,
    }
}

/// A plate in an heir's sealed bag: no re-check (UI §7 D-4, §9).
fn sealed(name: &str, kind: PlateKind, kit: &str) -> PlateData {
    PlateData {
        sealed: true,
        recheck: Recheck::None,
        ..plate(
            name,
            kind,
            None,
            PlateCheck::HeldBy {
                kit: kit.to_owned(),
            },
        )
    }
}

fn verified(on: &str) -> PlateCheck {
    PlateCheck::Verified { on: on.to_owned() }
}

fn signer(name: &str, registered: &str, gap: bool) -> SignerData {
    SignerData {
        name: name.to_owned(),
        registered: registered.to_owned(),
        gap,
    }
}

/// The epoch's absolute lock in these fixtures: `first + n` years.
fn lock(first: i64, n: u64) -> i64 {
    first + YEAR_BLOCKS * n as i64
}

/// An epoch with no coins: its date is its absolute lock (as is a funded epoch's:
/// an earlier relative deadline is a path's `earliest`, shown on its own line).
fn empty_epoch(n: u64, abs: i64, paths: Vec<PathData>) -> EpochData {
    EpochData {
        epoch: n,
        sats: Some(0),
        status: Some(EpochStatus::Empty),
        opens: Some(abs),
        paths,
    }
}

// ------------------------------------------------------------- mainnet --

fn three_of_five_paths(abs: i64, earliest: Option<i64>) -> Vec<PathData> {
    vec![
        path("Any 3 of 5", Opening::AnyTime),
        path(
            "Heir 1 alone",
            Opening::Relative {
                blocks: 65_535,
                earliest,
            },
        ),
        path("Heir 2 alone", Opening::Absolute { height: abs }),
    ]
}

fn family_vault() -> SetupData {
    let first = 900_000;
    // Origin's lock is block 900,000; epoch n ≥ 1 locks at 935,000 + (n - 1) years.
    let abs = |n: u64| lock(935_000 - YEAR_BLOCKS, n);
    let funded = |n: u64, sats: Sats, deposit: i64, status: EpochStatus| {
        let abs = abs(n);
        let rel = deposit + 65_535;
        EpochData {
            epoch: n,
            sats: Some(sats),
            status: Some(status),
            opens: Some(abs),
            paths: three_of_five_paths(abs, Some(rel)),
        }
    };
    let empty = |n: u64| {
        let abs = abs(n);
        empty_epoch(n, abs, three_of_five_paths(abs, None))
    };
    SetupData {
        name: "Family vault".to_owned(),
        state: SetupState::Live,
        shape: "3 of 5, two heirs".to_owned(),
        funded_members: 3,
        sats: Some(297 * BTC / 100),
        lead_days: DEFAULT_LEAD_DAYS,
        epochs: vec![
            EpochData {
                epoch: 0,
                sats: Some(0),
                status: Some(EpochStatus::Empty),
                opens: Some(first),
                paths: three_of_five_paths(first, None),
            },
            // Block 935,000 is 22,655 blocks (about 141 days) past the tip
            // 912,345: inside the 180-day lead, so Move soon.
            funded(1, 42 * BTC / 100, 880_000, EpochStatus::MoveSoon),
            funded(2, 180 * BTC / 100, 905_000, EpochStatus::Funded),
            funded(3, 67 * BTC / 100, 910_000, EpochStatus::Funded),
            empty(4),
            empty(5),
            empty(6),
            empty(7),
            // A far-future epoch (own lock block 1,343,800) whose coins, paid in long ago,
            // carry Heir 1's relative deadline (block 936,000, 23,655 blocks past the tip)
            // inside the lead: Refresh soon, and off screen on a narrow window or in this
            // wide one, where the horizon scrolls (Brian 2026-12-04, edge indicators).
            funded(8, 8 * BTC / 100, 870_465, EpochStatus::RefreshSoon),
        ],
        plates: vec![
            plate("mr1 card", PlateKind::Mr1, None, verified("2025-08-20")),
            plate(
                "ms1 plate A",
                PlateKind::Ms1,
                Some('A'),
                verified("2025-08-20"),
            ),
            plate(
                "ms1 plate C",
                PlateKind::Ms1,
                Some('C'),
                PlateCheck::HeldBy {
                    kit: "Heir 1's kit".to_owned(),
                },
            ),
            plate(
                "mk1 plates",
                PlateKind::Mk1,
                None,
                PlateCheck::RecheckDue {
                    on: "2024-08-18".to_owned(),
                },
            ),
            sealed("mk1 plate, seat @6", PlateKind::Mk1, "Heir 2's kit"),
        ],
        signers: SignersData::Recorded(vec![
            signer("Coldcard Mk4 (owner)", "Epochs I–IV registered", false),
            signer("Coldcard Q (co-signer)", "Epoch IV not registered", true),
        ]),
        receive: ReceiveData::Ready {
            handout_lines: vec![heir1_handout_line()],
        },
    }
}

fn owner_and_heir_mainnet() -> SetupData {
    let first = 940_000;
    let paths = |abs: i64| {
        vec![
            path("You alone", Opening::AnyTime),
            path("Heir alone", Opening::Absolute { height: abs }),
        ]
    };
    SetupData {
        name: "Owner and heir".to_owned(),
        state: SetupState::Live,
        shape: "owner and heir".to_owned(),
        funded_members: 0,
        sats: Some(0),
        lead_days: DEFAULT_LEAD_DAYS,
        epochs: (0..5)
            .map(|n| empty_epoch(n, lock(first, n), paths(lock(first, n))))
            .collect(),
        plates: vec![
            plate("mr1 card", PlateKind::Mr1, None, verified("2025-08-22")),
            plate(
                "ms1 plate D",
                PlateKind::Ms1,
                Some('D'),
                verified("2025-08-22"),
            ),
        ],
        signers: SignersData::Recorded(vec![signer(
            "Coldcard Mk4 (owner)",
            "Origin not registered",
            false,
        )]),
        receive: ReceiveData::RegisterFirst,
    }
}

fn mainnet(height: i64) -> DashboardData {
    let setups = vec![family_vault(), owner_and_heir_mainnet()];
    let spending = 3_150_000;
    DashboardData {
        unit: "BTC",
        // 2025-08-24T00:00:00Z.
        tip: Some(Tip {
            height,
            time: MAINNET_TIP.time,
        }),
        stored_tip: None,
        test_chain: false,
        node_label: String::new(),
        total: Some(297 * BTC / 100 + spending),
        setups,
        spending: SpendingData {
            sats: Some(spending),
            ceiling: DEFAULT_CEILING,
            receive: SpendingReceive::Open,
            send_offered: true,
            pending_broadcast: None,
        },
        waypoint: None,
        actions: vec![
            NextAction::Epoch {
                setup: 0,
                who: "Heir 2".to_owned(),
                sats: 42 * BTC / 100,
                epoch: 1,
                height: 935_000,
                kind: EpochActionKind::Move,
            },
            NextAction::SignerGap {
                setup: 0,
                name: "Family vault".to_owned(),
            },
            NextAction::MoveExcess {
                excess: spending - DEFAULT_CEILING,
            },
        ],
        stand_in: true,
    }
}

// -------------------------------------------------------------- signet --

fn two_of_three_paths(abs: i64, earliest: Option<i64>) -> Vec<PathData> {
    vec![
        path("Any 2 of 3", Opening::AnyTime),
        path(
            "Heir 1 alone",
            Opening::Relative {
                blocks: 52_560,
                earliest,
            },
        ),
        path("Heir 1 with any 1 of 3", Opening::Absolute { height: abs }),
    ]
}

/// A setup with no coins and every epoch Empty, for the Receive states.
fn quiet_setup(
    name: &str,
    shape: &str,
    state: SetupState,
    first: i64,
    receive: ReceiveData,
) -> SetupData {
    let paths = |abs: i64| {
        vec![
            path("You alone", Opening::AnyTime),
            path("Heir alone", Opening::Absolute { height: abs }),
        ]
    };
    SetupData {
        name: name.to_owned(),
        state,
        shape: shape.to_owned(),
        funded_members: 0,
        sats: Some(0),
        lead_days: DEFAULT_LEAD_DAYS,
        epochs: (0..3)
            .map(|n| empty_epoch(n, lock(first, n), paths(lock(first, n))))
            .collect(),
        plates: vec![plate(
            "mr1 card",
            PlateKind::Mr1,
            None,
            verified("2025-05-02"),
        )],
        signers: SignersData::Recorded(vec![signer(
            "Coldcard Mk4 (owner)",
            "Origin registered",
            false,
        )]),
        receive,
    }
}

fn signet(height: i64) -> DashboardData {
    let first = 240_000;
    let abs = |n: u64| lock(first, n);
    let funded = |n: u64, sats: Sats, earliest: i64, status: EpochStatus| EpochData {
        epoch: n,
        sats: Some(sats),
        status: Some(status),
        opens: Some(abs(n)),
        paths: two_of_three_paths(abs(n), Some(earliest)),
    };
    let empty = |n: u64| empty_epoch(n, abs(n), two_of_three_paths(abs(n), None));
    let setup = SetupData {
        name: "Signet rehearsal".to_owned(),
        state: SetupState::Live,
        // Not mr's `2of3-heir` preset (review GUI-M1-R2-B M11): its heir has a
        // relative path, so it is a template written in Manual.
        shape: "Manual template: 2 of 3, one heir".to_owned(),
        funded_members: 2,
        sats: Some(40 * BTC / 100),
        lead_days: DEFAULT_LEAD_DAYS,
        epochs: vec![
            empty(0),
            funded(1, 10 * BTC / 100, 300_000, EpochStatus::Funded),
            empty(2),
            // Block 270,000 is 18,998 blocks (about 118 days) past the tip
            // 251,002: a relative-lock path inside the lead, so Refresh soon.
            funded(3, 30 * BTC / 100, 270_000, EpochStatus::RefreshSoon),
            empty(4),
        ],
        plates: vec![
            plate("mr1 card", PlateKind::Mr1, None, verified("2025-06-10")),
            plate(
                "ms1 plate A",
                PlateKind::Ms1,
                Some('A'),
                verified("2025-06-10"),
            ),
            plate(
                "ms1 plate B",
                PlateKind::Ms1,
                Some('B'),
                verified("2025-06-10"),
            ),
        ],
        signers: SignersData::Recorded(vec![
            signer("Coldcard Mk4 (owner)", "Epochs I–IV registered", false),
            signer("Coldcard Mk5 (co-signer)", "Epochs I–IV registered", false),
        ]),
        receive: ReceiveData::Refused {
            kind: RefusalKind::Reorder,
            mr_text: "Stand-in for mr's refusal: a hand-out here needs --reorder-slot.".to_owned(),
            ways_out: vec![
                WayOut::ConsentNow,
                WayOut::MoveToNewSetup,
                WayOut::ReenterConsentLines,
            ],
        },
    };
    let window = quiet_setup(
        "Signet lead test",
        "owner and heir",
        SetupState::Live,
        320_000,
        ReceiveData::LongestLeadOffer {
            mr_text:
                "Stand-in for mr's refusal: the lock-up window at a lead of 180 days is too short."
                    .to_owned(),
            lead_days: 240,
            handout_lines: vec![
                "Stand-in for mr's hand-out lines at a lead of 240 days.".to_owned(),
            ],
        },
    );
    DashboardData {
        unit: "sBTC",
        // 2025-06-15T13:46:40Z.
        tip: Some(Tip {
            height,
            time: 1_750_000_000,
        }),
        stored_tip: None,
        test_chain: true,
        node_label: String::new(),
        total: Some(40 * BTC / 100),
        setups: vec![setup, window],
        spending: SpendingData {
            sats: Some(0),
            ceiling: DEFAULT_CEILING,
            receive: SpendingReceive::Open,
            send_offered: true,
            pending_broadcast: None,
        },
        waypoint: None,
        actions: vec![
            // UI §7 D-2's example.
            NextAction::Epoch {
                setup: 0,
                who: "Heir 1".to_owned(),
                sats: 30 * BTC / 100,
                epoch: 3,
                height: 270_000,
                kind: EpochActionKind::Refresh,
            },
            NextAction::DepositDeadline { setup: 0 },
        ],
        stand_in: true,
    }
}

// ------------------------------------------------------------ testnet4 --

fn testnet4(height: i64) -> DashboardData {
    let first = 150_000;
    let oh_paths = |abs: i64| {
        vec![
            path("You alone", Opening::AnyTime),
            path("Heir alone", Opening::Absolute { height: abs }),
        ]
    };
    let funded = |n: u64, sats: Sats| EpochData {
        epoch: n,
        sats: Some(sats),
        status: Some(EpochStatus::Funded),
        opens: Some(lock(first, n)),
        paths: oh_paths(lock(first, n)),
    };
    let practice = SetupData {
        name: "Practice vault".to_owned(),
        state: SetupState::Live,
        shape: "owner and heir".to_owned(),
        funded_members: 2,
        sats: Some(25 * BTC / 100),
        lead_days: DEFAULT_LEAD_DAYS,
        epochs: vec![
            // Block 150,000 is 51,877 blocks (about 324 days) past the tip
            // 98,123: outside the lead, so Funded.
            funded(0, 5 * BTC / 100),
            funded(1, 20 * BTC / 100),
            empty_epoch(2, lock(first, 2), oh_paths(lock(first, 2))),
            empty_epoch(3, lock(first, 3), oh_paths(lock(first, 3))),
        ],
        plates: vec![
            plate("mr1 card", PlateKind::Mr1, None, verified("2026-02-01")),
            plate(
                "ms1 plate H",
                PlateKind::Ms1,
                Some('H'),
                PlateCheck::HeldBy {
                    kit: "the heir's kit".to_owned(),
                },
            ),
        ],
        // Opened from its plates (UI §12): no "consents entered" mark yet, so
        // Receive asks for the lines before the first hand-out (review
        // GUI-M1-R2-B I8).
        signers: SignersData::Unknown,
        receive: ReceiveData::ConsentLinesNeeded,
    };
    let first5 = 160_000;
    let new_vault = SetupData {
        name: "Family 3 of 5".to_owned(),
        state: SetupState::Live,
        shape: "3 of 5, two heirs".to_owned(),
        funded_members: 0,
        sats: Some(0),
        lead_days: DEFAULT_LEAD_DAYS,
        epochs: (0..4)
            .map(|n| {
                let abs = lock(first5, n);
                empty_epoch(n, abs, three_of_five_paths(abs, None))
            })
            .collect(),
        plates: vec![
            plate("mr1 card", PlateKind::Mr1, None, verified("2026-03-01")),
            plate("mk1 plates", PlateKind::Mk1, None, verified("2026-03-01")),
        ],
        signers: SignersData::Recorded(vec![
            signer("Coldcard Mk4 (owner)", "Origin registered", false),
            signer("Coldcard Q (co-signer)", "Origin registered", false),
            signer("Coldcard Mk5 (co-signer)", "Origin registered", false),
        ]),
        receive: ReceiveData::HolderSitting {
            holder: "Dana".to_owned(),
        },
    };
    let lost = quiet_setup(
        "Old laptop setup",
        "owner and heir",
        SetupState::Compromised,
        170_000,
        ReceiveData::Stopped,
    );
    let open_row = quiet_setup(
        "Open-row trial",
        "owner and heir",
        SetupState::Live,
        180_000,
        ReceiveData::OpenMemberConfirm {
            who_and_when: vec![
                "Stand-in for mr's words: @1 can spend from block 98,200, about Mar 2026"
                    .to_owned(),
                "Stand-in for mr's words: @0 can spend any time".to_owned(),
            ],
        },
    );
    DashboardData {
        unit: "tBTC",
        // 2026-03-08T20:00:00Z.
        tip: Some(Tip {
            height,
            time: 1_773_000_000,
        }),
        stored_tip: None,
        test_chain: true,
        node_label: String::new(),
        total: Some(25 * BTC / 100 + 120_000),
        setups: vec![practice, new_vault, lost, open_row],
        spending: SpendingData {
            sats: Some(120_000),
            ceiling: DEFAULT_CEILING,
            receive: SpendingReceive::Open,
            // A4's pending-broadcast record is present and its lookup has not
            // answered: no send (plan U2 Done-when).
            send_offered: false,
            pending_broadcast: Some(Lookup::Waiting),
        },
        waypoint: None,
        actions: unfinished_plates(&crate::fixtures::wizard::store_for_testnet4())
            .into_iter()
            .chain([NextAction::HolderSitting {
                setup: 1,
                name: "Family 3 of 5".to_owned(),
                holder: "Dana".to_owned(),
            }])
            .collect(),
        stand_in: true,
    }
}

// ------------------------------------------------------------ testnet3 --

/// UI §10.3: D-2's items for the profile's stored record, at profile open: one
/// per plate started and never marked "engraving completed" (A2's store).
pub fn unfinished_plates(store: &crate::wizard::DraftStore) -> Vec<NextAction> {
    store
        .setups
        .iter()
        .flat_map(|s| {
            s.plates
                .iter()
                .filter(|p| p.unfinished())
                .map(|p| NextAction::UnfinishedPlate {
                    setup_code: s.code.clone(),
                    plate: p.label.clone(),
                })
        })
        .collect()
}

fn empty_profile(
    unit: &'static str,
    tip: Option<Tip>,
    node_label: String,
    test_chain: bool,
) -> DashboardData {
    DashboardData {
        unit,
        tip,
        stored_tip: None,
        test_chain,
        node_label,
        total: Some(0),
        setups: Vec::new(),
        spending: SpendingData {
            sats: Some(0),
            ceiling: DEFAULT_CEILING,
            receive: SpendingReceive::NotYet,
            send_offered: false,
            pending_broadcast: None,
        },
        waypoint: None,
        actions: Vec::new(),
        stand_in: true,
    }
}

// ------------------------------------------------------------- regtest --

fn no_node(unit: &'static str, node_label: String, test_chain: bool) -> DashboardData {
    let first = 1_000;
    let paths = |abs: i64| {
        vec![
            path("You alone", Opening::AnyTime),
            path("Heir alone", Opening::Absolute { height: abs }),
        ]
    };
    let epoch = |n: u64| EpochData {
        epoch: n,
        sats: None,
        status: None,
        opens: Some(first + 1_000 * n as i64),
        paths: paths(first + 1_000 * n as i64),
    };
    let mut retired = quiet_setup(
        "Retired lab",
        "owner and heir",
        SetupState::Retired,
        2_000,
        ReceiveData::Retired,
    );
    retired.sats = None;
    for e in &mut retired.epochs {
        e.sats = None;
        e.status = None;
    }
    DashboardData {
        unit,
        tip: None,
        // The last tip A1 saw, stored with the profile (UI §4.2): block 1,500
        // at 2026-09-30T00:00:00Z.
        stored_tip: Some(Tip {
            height: 1_500,
            time: 1_759_190_400,
        }),
        test_chain,
        node_label,
        total: None,
        setups: vec![
            SetupData {
                name: "Lab setup".to_owned(),
                state: SetupState::Live,
                shape: "owner and heir".to_owned(),
                funded_members: 0,
                sats: None,
                lead_days: DEFAULT_LEAD_DAYS,
                epochs: (0..4).map(epoch).collect(),
                plates: vec![plate(
                    "mr1 card",
                    PlateKind::Mr1,
                    None,
                    verified("2026-09-30"),
                )],
                signers: SignersData::Recorded(vec![signer(
                    "Coldcard Mk4 (owner)",
                    "Origin registered",
                    false,
                )]),
                receive: ReceiveData::RegisterFirst,
            },
            retired,
        ],
        spending: SpendingData {
            sats: None,
            ceiling: DEFAULT_CEILING,
            receive: SpendingReceive::NotYet,
            send_offered: false,
            pending_broadcast: None,
        },
        waypoint: None,
        actions: Vec::new(),
        stand_in: true,
    }
}

/// The stand-in dashboard for one of the shell's fixture profiles.
pub fn for_profile(p: &ProfileView) -> DashboardData {
    let unit = p.network().unit();
    let test_chain = p.network() != Network::Mainnet;
    let height = match p.node().state {
        NodeState::Synced { height } => Some(i64::try_from(height).unwrap_or(i64::MAX)),
        NodeState::NoNode | NodeState::NotReachable => None,
    };
    let Some(height) = height else {
        return no_node(unit, p.node().footer_label(), test_chain);
    };
    match (p.network(), p.chain_label()) {
        (Network::Mainnet, _) => mainnet(height),
        (Network::Signet, _) => signet(height),
        (Network::Testnet, Some("testnet4")) => testnet4(height),
        // 2025-09-27T19:06:40Z.
        _ => empty_profile(
            unit,
            Some(Tip {
                height,
                time: 1_759_000_000,
            }),
            String::new(),
            test_chain,
        ),
    }
}
