//! Every heir's date is judged by itself, together with that heir's own wait: random Refugiums of one
//! to three heirs, blocks and dates mixed, against this test's own reckoning.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stderr)]

mod heir_dates;

use heir_dates::{At, DAY, Heir, Rng, label, said, wrong};
use refugium_view::action::block::block_text;
use refugium_view::balance::FirstEpoch;
use refugium_view::dashboard::grid::{Tag, date_unix};
use refugium_view::epoch::Kind;
use refugium_view::send::fallback::{Ack, FallbackKind, fallback_text};

const TIP: u64 = 1_000_000;

fn day(d: &str) -> u64 {
    u64::try_from(date_unix(d).unwrap()).unwrap()
}

/// Send's change block: heir 1's day has passed, and heir 2's block is reached though their wait
/// still runs. Heir 1 can spend the change at once, so the sentence is asked, not the tick.
#[test]
fn a_passed_date_beside_a_reached_block_says_the_change_is_open() {
    let heirs = [
        Heir {
            date: Some(day("2026-06-01")),
            ..Heir::default()
        },
        Heir {
            height: Some(TIP - 5),
            wait: Some(26_000),
            date: None,
        },
    ];
    let t = fallback_text(
        "Savings",
        0,
        &label(&heirs),
        FallbackKind::Open,
        TIP,
        at().mediantime,
    );
    assert_eq!(t.ack, Ack::Sentence, "{t:?}");
    assert!(
        t.lines[1].contains(" opened to your heirs on 2026-06-01"),
        "{t:?}"
    );
}

/// Refresh the wait inside the lead: heir 2's date and wait do not hide the block at which heir 1
/// can spend, whatever a refresh does.
#[test]
fn a_dated_wait_does_not_hide_another_heirs_block_from_a_refresh() {
    let heirs = [
        Heir {
            height: Some(TIP + 9_000),
            ..Heir::default()
        },
        dated("2030-01-01", 30_000),
    ];
    let b = block_text(
        Some(Kind::InsideLead),
        0,
        &label(&heirs),
        &FirstEpoch::Epoch(1),
        TIP,
        at().mediantime,
    )
    .expect("the block above Refresh");
    assert!(b.body.unwrap().contains("whatever the wait"));
    assert!(matches!(b.ack, Ack::Tick(t) if t.contains("1,009,000")));
}

/// Noon of 2026-12-25, a coin of 20,000 confirmations (first block 980,001).
fn at() -> At {
    At {
        blocks: TIP,
        mediantime: day("2026-12-25") + DAY / 2,
        confirmations: 20_000,
    }
}

fn dated(date: &str, wait: u64) -> Heir {
    Heir {
        date: Some(day(date)),
        wait: Some(wait),
        height: None,
    }
}

/// A second heir with a date and a shorter wait than the first can spend from that date: the page,
/// the row and the dashboard name it beside the first heir's block.
#[test]
fn a_date_with_a_shorter_wait_is_named_beside_the_longer_wait() {
    let plain = Heir {
        wait: Some(65_000),
        ..Heir::default()
    };
    for first in [plain, dated("2026-06-01", 65_000)] {
        let heirs = [first, dated("2027-06-01", 26_000)];
        let s = said(&heirs, at());
        let itself = "Origin itself opens to your heirs on 2027-06-01, if that comes first.";
        assert!(
            s.page.card.iter().any(|l| l == itself),
            "{:#?}",
            s.page.card
        );
        assert!(s.hover.iter().any(|l| l == itself), "{:#?}", s.hover);
        assert!(
            s.page.activity[0]
                .opens
                .contains("or on 2027-06-01, if that comes first"),
            "{:?}",
            s.page.activity[0].opens
        );
        assert!(
            s.reading
                .iter()
                .any(|l| l == "opens 2027-06-01 at the earliest"),
            "{:?}",
            s.reading
        );
    }
}

