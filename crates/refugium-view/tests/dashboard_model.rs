//! The dashboard's view model over the stand-in fixtures (plan U2; UI §7).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::dashboard::fixtures::{self, DEFAULT_CEILING};
use refugium_view::dashboard::format::Tip;
use refugium_view::dashboard::{
    BannerAction, DashboardData, DashboardView, EpochStatus, Opening, Recheck, Tone, texts,
};
use refugium_view::fixtures as shell;

fn data(p: refugium_view::profile::ProfileView) -> DashboardData {
    fixtures::for_profile(&p)
}

/// Lead in blocks at the library's 9 minutes per block.
fn lead_blocks(days: u32) -> i64 {
    i64::from(days) * 86_400 / mr_codec::tip::DATE_SECONDS_PER_BLOCK
}

#[test]
fn fixture_tags_agree_with_the_specs_definitions() {
    // The fixtures are hand-written; this guards that each tag matches UI §7's
    // trigger for the heights given, so the stand-in never shows a wrong tag.
    for p in shell::profiles() {
        let d = data(p.clone());
        let Some(tip) = d.tip else { continue };
        for s in &d.setups {
            let lead = lead_blocks(s.lead_days);
            for e in &s.epochs {
                let Some(status) = e.status else { continue };
                let coins = e.sats.unwrap_or(0) > 0;
                let opens = e.opens.unwrap();
                let rel = e.paths.iter().find_map(|p| match p.opening {
                    Opening::Relative { earliest, .. } => earliest,
                    _ => None,
                });
                let abs = e.paths.iter().find_map(|p| match p.opening {
                    Opening::Absolute { height } => Some(height),
                    _ => None,
                });
                let ctx = format!("{} {} epoch {}", p.name(), s.name, e.epoch);
                match status {
                    EpochStatus::Empty => assert!(!coins, "{ctx}"),
                    EpochStatus::Funded => {
                        assert!(coins, "{ctx}");
                        assert!(opens > tip.height + lead, "{ctx}");
                    }
                    EpochStatus::RefreshSoon => {
                        assert!(coins, "{ctx}");
                        let r = rel.unwrap();
                        assert!(r > tip.height && r <= tip.height + lead, "{ctx}");
                    }
                    EpochStatus::MoveSoon => {
                        assert!(coins, "{ctx}");
                        let a = abs.unwrap();
                        assert!(a > tip.height && a <= tip.height + lead, "{ctx}");
                    }
                    EpochStatus::Open => {
                        assert!(coins && opens <= tip.height, "{ctx}");
                    }
                }
                // The column's date is the epoch's own absolute lock, whatever its
                // coins' relative deadlines (Brian 2026-12-04).
                assert_eq!(abs, Some(opens), "{ctx}");
            }
        }
    }
}

#[test]
fn signet_banner_is_the_specs_d2_example() {
    let d = data(shell::signet_profile());
    let v = DashboardView::build(&d);
    assert_eq!(
        v.banner[0].text,
        "Heir 1 can spend 0.30000000 sBTC in Epoch III from block 270,000, estimated between 2025-10-18 and 2025-11-01: \
         refresh these coins before then."
    );
    assert_eq!(v.banner[0].action_label, "Plan the move");
    assert_eq!(v.banner[0].action, BannerAction::PlanMove(0));
    assert_eq!(v.banner[1].text, texts::ADD_DEADLINE);
    // The selected column starts on D-2's epoch.
    let s = &v.setups[0];
    assert_eq!(s.epochs[s.initial_epoch].title, "Epoch III");
    assert_eq!(
        s.epochs[s.initial_epoch].paths,
        [
            "Any 2 of 3: any time",
            "Heir 1 alone: 52,560 blocks (328 to 402 days) after each deposit, earliest block 270,000, estimated between 2025-10-18 and 2025-11-01",
            "Heir 1 with any 1 of 3: from block 415,200, estimated between 2028-06-02 and 2028-09-24",
        ]
    );
    // A reorder refusal offers consent now, the move, and the lines again.
    assert_eq!(
        s.receive.actions,
        [
            "Consent now (Advanced)",
            "Move to a new setup",
            "Enter the consent lines again"
        ]
    );
}

