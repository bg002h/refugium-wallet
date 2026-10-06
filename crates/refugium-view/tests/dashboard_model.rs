//! The dashboard's view model over the stand-in fixtures (plan U2; UI §7).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::dashboard::fixtures::{self, DEFAULT_CEILING};
use refugium_view::dashboard::format::{self, Tip};
use refugium_view::dashboard::{
    BannerAction, DashboardData, DashboardView, EpochStatus, Opening, texts,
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
                // The column's date is the earliest non-quorum opening.
                let earliest = [rel, abs].into_iter().flatten().min();
                assert_eq!(earliest, Some(opens), "{ctx}");
            }
        }
    }
}

#[test]
fn signet_banner_is_the_specs_d2_example() {
    let d = data(shell::signet_profile());
    let v = DashboardView::build(&d);
    let tip = d.tip.unwrap();
    let date = format::about_date(mr_codec::tip::height_time(270_000, tip));
    assert_eq!(date, "about Oct 2025");
    assert_eq!(
        v.banner[0].text,
        "Heir 1 can spend 0.30000000 sBTC in Epoch III from block 270,000, about Oct 2025: \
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
            "Heir 1 alone: 328 days after each deposit, earliest block 270,000, about Oct 2025",
            "Heir 1 with any 1 of 3: from block 415,200, about Apr 2028",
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
    assert_eq!(v.balances[3].amount, "0.03150000");
    assert_eq!(v.balances[3].note, texts::SPENDING_NOTE);
    assert_eq!(d.spending.ceiling, DEFAULT_CEILING);
    // D-2: the epoch first, the signer gap, then the excess above the ceiling.
    assert!(
        v.banner[0]
            .text
            .starts_with("Heir 2 can spend 0.42000000 BTC in Epoch I from block 935,000, about ")
    );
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
            .starts_with("Epoch 1, Move soon, 0.42000000 BTC, opens block 935,000, about "),
        "{}",
        e[1].a11y
    );
    assert!(e[1].plan_move && !e[2].plan_move);
    assert_eq!(e[2].bar, 1.0);
    assert_eq!(e[4].amount, "—");
    // Origin is reached at the tip.
    assert_eq!(e[0].date, "reached");
    // D-4 / D-5 wording.
    let plates = &v.setups[0].plates;
    assert_eq!(plates[0].status, "verified 2025-08-20");
    assert_eq!(plates[1].action, "Check plate A in a sitting");
    assert_eq!(
        plates[2].status,
        "verified at creation, held by Heir 1's kit"
    );
    assert_eq!(plates[2].action, "");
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
    // Opened from its plates: D-5 is unknown.
    assert_eq!(v.setups[0].signers_note, "unknown, re-check your signers");
    assert!(v.setups[0].signers.is_empty());
    // A window refusal never offers "consent now".
    assert_eq!(
        v.setups[0].receive.actions,
        ["Use the longest lead", "Move to a new setup"]
    );
}

#[test]
fn without_a_node_no_amount_and_no_date_is_invented() {
    // UI §10.2: "Amounts and dates are never invented: without a usable node the
    // app shows §4.2's states instead."
    let d = data(shell::regtest_profile());
    assert!(d.tip.is_none());
    let v = DashboardView::build(&d);
    for b in &v.balances {
        assert_eq!(b.amount, "No node set up", "{}", b.caption);
        assert!(b.unit.is_empty());
    }
    for e in &v.setups[0].epochs {
        assert!(e.date.is_empty(), "{}", e.title);
        assert!(e.status.is_none());
        assert_eq!(e.amount, "No node set up");
        assert!(!e.height.is_empty());
        for p in &e.paths {
            assert!(!p.contains("about "), "{p}");
        }
    }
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
