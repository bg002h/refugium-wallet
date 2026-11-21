//! UI §5.4 (numbers, dates and epochs) and the §7 texts the dashboard composes,
//! checked against the spec's own examples verbatim (plan U2; lane U: every
//! formatting rule the screen shows lives in refugium-view, unit-tested).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::dashboard::format::{
    self, Dating, Tip, amount, amount_with_unit, block, date_line, epoch_a11y, epoch_command,
    epoch_numeral, epoch_title, record_date, wait_text, when,
};
use refugium_view::dashboard::texts;
use refugium_view::dashboard::{
    EpochActionKind, EpochStatus, NextAction, Opening, PathData, banner_text, path_line,
};

// 2025-08-24T00:00:00Z.
const TIP: Tip = Tip {
    height: 912_345,
    time: 1_755_993_600,
};

#[test]
fn amounts_always_show_eight_decimals_with_a_dot() {
    // §5.4: "Amounts always show 8 decimals with "." as separator, whatever the locale."
    assert_eq!(amount(30_000_000), "0.30000000");
    assert_eq!(amount(0), "0.00000000");
    assert_eq!(amount(1), "0.00000001");
    assert_eq!(amount(300_150_000), "3.00150000");
    assert_eq!(amount(2_100_000_000_000_000), "21000000.00000000");
    assert_eq!(amount_with_unit(30_000_000, "sBTC"), "0.30000000 sBTC");
}

#[test]
fn dates_are_mrs_band_verbatim() {
    // §5.4: a block height's date is mr's, verbatim: never one date.
    let band = "estimated between 2025-10-28 and 2025-11-04";
    assert_eq!(format::height_when(922_345, TIP, false), band);
    assert_eq!(
        format::height_when(922_345, TIP, false),
        mr_codec::tip::height_when(922_345, TIP, false)
    );
    // The library's own end of dates and its other words pass through.
    let far = format::height_when(i64::MAX / 2, TIP, false);
    assert_eq!(far, mr_codec::tip::height_when(i64::MAX / 2, TIP, false));
    assert!(far.starts_with("estimated"), "{far}");
    assert_eq!(format::height_when(900_000, TIP, false), "reached");
    assert_eq!(format::open_row(), "any time, an open row");
}

#[test]
fn every_date_comes_with_its_height_from_the_library() {
    // §5.4: "The height is shown beside every date. The UI never converts blocks
    // to time." The date is mr's (9 minutes per block, tip::height_time).
    assert_eq!(block(1_260_000), "block 1,260,000");
    let later = TIP.height + 10_000; // 10,000 blocks at 540 s = 62.5 days.
    assert_eq!(
        when(later, Dating::Live(TIP)),
        "block 922,345, estimated between 2025-10-28 and 2025-11-04"
    );
    // A height the tip has reached gets mr's word for it, not a date.
    assert_eq!(when(900_000, Dating::Live(TIP)), "block 900,000, reached");
    // With no tip known at all, heights only.
    assert_eq!(when(1_260_000, Dating::Unknown), "block 1,260,000");
}

#[test]
fn without_a_node_dates_come_from_the_stored_tip_labelled() {
    // UI §4.2 "No node at all": "The dashboard still shows every stored
    // deadline height with its estimated date, labelled 'estimated, no node'"
    // (review GUI-M1-R2-B I1; owner question 10 default: the last tip A1 saw).
    let later = TIP.height + 10_000;
    assert_eq!(
        when(later, Dating::Stored(TIP)),
        "block 922,345, estimated between 2025-10-28 and 2025-11-04 (estimated, no node)"
    );
    assert_eq!(
        date_line(later, Dating::Stored(TIP)),
        "estimated between 2025-10-28 and 2025-11-04 (estimated, no node)"
    );
    assert_eq!(
        date_line(later, Dating::Live(TIP)),
        "estimated between 2025-10-28 and 2025-11-04"
    );
    assert_eq!(date_line(later, Dating::Unknown), "");
}