#[test]
fn mainnet_shows_balances_ceiling_and_several_setups() {
    let d = data(shell::mainnet_profile());
    let v = DashboardView::build(&d);
    let captions: Vec<&str> = v.balances.iter().map(|b| b.caption.as_str()).collect();
    assert_eq!(
        captions,
        ["Total", "Family vault", "Owner and heir", "Spending wallet"]
    );
    assert_eq!(v.balances[0].amount, "3.00150000");
    assert_eq!(v.balances[0].unit, "BTC");
    assert_eq!(v.balances[1].note, "3 of 5, two heirs · 3 funded members");
    // UI §5.1 (review GUI-M1-R2-B M3): ice only for a funded setup; the
    // spending wallet is not amber (its excess is D-2's item).
    let tones: Vec<Tone> = v.balances.iter().map(|b| b.tone).collect();
    assert_eq!(
        tones,
        [Tone::Neutral, Tone::Ice, Tone::Neutral, Tone::Neutral]
    );
    assert_eq!(v.balances[3].amount, "0.03150000");
    assert_eq!(v.balances[3].note, texts::SPENDING_NOTE);
    assert_eq!(d.spending.ceiling, DEFAULT_CEILING);
    // D-2: the epoch first, the signer gap, then the excess above the ceiling.
    assert!(v.banner[0].text.starts_with(
        "Heir 2 can spend 0.42000000 BTC in Epoch I from block 935,000, estimated between "
    ));
    assert!(
        v.banner[0]
            .text
            .ends_with(": move these coins before then.")
    );
    assert!(v.banner[1].text.contains("Family vault"));
    assert_eq!(v.banner[2].text, "Move the excess to cold (0.02150000 BTC)");
    // Columns: Origin first, with its accessible name; tags spoken.
    let e = &v.setups[0].epochs;
    assert_eq!(e[0].title, "Origin");
    assert!(e[0].origin && e[0].numeral.is_empty());
    assert!(
        e[0].a11y.starts_with("Origin epoch, Empty"),
        "{}",
        e[0].a11y
    );
    assert_eq!(e[1].numeral, "I");
    assert!(
        e[1].a11y
            .starts_with("Epoch 1, Move soon, 0.42000000 BTC, opens block 935,000, estimated between 2026-01-20 and 2026-02-05"),
        "{}",
        e[1].a11y
    );
    assert!(e[1].plan_move && !e[2].plan_move);
    assert_eq!(e[2].bar, 1.0);
    assert_eq!(e[4].amount, "—");
    // Origin is reached at the tip.
    assert_eq!(e[0].date, "reached");
    // D-4 / D-5 wording (owner question 9 default: the date in words).
    let plates = &v.setups[0].plates;
    assert_eq!(plates[0].status, "verified 20 Aug 2025");
    assert_eq!(plates[1].action, "Check plate A in a sitting");
    assert_eq!(
        plates[2].status,
        "verified at creation, held by Heir 1's kit"
    );
    assert_eq!(plates[2].action, "");
    // A plate in a sealed bag: no re-check, said so (UI §9; review M7).
    assert_eq!(
        plates[4].status,
        "verified at creation, held by Heir 2's kit · in a sealed bag"
    );
    assert_eq!(plates[4].action, "");
    // Receive shows every line mr's hand-out prints (review I8).
    let r = &v.setups[0].receive;
    assert!(r.ready);
    assert_eq!(
        r.lines,
        [
            "path @5 opens about 65,535 blocks (409 to 501 days) after each deposit confirms: spend or refresh each UTXO before then (§7a)"
        ]
    );
    // No test-chain note on mainnet.
    assert!(v.dates_note.is_empty());
    assert!(v.setups[0].signers[1].gap);
    // The unfunded setup's member is not registered yet.
    assert_eq!(v.setups[1].receive.actions, ["Register this member"]);
    assert!(v.spending.send_offered && v.spending.receive_open);
    assert_eq!(
        v.spending.receive_text,
        "Ceiling 0.01000000 BTC · balance 0.03150000 BTC"
    );
    assert!(v.next_start.is_empty());
}

