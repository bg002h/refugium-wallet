//! What Refresh, Move forward and Send say of the day the heirs can spend, against a second
//! calculation: the picture, its Details, the blocks to tick or type, and the wallet page's rows of
//! several coins. `heir_dates_random.rs` looks at the dashboard and the page of one coin.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stderr)]

mod heir_dates;

use std::collections::BTreeMap;

use heir_dates::{DAY, Heir, Rng, label};
use refugium_view::action::ActionKind;
use refugium_view::action::block::{BlockText, block_text};
use refugium_view::action::picture::{Facts, OPEN_NOW, PictureView, details, picture};
use refugium_view::balance::FirstEpoch;
use refugium_view::epoch::Kind;
use refugium_view::send::fallback::{Ack, FallbackKind, FallbackText, fallback_text};
use refugium_view::wallet::{Coin, WalletInput, wallet_screen};

const TIP: u64 = 1_000_000;
/// 2026-12-25, midnight UTC.
const TODAY: u64 = 1_798_156_800;
/// An estimate at 600 seconds a block may differ by one block.
const BLOCK: u64 = 600;

/// Seconds from the tip until heir `h` spends a coin first confirmed in block `born`; 0 is now.
fn left(h: &Heir, born: u64, now: u64) -> u64 {
    let height = h.height.map_or(0, |n| n.saturating_sub(TIP) * 600);
    let wait = h.wait.map_or(0, |n| (born + n).saturating_sub(TIP) * 600);
    let date = h.date.map_or(0, |d| (d + 1).saturating_sub(now));
    height.max(wait).max(date)
}

fn first(heirs: &[Heir], born: u64, now: u64) -> u64 {
    heirs.iter().map(|h| left(h, born, now)).min().unwrap()
}

/// The earliest opening a text names, in seconds from now: a date, "block N" or "in N blocks". An
/// estimate's two dates belong to its block.
fn named(text: &str, now: u64) -> Option<u64> {
    let text = text
        .split("estimated between ")
        .enumerate()
        .map(|(i, p)| if i == 0 { p } else { &p[25..] })
        .collect::<String>();
    let words: Vec<&str> = text.split_whitespace().collect();
    let number = |w: &str| w.replace(|c: char| !c.is_ascii_digit(), "").parse::<u64>();
    let mut found = vec![];
    for (i, w) in words.iter().enumerate() {
        let clean = w.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        if let Ok(d) = chrono::NaiveDate::parse_from_str(clean, "%Y-%m-%d") {
            let t = d.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp();
            found.push((u64::try_from(t).unwrap() + 1).saturating_sub(now));
        }
        let Some(before) = i.checked_sub(1).map(|p| words[p]) else {
            continue;
        };
        let blocks = words.get(i + 1).is_some_and(|w| w.starts_with("block"));
        match (before, number(w)) {
            ("block", Ok(n)) => found.push(n.saturating_sub(TIP) * 600),
            ("in", Ok(n)) if blocks => found.push(n * 600),
            _ => {}
        }
    }
    found.into_iter().min()
}

/// What is wrong with `text` on a coin first confirmed in block `born`. Every heir's own condition in
/// full is true on any day; the tip's own day counts as reached on these screens.
fn fault(text: &str, heirs: &[Heir], born: u64, now: u64) -> Option<&'static str> {
    if text.contains("Heir spending conditions: ") {
        let all = (1..=heirs.len()).all(|i| text.contains(&format!("@{i} ")));
        return (!all).then_some("leaves an heir out");
    }
    let left = first(heirs, born, now);
    if text.contains(OPEN_NOW) {
        return (left > DAY).then_some("says open, is not");
    }
    named(text, now)
        .is_some_and(|n| n > left + BLOCK)
        .then_some("names a later opening")
}