#[test]
fn dates_follow_mrs_height_when_including_an_open_row() {
    // Review GUI-M1-R2-B M6: mr's `tip::height_when`, verbatim.
    assert_eq!(format::height_when(900_000, TIP, false), "reached");
    assert_eq!(format::open_row(), "any time, an open row");
    let row = PathData {
        who: "Heir alone".into(),
        opening: Opening::OpenRow,
    };
    assert_eq!(
        path_line(&row, Dating::Live(TIP)),
        "Heir alone: any time, an open row"
    );
}

#[test]
fn record_dates_are_utc_calendar_dates_in_words() {
    // Owner question 9 default: "verified 20 Aug 2025".
    assert_eq!(record_date("2025-08-20"), "20 Aug 2025");
    assert_eq!(record_date("2024-01-05"), "5 Jan 2024");
    assert_eq!(texts::verified("2025-08-20"), "verified 20 Aug 2025");
}

#[test]
fn relative_waits_are_the_librarys_after_n_days_family() {
    // §5.4: "durations rounded down in the "after N days" family"; mr's
    // hot::days_text at 540 s a block. 65,535 blocks = 409.6 days -> 409.
    assert_eq!(wait_text(65_535), "65,535 blocks (409 to 501 days)");
    assert_eq!(wait_text(160), "160 blocks (1 to 2 days)");
    assert_eq!(wait_text(144), "144 blocks (21 to 27 hours)");
    assert_eq!(wait_text(52_560), "52,560 blocks (328 to 402 days)");
}

#[test]
fn epochs_are_origin_then_roman_then_arabic_above_xxxix() {
    // §5.4: epoch 0 is Origin; "Epoch III"; "(mr epoch 3)"; "Numerals above
    // XXXIX switch to Arabic numbers"; "Every numeral has an accessible name
    // ("Epoch 3", "Origin epoch")".
    assert_eq!(epoch_title(0), "Origin");
    assert_eq!(epoch_a11y(0), "Origin epoch");
    assert_eq!(epoch_title(3), "Epoch III");
    assert_eq!(epoch_a11y(3), "Epoch 3");
    assert_eq!(epoch_command(3), "Epoch III (mr epoch 3)");
    assert_eq!(epoch_command(0), "Origin (mr epoch 0)");
    for (n, r) in [
        (1, "I"),
        (2, "II"),
        (4, "IV"),
        (5, "V"),
        (9, "IX"),
        (14, "XIV"),
        (19, "XIX"),
        (24, "XXIV"),
        (29, "XXIX"),
        (38, "XXXVIII"),
        (39, "XXXIX"),
    ] {
        assert_eq!(epoch_numeral(n), r, "epoch {n}");
    }
    assert_eq!(epoch_numeral(40), "40");
    assert_eq!(epoch_title(40), "Epoch 40");
    assert_eq!(epoch_a11y(40), "Epoch 40");
    assert_eq!(epoch_numeral(1_000), "1000");
}

#[test]
fn status_tags_are_the_specs() {
    // §7 "Epoch status tags", each with icon and colour; amber ones hatched,
    // except Open, which is a solid bar.
    let rows = [
        (EpochStatus::Empty, "Empty", false, false),
        (EpochStatus::Funded, "Funded", false, false),
        (EpochStatus::RefreshSoon, "Refresh soon", true, true),
        (EpochStatus::MoveSoon, "Move soon", true, true),
        (EpochStatus::Open, "Open", true, false),
    ];
    for (s, label, amber, hatched) in rows {
        assert_eq!(s.label(), label);
        assert_eq!(s.is_amber(), amber, "{label}");
        assert_eq!(s.hatched(), hatched, "{label}");
    }
}

#[test]
fn the_d2_example_is_reproduced_verbatim() {
    // §7 D-2: "Example: "Heir 1 can spend 0.30000000 sBTC in Epoch III from
    // block H, estimated between <e> and <l>: refresh these coins before then.""
    let a = NextAction::Epoch {
        setup: 0,
        who: "Heir 1".into(),
        sats: 30_000_000,
        epoch: 3,
        height: 1_260_000,
        kind: EpochActionKind::Refresh,
    };
    let text = banner_text(&a, "sBTC", Dating::Unknown);
    assert_eq!(
        text,
        "Heir 1 can spend 0.30000000 sBTC in Epoch III from block 1,260,000: refresh these coins before then."
    );
    let dated = banner_text(&a, "sBTC", Dating::Live(TIP));
    assert_eq!(
        dated,
        "Heir 1 can spend 0.30000000 sBTC in Epoch III from block 1,260,000, estimated between 2031-12-04 and 2032-08-01: refresh these coins before then."
    );
}