#[test]
fn a_pending_broadcast_shows_the_next_start_text_and_no_send() {
    // Plan U2 Done-when: with A4's record present, the next-start text, and no
    // send before the lookup has answered.
    let d = data(shell::testnet4_profile());
    let v = DashboardView::build(&d);
    assert_eq!(v.next_start, texts::NEXT_START_AFTER_SEND);
    assert!(!v.spending.send_offered);
    assert_eq!(v.spending.lookup_text, texts::LOOKUP_WAITING);
    // A holder's sitting: step 9's reason, naming the holder, and the way out.
    let r = &v.setups[1].receive;
    assert!(!r.ready && r.amber);
    assert!(r.text.contains("Dana"));
    assert_eq!(
        r.note,
        "If Dana cannot run their sitting: retire this setup and create it again (Recovery manual)"
    );
    // Opened from its plates: D-5 is unknown, and Receive asks for the
    // consent lines before the first hand-out (UI §7; review I8).
    assert_eq!(v.setups[0].signers_note, "unknown, re-check your signers");
    assert!(v.setups[0].signers.is_empty());
    let r = &v.setups[0].receive;
    assert_eq!(r.text, texts::CONSENT_LINES_ASK);
    assert_eq!(r.actions, texts::CONSENT_LINES_ACTIONS);
    assert!(!r.ready);
}

#[test]
fn receive_has_every_state_plan_a2_delivers() {
    // Review GUI-M1-R2-B I8: the consent-lines question, the open-member
    // confirmation, the hand-out lines, a compromised and a retired setup,
    // the longest-lead offer.
    let t4 = DashboardView::build(&data(shell::testnet4_profile()));
    let stopped = &t4.setups[2];
    assert_eq!(stopped.receive.text, texts::SETUP_RECEIVE_STOPPED);
    assert!(stopped.receive.actions.is_empty() && !stopped.receive.ready);
    assert!(stopped.note.ends_with("· COMPROMISED"), "{}", stopped.note);
    let open = &t4.setups[3].receive;
    assert_eq!(open.text, texts::OPEN_MEMBER);
    assert_eq!(open.lines.len(), 2);
    assert_eq!(
        open.actions,
        [texts::CONFIRM_OPEN_MEMBER, texts::MOVE_TO_NEW_SETUP]
    );
    let sig = DashboardView::build(&data(shell::signet_profile()));
    let lead = &sig.setups[1].receive;
    assert!(lead.text.contains("lock-up window"));
    assert_eq!(lead.note, texts::longest_lead_offer(240));
    assert_eq!(lead.actions[0], "Use the address at 240 days");
    assert!(!lead.lines.is_empty());
    let reg = DashboardView::build(&data(shell::regtest_profile()));
    let retired = &reg.setups[1];
    assert_eq!(retired.receive.text, texts::SETUP_RETIRED);
    assert!(retired.receive.actions.is_empty() && !retired.receive.amber);
}

#[test]
fn an_unfinished_plate_shows_at_profile_open_as_the_first_d2_item() {
    // UI §10.3 (review GUI-M1-R2-B I9; owner questions 4 and 2 defaults): the
    // stored record's unfinished plate is D-2's prominent item at profile
    // open; the others are listed below it.
    let v = DashboardView::build(&data(shell::testnet4_profile()));
    let guidance = refugium_view::wizard::texts::plate_guidance("FAM-2", "mr1 card, copy 2");
    assert_eq!(v.banner[0].text, guidance);
    assert!(v.banner[1].text.contains("Dana"));
    // A profile with no such record shows none.
    for p in [shell::mainnet_profile(), shell::signet_profile()] {
        let v = DashboardView::build(&data(p));
        assert!(
            !v.banner
                .iter()
                .any(|b| b.text.contains("engraving completed"))
        );
    }
}

#[test]
fn rechecks_are_a2s_verdict_never_derived() {
    // Review GUI-M1-R2-B M7: what is offered follows A2's field alone.
    let mut d = data(shell::mainnet_profile());
    d.setups[0].plates[0].recheck = Recheck::None;
    d.setups[0].plates[1].recheck = Recheck::TypedHere;
    let v = DashboardView::build(&d);
    assert_eq!(v.setups[0].plates[0].action, "");
    assert_eq!(v.setups[0].plates[1].action, "Re-check ms1 plate A");
}