fn heirs(rng: &mut Rng, ahead: bool) -> Vec<Heir> {
    let one = |rng: &mut Rng| {
        let (height, date) = if ahead {
            (
                TIP + 1 + rng.below(160_000),
                TODAY + DAY + rng.below(1_400) * DAY,
            )
        } else {
            (
                TIP - 30_000 + rng.below(160_000),
                TODAY + rng.below(1_400) * DAY - 400 * DAY,
            )
        };
        let (height, date, wait) = (Some(height), Some(date), Some(rng.pick(1, 65_536)));
        let none = Heir::default();
        match rng.below(5) {
            0 => Heir { height, ..none },
            1 => Heir { date, ..none },
            2 => Heir { wait, ..none },
            3 => Heir {
                height,
                wait,
                ..none
            },
            _ => Heir { date, wait, ..none },
        }
    };
    (0..rng.pick(1, 4)).map(|_| one(rng)).collect()
}

/// The epoch's kind as mr tells it: a block or date of some heir is behind, or inside the 180 days.
fn kind(heirs: &[Heir], now: u64) -> Kind {
    let within = |days: u64| {
        heirs.iter().any(|h| {
            h.height.is_some_and(|n| n < TIP + days * 144)
                || h.date.is_some_and(|d| d < now + days * DAY)
        })
    };
    if within(0) {
        Kind::Open
    } else if within(180) {
        Kind::InsideLead
    } else {
        Kind::TakesDeposits
    }
}

fn facts<'a>(kind: ActionKind, src: &'a str, tgt: &'a str, oldest: u64, now: u64) -> Facts<'a> {
    Facts {
        kind,
        e: 0,
        t: u64::from(kind == ActionKind::Move),
        refuge: "Savings",
        src_label: src,
        tgt_label: Some(tgt),
        src_kind: None,
        blocks: TIP,
        mediantime: now,
        confirmed: 100_000,
        deposits: 2,
        unconfirmed: 0,
        oldest: Some(oldest),
        target_existing: 0,
        fee: Some(500),
    }
}

fn opening_rows(f: &Facts) -> Vec<String> {
    details(f)
        .into_iter()
        .filter(|r| r.label.starts_with("Opens to your heirs"))
        .map(|r| r.value)
        .collect()
}

fn refresh(heirs: &[Heir], kind: Kind, now: u64) -> Option<BlockText> {
    block_text(
        Some(kind),
        0,
        &label(heirs),
        &FirstEpoch::Epoch(1),
        TIP,
        now,
    )
}

fn send(heirs: &[Heir], kind: Kind, now: u64) -> FallbackText {
    let kind = if kind == Kind::Open {
        FallbackKind::Open
    } else {
        FallbackKind::InsideLead
    };
    fallback_text("Savings", 0, &label(heirs), kind, TIP, now)
}

fn shown(heirs: &[Heir], oldest: u64, now: u64) -> PictureView {
    let l = label(heirs);
    picture(&facts(ActionKind::Refresh, &l, &l, oldest, now)).unwrap()
}

/// Move forward into an epoch where one heir waits 38,788 blocks, another has a date and a short wait,
/// and the third a block two years off: Details names no block that comes last.
#[test]
fn details_of_a_move_do_not_name_the_last_heirs_block_alone() {
    let wait = |n| Heir {
        wait: Some(n),
        ..Heir::default()
    };
    let block = Heir {
        height: Some(1_121_937),
        ..Heir::default()
    };
    let dated = Heir {
        date: Some(TODAY + 451 * DAY),
        ..wait(6_184)
    };
    let (src, tgt) = (label(&[wait(58_155)]), label(&[block, dated, wait(38_788)]));
    let rows = opening_rows(&facts(ActionKind::Move, &src, &tgt, 49_017, TODAY));
    assert_eq!(rows.len(), 1);
    assert!(rows[0].contains("+ 38788 blocks"), "{rows:?}");
}

