//! Compare the Receive sentence and its accessible label with the first heir
//! path for a deposit in the next block. Use the same ten-minute projection
//! for both readings. This checks words, not the pace of the real chain.
#![allow(clippy::unwrap_used)]
mod heir_dates;
use heir_dates::{At, DAY, Heir, Rng, earliest};
use refugium_view::epoch::Kind;
use refugium_view::wallet::{ChoiceInput, picker_row};

fn named(text: &str, at: At) -> Option<u64> {
    text.split(". ")
        .filter_map(|s| {
            let date = earliest(s, at);
            let wait = s.split_once(" after it arrives").and_then(|(head, _)| {
                // Ignore the estimate in parentheses after a block count.
                let head = head
                    .split(" or ")
                    .map(|part| part.split(" (").next().unwrap())
                    .collect::<Vec<_>>()
                    .join(" or ");
                let n = |unit: &str| -> Option<u64> {
                    let (part, _) = head.rsplit_once(unit)?;
                    part.split_whitespace()
                        .last()?
                        .replace(',', "")
                        .parse()
                        .ok()
                };
                [
                    n(" blocks").map(|b| (b + 1) * 600),
                    n(" day").map(|d| d * DAY),
                    n(" hour").map(|h| {
                        if head.contains("less than 1 hour") {
                            0
                        } else {
                            h * 3600
                        }
                    }),
                ]
                .into_iter()
                .flatten()
                .min()
            });
            let terms = date.into_iter().chain(wait);
            if s.contains("whichever comes later") {
                terms.max()
            } else {
                terms.min()
            }
        })
        .min()
}

#[test]
fn rc_first_heir_in_both_directions() {
    let mut rng = Rng(0x0033_8338);
    let mut fallback = 0;
    let at = At {
        blocks: 900000,
        mediantime: 20800 * DAY,
        confirmations: 0,
    };
    for i in 0..2048 {
        let height = rng.pick(890000, 960000);
        let day = rng.pick(20750, 21300) * DAY;
        let wait = rng.pick(100, 40000);
        let seconds = match i % 16 {
            0 | 2 | 4 | 6 => Some(rng.pick(1, 65536) * 512),
            8 => Some(rng.pick(1, 8) * 512),
            10 => Some(rng.pick(8, 169) * 512),
            12 | 14 => Some(rng.pick(1, 95) * 4 * DAY),
            _ => None,
        };
        let mut heirs = [
            Heir {
                height: Some(height),
                ..Default::default()
            },
            Heir {
                wait: Some(wait),
                ..Default::default()
            },
            Heir {
                date: Some(day),
                ..Default::default()
            },
        ];
        match (i / 2) % 4 {
            0 => heirs[0].wait = Some(wait + 2000),
            1 => heirs[2].wait = Some(wait + 2000),
            2 => heirs[1].date = Some(day + 10 * DAY),
            _ => {}
        }
        let mut label = heir_dates::label(&heirs);
        if let Some(s) = seconds {
            label = label.replace(&format!("+ {wait} blocks"), &format!("+ {s} seconds"));
        }
        let first = |seconds: Option<u64>| {
            heirs
                .iter()
                .enumerate()
                .map(|(j, h)| {
                    if let (1, Some(s)) = (j, seconds) {
                        Heir { wait: None, ..*h }.left(at).max(s)
                    } else {
                        h.left(at)
                    }
                })
                .min()
                .unwrap()
        };
        // A wait in seconds is shown in whole days or hours, rounded down.
        // Round that wait alone, before taking the maximum with its own
        // floor, then the minimum over paths. A different heir may win.
        let rounded = first(seconds.map(|s| {
            let unit = if s >= DAY { DAY } else { 3600 };
            s / unit * unit
        }));
        let exact = first(seconds);
        let kind = if height <= at.blocks || day < at.mediantime {
            Kind::Open
        } else if height < at.blocks + 25920 || day < at.mediantime + 180 * DAY {
            Kind::InsideLead
        } else if rng.below(2) == 0 {
            Kind::Later
        } else {
            Kind::TakesDeposits
        };
        let row = picker_row(&ChoiceInput {
            descriptor: "",
            k: 0,
            e: 0,
            refuge: "Savings",
            kind,
            suggested: kind == Kind::TakesDeposits,
            label: &label,
            roles_known: true,
            blocks: at.blocks,
            mediantime: at.mediantime,
            date_passed: day < at.mediantime,
        });
        if row.text.contains("Heir spending conditions:") {
            let paths = label
                .split("; ")
                .skip(2)
                .take(heirs.len())
                .collect::<Vec<_>>()
                .join(" or ");
            for text in [&row.text, &row.label] {
                assert!(
                    text.ends_with(&format!("Heir spending conditions: {paths}")),
                    "case {i} {label} => {text}"
                );
            }
            fallback += 1;
            continue;
        }
        for sentence in [&row.text, &row.label] {
            let said = named(sentence, at).or_else(|| sentence.contains("can spend").then_some(0));
            assert_eq!(
                said,
                Some(rounded),
                "case {i} first {exact} {kind:?} {label} => {sentence}"
            );
        }
    }
    assert_eq!(fallback, 922);
}