#[test]
fn test_chains_carry_mrs_rough_dates_note() {
    // Review GUI-M1-R2-B M10: mr's `tip::TEST_CHAIN_NOTE` beside the dates.
    for p in [
        shell::signet_profile(),
        shell::testnet4_profile(),
        shell::regtest_profile(),
    ] {
        let v = DashboardView::build(&data(p));
        assert_eq!(v.dates_note, mr_codec::tip::TEST_CHAIN_NOTE);
    }
}

#[test]
fn without_a_node_no_amount_and_dates_estimated_from_the_stored_tip() {
    // UI §10.2: amounts are never invented; UI §4.2 "No node at all": "The
    // dashboard still shows every stored deadline height with its estimated
    // date, labelled 'estimated, no node', and never an amount" (review
    // GUI-M1-R2-B I1).
    let d = data(shell::regtest_profile());
    assert!(d.tip.is_none());
    assert!(d.stored_tip.is_some());
    let v = DashboardView::build(&d);
    for b in &v.balances {
        assert_eq!(b.amount, "No node set up", "{}", b.caption);
        assert!(b.unit.is_empty());
    }
    for e in &v.setups[0].epochs {
        assert!(e.status.is_none());
        assert_eq!(e.amount, "No node set up");
        assert!(!e.height.is_empty());
        assert!(e.date.ends_with("(estimated, no node)"), "{}", e.date);
        let heir = &e.paths[1];
        assert!(heir.ends_with("(estimated, no node)"), "{heir}");
    }
    // Origin (block 1,000) is reached at the stored tip; epoch I is dated.
    assert_eq!(v.setups[0].epochs[0].date, "reached (estimated, no node)");
    assert_eq!(
        v.setups[0].epochs[1].date,
        "estimated between 2025-10-03 and 2025-10-03 (estimated, no node)"
    );
    assert!(!v.spending.send_offered);
}

#[test]
fn a_profile_with_no_setup_says_so() {
    let v = DashboardView::build(&data(shell::testnet3_core27_profile()));
    assert!(v.setups.is_empty());
    assert_eq!(v.empty_text, texts::NO_SETUPS);
    assert!(v.banner.is_empty());
}

#[test]
fn every_profile_has_stand_in_data() {
    for p in shell::profiles() {
        let v = DashboardView::build(&data(p));
        assert_eq!(v.kicker, "OVERVIEW · SAMPLE DATA");
        assert_eq!(v.heading, "Where your bitcoin rests");
    }
    let _: Option<Tip> = None;
}

#[test]
fn a_setups_state_drives_its_receive_whatever_receive_says() {
    // Review GUI-M1-R3 M2: a compromised or retired setup never shows a
    // hand-out, even when its `receive` is stale ("Ready" with lines).
    use refugium_view::dashboard::{ReceiveData, SetupState};
    let ready = ReceiveData::Ready {
        handout_lines: vec!["bc1q… at lead 180 days".to_owned()],
    };
    for (state, text, amber) in [
        (SetupState::Compromised, texts::SETUP_RECEIVE_STOPPED, true),
        (SetupState::Retired, texts::SETUP_RETIRED, false),
    ] {
        let mut d = data(shell::testnet4_profile());
        d.setups[0].state = state;
        d.setups[0].receive = ready.clone();
        let r = &DashboardView::build(&d).setups[0].receive;
        assert_eq!(r.text, text, "{state:?}");
        assert!(
            !r.ready && r.lines.is_empty() && r.actions.is_empty(),
            "{state:?}"
        );
        assert_eq!(r.amber, amber, "{state:?}");
    }
    // A live setup shows what its receive says.
    let mut d = data(shell::testnet4_profile());
    d.setups[0].state = SetupState::Live;
    d.setups[0].receive = ready;
    let r = &DashboardView::build(&d).setups[0].receive;
    assert!(r.ready && !r.lines.is_empty());
}

// ---------------------------------------------------------------------------
// Epoch columns show the epoch's own lock (Brian 2026-12-04, option 1): the
// column's block and date are the epoch's own absolute lock, funded or not; an
// earlier relative-lock deadline is a separate line; the tag, the banner and
// the order do not change.