/// A new coin, and the second heir's date comes long before the end of that heir's own wait: nobody can
/// spend for half a year. The date is no opening and no cause for alarm; the end of the wait is named.
#[test]
fn a_date_before_the_end_of_its_own_wait_is_no_opening() {
    let plain = Heir {
        wait: Some(65_000),
        ..Heir::default()
    };
    let at = At {
        confirmations: 1,
        ..at()
    };
    for first in [plain, dated("2026-06-01", 65_000)] {
        let s = said(&[first, dated("2027-01-01", 30_000)], at);
        let all = format!(
            "{:#?}{:#?}{:#?}{:#?}{:#?}",
            s.page.card, s.page.note, s.page.activity, s.hover, s.reading
        );
        assert!(!all.contains("2027-01-01"), "{all}");
        assert_eq!(s.tag, Some(Tag::Funded), "{all}");
        assert_eq!(s.first, Some(30_000), "{all}");
        assert!(
            s.hover.iter().any(|l| l.contains("block 1,030,000")),
            "{all}"
        );
    }
}

/// One heir's date never holds the coins of another heir who waits for a block: no "whichever comes
/// later" with a date eight years off.
#[test]
fn a_date_does_not_hold_back_an_heir_who_waits_for_a_block() {
    let block = Heir {
        height: Some(1_010_000),
        wait: Some(26_000),
        date: None,
    };
    let s = said(&[block, dated("2035-01-01", 30_000)], at());
    assert_eq!(s.first, Some(10_000));
    let all = format!("{:#?}{:#?}{:#?}", s.page.card, s.page.deposits, s.hover);
    assert!(!all.contains("2035-01-01"), "{all}");
    assert!(all.contains("block 1,010,000"), "{all}");
    assert!(
        s.page.activity[0].opens.contains("block 1,010,000"),
        "{all}"
    );
}

/// 20,000 Refugiums: what is open reads as open and nothing else does; no screen names an opening
/// later than the earliest one.
#[test]
fn random_heirs_open_when_the_rules_say() {
    let mut rng = Rng(0x5EED_1226);
    let (mut bad, mut opened, mut edges, mut mixed) = (vec![], 0, 0, 0);
    for case in 0..20_000 {
        let today = day("2026-12-25");
        let mut heirs: Vec<Heir> = vec![];
        for _ in 0..rng.pick(1, 4) {
            let last = heirs.iter().rev().find_map(|h| h.date);
            let date = match last {
                Some(d) if rng.below(3) == 0 => d,
                _ => today + rng.below(1_400) * DAY - 400 * DAY,
            };
            let height = TIP - 30_000 + rng.below(160_000);
            let wait = Some(rng.pick(1, 65_536));
            heirs.push(match rng.below(5) {
                0 => Heir {
                    height: Some(height),
                    ..Heir::default()
                },
                1 => Heir {
                    date: Some(date),
                    ..Heir::default()
                },
                2 => Heir {
                    wait,
                    ..Heir::default()
                },
                3 => Heir {
                    height: Some(height),
                    wait,
                    date: None,
                },
                _ => Heir {
                    date: Some(date),
                    wait,
                    height: None,
                },
            });
        }
        let dates: Vec<u64> = heirs.iter().filter_map(|h| h.date).collect();
        let mediantime = if dates.is_empty() || rng.below(2) == 0 {
            today + rng.below(DAY)
        } else {
            edges += 1;
            dates[usize::try_from(rng.below(dates.len() as u64)).unwrap()] - 1 + rng.below(3)
        };
        let at = At {
            blocks: TIP,
            mediantime,
            confirmations: rng.pick(1, 66_000),
        };
        let open = heirs.iter().any(|h| h.left(at) == 0);
        opened += u32::from(open);
        mixed += u32::from(!dates.is_empty() && heirs.iter().any(|h| h.height.is_some()));
        let s = said(&heirs, at);
        assert!(s.tag != Some(Tag::Empty));
        for w in wrong(&heirs, at, open, &s) {
            bad.push(format!("case {case}: {w}\n  {heirs:?}\n  {at:?}"));
        }
    }
    eprintln!("open {opened}, at a date's edge {edges}, blocks and dates mixed {mixed}");
    assert!(opened > 2_000 && edges > 2_000 && mixed > 2_000);
    let early = |w: &&String| {
        w.contains("too early") || w.contains("says Move soon") || w.contains("the note names")
    };
    eprintln!(
        "wrong {}, of these too early {}",
        bad.len(),
        bad.iter().filter(early).count()
    );
    assert!(
        bad.is_empty(),
        "{} wrong:\n{}",
        bad.len(),
        bad.iter().take(12).cloned().collect::<Vec<_>>().join("\n")
    );
}