/// A move into a main wallet that heir 2's date has opened, while the block of heir 1 is years off:
/// Details does not give that block as the opening.
#[test]
fn details_of_a_move_in_say_that_the_wallet_is_open() {
    let block = Heir {
        height: Some(1_123_225),
        ..Heir::default()
    };
    let dated = Heir {
        date: Some(TODAY - 189 * DAY),
        ..Heir::default()
    };
    let wait = Heir {
        wait: Some(52_560),
        ..Heir::default()
    };
    for heirs in [vec![block, dated], vec![wait, block, dated]] {
        let (src, tgt) = (label(&[wait]), label(&heirs));
        let f = facts(ActionKind::MoveIn { slot: 1 }, &src, &tgt, 100, TODAY);
        let rows: Vec<(String, String)> = details(&f)
            .into_iter()
            .map(|r| (r.label, r.value))
            .collect();
        assert!(
            !rows.iter().any(|(_, v)| v.contains("1,123,225")),
            "{rows:?}"
        );
        assert_eq!(
            rows.last().unwrap(),
            &(
                "Your heirs can spend them".to_owned(),
                "now: Origin opened on 2026-06-19".to_owned()
            )
        );
    }
}

/// Refresh and Send: heir 1 can spend from their date after a short wait, long before the date of heir
/// 2. "Before that wait ends" and "from that date" would both be false.
#[test]
fn a_later_date_is_not_given_as_the_first_opening() {
    let src = [
        Heir {
            date: Some(TODAY + 136 * DAY),
            wait: Some(16_760),
            height: None,
        },
        Heir {
            date: Some(TODAY + 244 * DAY),
            ..Heir::default()
        },
    ];
    let b = refresh(&src, Kind::InsideLead, TODAY).unwrap();
    assert!(!b.body.unwrap().contains("whatever the wait"));
    assert!(matches!(b.ack, Ack::Tick(_)));
    let s = send(&src, Kind::InsideLead, TODAY);
    assert!(s.lines[1].starts_with("Heir spending conditions: @1 from 2027-05-10 and"));
    assert_eq!(s.ack, Ack::Sentence);
}

/// Send: the block of heir 1 is reached, so the change is theirs to spend at once. Heir 2's block and
/// wait hold nothing.
#[test]
fn a_reached_block_of_one_heir_asks_for_the_sentence() {
    let src = [
        Heir {
            height: Some(974_966),
            ..Heir::default()
        },
        Heir {
            height: Some(1_128_272),
            wait: Some(21_605),
            date: None,
        },
    ];
    let s = send(&src, Kind::Open, TODAY);
    assert_eq!(s.ack, Ack::Sentence, "{s:?}");
    assert!(s.lines[1].contains("opened to your heirs at"), "{s:?}");
}

/// Refresh's Before: the coins' wait has a year to run, and another heir's date comes in two months.
#[test]
fn the_picture_names_a_date_that_comes_before_the_wait_ends() {
    let src = [
        Heir {
            wait: Some(65_189),
            ..Heir::default()
        },
        Heir {
            date: Some(TODAY + 67 * DAY),
            ..Heir::default()
        },
    ];
    let p = shown(&src, 10_458, TODAY);
    assert_eq!(
        p.before_caption,
        "Opens in 54,732 blocks (342 to 419 days), or on 2027-03-02 if that comes first"
    );
}