#[test]
fn epoch_column_shows_its_own_lock_and_the_earlier_deadline_on_its_own_line() {
    let v = DashboardView::build(&data(shell::signet_profile()));
    let e = &v.setups[0].epochs;
    // Epoch III: own lock block 415,200, the relative heir deadline block 270,000.
    assert_eq!(e[3].height, "block 415,200");
    assert!(e[3].date.starts_with("estimated between "), "{}", e[3].date);
    assert_eq!(
        e[3].earlier,
        ["Heir 1 alone can spend from block 270,000, estimated between 2025-10-18 and 2025-11-01"]
    );
    // The spoken label has the own lock, then the earlier deadline.
    assert!(
        e[3].a11y
            .contains(", opens block 415,200, estimated between "),
        "{}",
        e[3].a11y
    );
    assert!(
        e[3].a11y
            .ends_with(", Heir 1 alone can spend from block 270,000, estimated between 2025-10-18 and 2025-11-01"),
        "{}",
        e[3].a11y
    );
    // Epoch I is funded with a relative deadline (block 300,000) after its own
    // lock (block 298,400): no earlier line. Empty epochs have none.
    assert_eq!(e[1].height, "block 298,400");
    assert!(e[1].earlier.is_empty());
    assert!(e[2].earlier.is_empty() && e[4].earlier.is_empty());
    // Mainnet: Epoch II is funded; its own lock is block 993,400 and Heir 1's
    // relative deadline, block 970,535, is the line.
    let m = DashboardView::build(&data(shell::mainnet_profile()));
    let e = &m.setups[0].epochs;
    assert_eq!(e[2].height, "block 993,400");
    assert!(
        e[2].earlier[0]
            .starts_with("Heir 1 alone can spend from block 970,535, estimated between ")
    );
    // Epoch I's own lock (block 935,000) is the earliest: no earlier line.
    assert_eq!(e[1].height, "block 935,000");
    assert!(e[1].earlier.is_empty());
}

#[test]
fn epoch_status_banner_and_calendar_keep_the_earliest_deadline() {
    let d = data(shell::signet_profile());
    let v = DashboardView::build(&d);
    let s = &v.setups[0];
    // The tag and "Plan the move" are the earliest deadline's (Refresh soon).
    assert_eq!(s.epochs[3].status, Some(EpochStatus::RefreshSoon));
    assert!(s.epochs[3].plan_move);
    // The banner words the earlier deadline, block 270,000.
    assert!(
        v.banner[0].text.contains("from block 270,000"),
        "{}",
        v.banner[0].text
    );
    assert!(
        v.banner[0]
            .text
            .ends_with("refresh these coins before then.")
    );
    // The data's next action (the .ics and the printable line read it) is untouched.
    assert!(d.actions.iter().any(|a| matches!(
        a,
        refugium_view::dashboard::NextAction::Epoch {
            epoch: 3,
            height: 270_000,
            ..
        }
    )));
}

#[test]
fn epochs_stay_in_epoch_order_whatever_their_deadlines() {
    for p in shell::profiles() {
        let d = data(p.clone());
        let v = DashboardView::build(&d);
        for (s, sv) in d.setups.iter().zip(&v.setups) {
            let numbers: Vec<u64> = s.epochs.iter().map(|e| e.epoch).collect();
            assert!(numbers.windows(2).all(|w| w[0] < w[1]), "{numbers:?}");
            let titles: Vec<&str> = sv.epochs.iter().map(|e| e.title.as_str()).collect();
            let want: Vec<String> = numbers
                .iter()
                .map(|n| refugium_view::dashboard::format::epoch_title(*n))
                .collect();
            assert_eq!(titles, want, "{} {}", p.name(), s.name);
            // The own locks climb with the epoch number: the dates read in order.
            let locks: Vec<i64> = s.epochs.iter().filter_map(|e| e.opens).collect();
            assert!(locks.windows(2).all(|w| w[0] < w[1]), "{locks:?}");
        }
    }
}

// ---------------------------------------------------------------------------
// Edge indicators (Brian 2026-12-04): epochs stay in time order, so a warned epoch
// off screen gets an indicator on its side.

use refugium_view::dashboard::edge::{self, Column, Side, Warn};

fn col(title: &str, left: Option<i64>) -> Column {
    Column {
        title: title.to_owned(),
        warn: left.map(|l| Warn {
            left: l,
            text: format!("Heir 1 alone can spend in {l} blocks"),
        }),
    }
}

