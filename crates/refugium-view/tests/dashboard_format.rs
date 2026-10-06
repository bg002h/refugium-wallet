//! UI §5.4 (numbers, dates and epochs) and the §7 texts the dashboard composes,
//! checked against the spec's own examples verbatim (plan U2; lane U: every
//! formatting rule the screen shows lives in refugium-view, unit-tested).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::dashboard::format::{
    self, Tip, about_date, amount, amount_with_unit, block, epoch_a11y, epoch_command,
    epoch_numeral, epoch_title, wait_text, when,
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
fn dates_read_about_mon_yyyy_in_utc() {
    // §5.4: "Dates read "about Mon YYYY" in UTC, English month names in v1."
    assert_eq!(about_date(1_755_993_600), "about Aug 2025");
    // 2028-01-01T00:00:00Z and one second before, at the UTC boundary.
    assert_eq!(about_date(1_830_297_600), "about Jan 2028");
    assert_eq!(about_date(1_830_297_599), "about Dec 2027");
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    // The 15th of each month of 2030.
    let starts = [
        1_894_665_600i64,
        1_897_344_000,
        1_899_763_200,
        1_902_441_600,
        1_905_033_600,
        1_907_712_000,
        1_910_304_000,
        1_912_982_400,
        1_915_660_800,
        1_918_252_800,
        1_920_931_200,
        1_923_523_200,
    ];
    for (m, t) in months.iter().zip(starts) {
        assert_eq!(about_date(t), format!("about {m} 2030"));
    }
    // The library's own end of dates passes through.
    assert_eq!(about_date(i64::MAX / 2), "after the year 9999");
}

#[test]
fn every_date_comes_with_its_height_from_the_library() {
    // §5.4: "The height is shown beside every date. The UI never converts blocks
    // to time." The date is mr's (9 minutes per block, tip::height_time).
    assert_eq!(block(1_260_000), "block 1,260,000");
    let later = TIP.height + 10_000; // 10,000 blocks at 540 s = 62.5 days.
    let expected = about_date(mr_codec::tip::height_time(later, TIP));
    assert_eq!(expected, "about Oct 2025");
    assert_eq!(when(later, Some(TIP)), "block 922,345, about Oct 2025");
    // A height the tip has reached gets mr's word for it, not a date.
    assert_eq!(when(900_000, Some(TIP)), "block 900,000, reached");
    // Without a usable node, heights only (§10.2: dates are never invented).
    assert_eq!(when(1_260_000, None), "block 1,260,000");
}

#[test]
fn relative_waits_are_the_librarys_after_n_days_family() {
    // §5.4: "durations rounded down in the "after N days" family"; mr's
    // hot::days_text at 540 s a block. 65,535 blocks = 409.6 days -> 409.
    assert_eq!(wait_text(65_535), "409 days");
    assert_eq!(wait_text(160), "1 day");
    assert_eq!(wait_text(144), "21 hours");
    assert_eq!(wait_text(52_560), "328 days");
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
    // block H, about Mon YYYY: refresh these coins before then.""
    let a = NextAction::Epoch {
        setup: 0,
        who: "Heir 1".into(),
        sats: 30_000_000,
        epoch: 3,
        height: 1_260_000,
        kind: EpochActionKind::Refresh,
    };
    let text = banner_text(&a, "sBTC", None);
    assert_eq!(
        text,
        "Heir 1 can spend 0.30000000 sBTC in Epoch III from block 1,260,000: refresh these coins before then."
    );
    let dated = banner_text(&a, "sBTC", Some(TIP));
    let date = about_date(mr_codec::tip::height_time(1_260_000, TIP));
    assert_eq!(
        dated,
        format!(
            "Heir 1 can spend 0.30000000 sBTC in Epoch III from block 1,260,000, {date}: refresh these coins before then."
        )
    );
}

#[test]
fn other_d2_items_use_the_specs_words() {
    assert_eq!(
        banner_text(&NextAction::MoveExcess { excess: 2_150_000 }, "BTC", None),
        "Move the excess to cold"
    );
    assert_eq!(
        banner_text(&NextAction::DepositDeadline { setup: 0 }, "BTC", None),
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
            None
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
    assert_eq!(path_line(&abs, None), "Heir 2 alone: from block 1,260,000");
    let rel = PathData {
        who: "Heir 1 alone".into(),
        opening: Opening::Relative {
            blocks: 65_535,
            earliest: Some(1_000_000),
        },
    };
    assert_eq!(
        path_line(&rel, None),
        "Heir 1 alone: 409 days after each deposit, earliest block 1,000,000"
    );
    let rel_dated = path_line(&rel, Some(TIP));
    assert!(
        rel_dated.starts_with(
            "Heir 1 alone: 409 days after each deposit, earliest block 1,000,000, about "
        ),
        "{rel_dated}"
    );
    let rel_empty = PathData {
        who: "Heir 1 alone".into(),
        opening: Opening::Relative {
            blocks: 65_535,
            earliest: None,
        },
    };
    assert_eq!(
        path_line(&rel_empty, None),
        "Heir 1 alone: 409 days after each deposit"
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
    assert_eq!(texts::verified("2025-08-20"), "verified 2025-08-20");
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