/// 20,000 Refugiums before and after an action.
#[test]
fn random_actions_name_no_opening_later_than_the_first() {
    let mut rng = Rng(0x0136_2912_2026);
    let mut bad: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let (mut pictures, mut blocks) = (0, 0);
    for case in 0..20_000 {
        let now = TODAY + rng.below(DAY);
        let (src, tgt) = (heirs(&mut rng, false), heirs(&mut rng, true));
        let oldest = rng.pick(1, 66_000);
        let (ls, lt) = (label(&src), label(&tgt));
        let kind = kind(&src, now);
        let mut say = |what: String, text: &str| {
            bad.entry(what)
                .or_default()
                .push(format!("case {case}: {text}\n   {src:?}\n   {tgt:?}"));
        };
        for (action, after) in [(ActionKind::Refresh, &src), (ActionKind::Move, &tgt)] {
            let f = facts(action, &ls, &lt, oldest, now);
            for value in opening_rows(&f) {
                if let Some(w) = fault(&value, after, TIP + 1, now) {
                    say(format!("{action:?}, Details: {w}"), &value);
                }
            }
            let Some(p) = picture(&f) else { continue };
            pictures += 1;
            let born = TIP + 1 - oldest;
            if let Some(w) = fault(&p.before_caption, &src, born, now) {
                say(format!("{action:?}, Before: {w}"), &p.before_caption);
            }
            if first(&src, born, now) == 0 && p.before_caption != OPEN_NOW {
                say(format!("{action:?}, Before: not open"), &p.before_caption);
            }
            if let Some(w) = fault(&p.after_caption, after, TIP + 1, now) {
                say(format!("{action:?}, After: {w}"), &p.after_caption);
            }
        }
        // A coin confirmed in the next block: the refreshed coins, and a payment's change.
        let after = first(&src, TIP + 1, now);
        if kind != Kind::TakesDeposits {
            blocks += 1;
            if let Some(b) = refresh(&src, kind, now) {
                let text = format!("{:?} {:?}", b.heading, b.body);
                if let Some(w) = fault(&text, &src, TIP + 1, now) {
                    say(format!("Refresh's block: {w}"), &text);
                }
                if after == 0 && b.ack != Ack::Sentence {
                    say("Refresh's block: open, and only a tick".into(), &text);
                }
            } else if after < 180 * DAY && !src.iter().all(|h| h.date.is_some()) {
                // A date that every heir waits for asks for nothing by design/SPEC_screens_plan.md.
                say("Refresh's block: none".into(), "");
            }
            let s = send(&src, kind, now);
            let text = s.lines[1..].join(" ");
            if let Some(w) = fault(&text, &src, TIP + 1, now) {
                say(format!("Send's block: {w}"), &text);
            }
            if after == 0 && s.ack != Ack::Sentence {
                say("Send's block: open, and no sentence".into(), &text);
            }
            if text.contains(" opened to your heirs") && after > DAY {
                say("Send's block: says opened".into(), &text);
            }
        }
        // The wallet's page with three coins, each row by its own coin.
        let coins: Vec<Coin> = (0..3)
            .map(|i| {
                if i == 0 {
                    oldest
                } else {
                    rng.below(oldest + 1)
                }
            })
            .map(|confirmations| Coin {
                before: None,
                sats: 1_000,
                confirmations,
                block_time: (confirmations > 0).then(|| now - 600 * confirmations),
                change: false,
                from_me: None,
            })
            .collect();
        let page = wallet_screen(&WalletInput {
            descriptor: "",
            refuge: "Savings",
            e: 0,
            label: &ls,
            roles_known: true,
            coins: &coins,
            blocks: TIP,
            mediantime: now,
            kind: Some(kind),
            d: &FirstEpoch::Epoch(1),
            move_target: true,
            date_passed: src.iter().any(|h| h.date.is_some_and(|d| d < now)),
        });
        for row in page.activity.iter().filter(|a| !a.block.is_empty()) {
            let digits: String = row.block.chars().filter(char::is_ascii_digit).collect();
            let truth = first(&src, digits.parse().unwrap(), now);
            let open = row.opens == "open" || row.opens.ends_with(", reached");
            if open != (truth == 0) {
                say(format!("a coin's row: open is {}", truth == 0), &row.opens);
            }
            if !open && named(&row.opens, now).is_some_and(|n| n > truth + BLOCK) {
                say("a coin's row: a later opening".into(), &row.opens);
            }
        }
        // The lead tells of a deposit confirmed in the next block, by its block or its wait.
        let lead = page.deposits.join("\n");
        let wait = lead
            .split_once(" opens to your heirs ")
            .and_then(|(_, l)| l.split_once(" blocks ("))
            .and_then(|(n, _)| n.replace(',', "").parse::<u64>().ok())
            .map(|n| (n + 1) * 600);
        let said = named(&lead, now).into_iter().chain(wait).min();
        if after > 0 && said.is_some_and(|n| n > after + BLOCK) {
            say("the deposits' lead: a later opening".into(), &lead);
        }
    }
    eprintln!("pictures {pictures}, blocks {blocks}");
    assert!(pictures > 10_000 && blocks > 5_000);
    for (what, cases) in &bad {
        eprintln!("== {what}: {}", cases.len());
        for c in cases.iter().take(3) {
            eprintln!("  {c}");
        }
    }
    assert!(bad.is_empty());
}