#[test]
fn edge_indicator_only_for_a_warned_epoch_off_screen() {
    let cols = [
        col("Origin", None),
        col("Epoch I", Some(900)),
        col("Epoch II", None),
        col("Epoch III", Some(500)),
        col("Epoch IV", None),
    ];
    // All visible: none. A warned epoch inside the range gives nothing.
    assert_eq!(edge::edges(&cols, 0, 4), (None, None));
    assert_eq!(edge::edges(&cols, 1, 3), (None, None));
    // Epoch III hidden to the right; nothing warned hidden on the left.
    let (l, r) = edge::edges(&cols, 0, 2);
    assert_eq!(l, None);
    let r = r.unwrap();
    assert_eq!((r.side, r.index, r.count), (Side::Right, 3, 1));
    assert_eq!(
        r.text,
        "Epoch III \u{2192} Heir 1 alone can spend in 500 blocks"
    );
    // Epoch I hidden to the left only.
    let (l, r) = edge::edges(&cols, 2, 4);
    assert_eq!(r, None);
    let l = l.unwrap();
    assert_eq!((l.side, l.index, l.count), (Side::Left, 1, 1));
    assert_eq!(
        l.text,
        "\u{2190} Epoch I: Heir 1 alone can spend in 900 blocks"
    );
    // A hidden epoch that is not warned shows nothing.
    assert_eq!(edge::edges(&cols, 0, 3), (None, None));
}

#[test]
fn edge_indicator_names_the_soonest_and_counts_the_rest() {
    let cols = [
        col("Epoch I", Some(700)),
        col("Epoch II", Some(300)),
        col("Epoch III", None),
        col("Epoch IV", Some(-5)),
        col("Epoch V", Some(40)),
        col("Epoch VI", Some(40)),
    ];
    let (l, r) = edge::edges(&cols, 2, 2);
    let l = l.unwrap();
    assert_eq!((l.index, l.count), (1, 2), "the soonest of Epoch I and II");
    assert_eq!(
        l.text,
        "\u{2190} Epoch II: Heir 1 alone can spend in 300 blocks (and 1 more)"
    );
    let r = r.unwrap();
    // Past due (-5) is the soonest; a tie keeps the earlier epoch.
    assert_eq!((r.index, r.count), (3, 3));
    assert!(r.text.ends_with("(and 2 more)"), "{}", r.text);
    let (_, r) = edge::edges(&cols, 0, 3);
    assert_eq!(r.unwrap().index, 4, "a tie keeps the earlier epoch");
}

#[test]
fn the_overview_horizon_flags_a_warned_far_future_epoch_off_screen() {
    // Mainnet's Family vault: Epoch VIII is funded, Refresh soon (Heir 1's relative
    // deadline), and far to the right of a window that shows Origin to Epoch III.
    let m = DashboardView::build(&data(shell::mainnet_profile()));
    let s = &m.setups[0];
    assert_eq!(s.epochs[8].title, "Epoch VIII");
    assert_eq!(s.epochs[8].height, "block 1,343,800");
    let w = s.epochs[8].warn.as_ref().expect("the warning");
    assert_eq!(w.left, 936_000 - 912_345);
    assert_eq!(
        w.text,
        "Heir 1 alone can spend in 23,655 blocks (147 to 181 days)"
    );
    let (l, r) = s.edges(0, 3);
    assert_eq!(l, None);
    let r = r.expect("the right indicator");
    assert_eq!((r.side, r.index, r.count), (Side::Right, 8, 1));
    assert!(
        r.text
            .starts_with("Epoch VIII \u{2192} Heir 1 alone can spend in 23,655 blocks"),
        "{}",
        r.text
    );
    // With Epoch VIII in view there is no indicator; Epoch I (Move soon) is hidden left
    // of a window that starts at Epoch II, and it is the soonest on that side.
    assert_eq!(s.edges(1, 8), (None, None));
    let (l, _) = s.edges(2, 8);
    let l = l.unwrap();
    assert_eq!((l.index, l.count), (1, 1));
    assert!(l.text.starts_with("\u{2190} Epoch I: "), "{}", l.text);
}