#[test]
fn other_d2_items_use_the_specs_words() {
    assert_eq!(
        banner_text(
            &NextAction::MoveExcess { excess: 2_150_000 },
            "BTC",
            Dating::Unknown
        ),
        "Move the excess to cold"
    );
    assert_eq!(
        banner_text(
            &NextAction::DepositDeadline { setup: 0 },
            "BTC",
            Dating::Unknown
        ),
        "Add this deposit's deadline to your calendar"
    );
    assert_eq!(
        banner_text(
            &NextAction::Waypoint {
                sats: 50_000_000,
                new_setup: "Family vault 2".into(),
                by: "2026-12-01".into(),
            },
            "BTC",
            Dating::Unknown
        ),
        "Move 0.50000000 BTC from the waypoint into Family vault 2"
    );
}

#[test]
fn paths_are_listed_in_words_with_their_own_opening() {
    // §7 D-3: "("Heir 2 alone: from block H"; "Heir 1 alone: <library duration>
    // after each deposit, earliest block H")".
    let abs = PathData {
        who: "Heir 2 alone".into(),
        opening: Opening::Absolute { height: 1_260_000 },
    };
    assert_eq!(
        path_line(&abs, Dating::Unknown),
        "Heir 2 alone: from block 1,260,000"
    );
    let rel = PathData {
        who: "Heir 1 alone".into(),
        opening: Opening::Relative {
            blocks: 65_535,
            earliest: Some(1_000_000),
        },
    };
    assert_eq!(
        path_line(&rel, Dating::Unknown),
        "Heir 1 alone: 65,535 blocks (409 to 501 days) after each deposit, earliest block 1,000,000"
    );
    let rel_dated = path_line(&rel, Dating::Live(TIP));
    assert_eq!(
        rel_dated,
        "Heir 1 alone: 65,535 blocks (409 to 501 days) after each deposit, earliest block 1,000,000, estimated between 2027-03-25 and 2027-05-25"
    );
    let rel_empty = PathData {
        who: "Heir 1 alone".into(),
        opening: Opening::Relative {
            blocks: 65_535,
            earliest: None,
        },
    };
    assert_eq!(
        path_line(&rel_empty, Dating::Unknown),
        "Heir 1 alone: 65,535 blocks (409 to 501 days) after each deposit"
    );
}

#[test]
fn verbatim_texts_are_the_specs() {
    assert_eq!(
        texts::SPENDING_NOTE,
        "kept on this online computer: hold small amounts only"
    );
    assert_eq!(
        texts::SEND_LIMIT,
        "this computer cannot protect a payment from itself; keep only small amounts here"
    );
    assert_eq!(texts::SEND_CHECK, "check it on the receiver's own screen");
    assert_eq!(
        texts::LOST_OR_COMPROMISED,
        "This computer was lost or compromised"
    );
    assert_eq!(texts::WAYPOINT_NOTE, "Waypoint: heirs cannot find this");
    assert_eq!(texts::PLAN_THE_MOVE, "Plan the move");
    assert_eq!(texts::SIGNERS_UNKNOWN, "unknown, re-check your signers");
    assert_eq!(
        texts::holder_way_out("Dana"),
        "If Dana cannot run their sitting: retire this setup and create it again (Recovery manual)"
    );
    assert_eq!(texts::check_in_sitting('C'), "Check plate C in a sitting");
    assert_eq!(texts::verified("2025-08-20"), "verified 20 Aug 2025");
    assert_eq!(
        texts::held_by("Heir 1's kit"),
        "verified at creation, held by Heir 1's kit"
    );
    assert_eq!(texts::MOVE_TO_NEW_SETUP, "Move to a new setup");
    // The next-start text after a send (UI §10.3), the spec's own clause.
    assert!(
        texts::NEXT_START_AFTER_SEND
            .to_lowercase()
            .contains("look up the transaction on the node before sending again")
    );
    let _ = format::MONTHS;
}
