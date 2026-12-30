//! An on-screen readback compares keyboard events with the selected recipient's
//! public inventory. Only positions in the expected strings survive between keys.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

struct Record {
    label: String,
    value: String,
    encoded: bool,
    matched: bool,
}

#[derive(Default)]
pub(super) struct Checklist {
    records: Vec<Record>,
    // (record index, next byte position). The input itself is never buffered.
    candidates: Vec<(usize, usize)>,
    started: bool,
    // Letter cases seen on this line; no byte of the input is kept.
    upper_seen: bool,
    lower_seen: bool,
}

const MIXED_CASE: &str = "This record mixes capital and small letters, and Restore refuses it. A record must be all capitals or all small letters, on the copy and in the scan.";

impl Checklist {
    pub fn new<'a>(rows: impl Iterator<Item = (&'a str, &'a str)>) -> Self {
        let mut seen = BTreeSet::new();
        let mut result = Self::default();
        for (label, value) in rows {
            let value = value.trim();
            let encoded = value.get(..3).is_some_and(|first| {
                ["mr1", "mk1", "md1"]
                    .iter()
                    .any(|prefix| first.eq_ignore_ascii_case(prefix))
            });
            let value = if encoded {
                value
                    .bytes()
                    .filter(|b| !b.is_ascii_whitespace())
                    .map(|b| char::from(b.to_ascii_lowercase()))
                    .collect()
            } else {
                value.to_owned()
            };
            if !value.is_empty() && seen.insert(value.clone()) {
                result.records.push(Record {
                    label: label.to_owned(),
                    value,
                    encoded,
                    matched: false,
                });
            }
        }
        result
    }

    pub fn count(&self) -> usize {
        self.records.len()
    }

    pub fn remaining(&self) -> impl Iterator<Item = &str> {
        self.records
            .iter()
            .filter(|r| !r.matched)
            .map(|r| r.label.as_str())
    }

    pub fn reject_line(&mut self) {
        self.started = true;
        self.candidates.clear();
    }

    pub fn reset_line(&mut self) {
        self.candidates.clear();
        self.started = false;
    }

    pub fn push(&mut self, b: u8) {
        if !self.started {
            self.started = true;
            self.upper_seen = false;
            self.lower_seen = false;
            self.candidates
                .extend((0..self.records.len()).map(|i| (i, 0)));
            // Handheld scanners may supply the original bare digest or seat
            // check as well as the labelled form exported by this wallet.
            for (i, r) in self.records.iter().enumerate() {
                for prefix in ["card digest: ", "--seat-check "] {
                    if r.value.starts_with(prefix) {
                        self.candidates.push((i, prefix.len()));
                    }
                }
            }
        }
        self.upper_seen |= b.is_ascii_uppercase();
        self.lower_seen |= b.is_ascii_lowercase();
        self.candidates.retain_mut(|(i, pos)| {
            let record = &self.records[*i];
            if record.encoded && b == b' ' {
                return true;
            }
            let actual = if record.encoded {
                b.to_ascii_lowercase()
            } else {
                b
            };
            if record.value.as_bytes().get(*pos) == Some(&actual) {
                *pos += 1;
                true
            } else {
                false
            }
        });
    }

    // None for a second scanner terminator. Keep the preceding outcome visible.
    pub fn finish(&mut self) -> Option<(bool, String)> {
        if !self.started {
            return None;
        }
        self.started = false;
        let mut complete = self
            .candidates
            .drain(..)
            .filter(|(i, p)| *p == self.records[*i].value.len());
        let Some((i, _)) = complete.next() else {
            return Some((
                false,
                "No match. Check the wallet and scan the complete public record again.".into(),
            ));
        };
        if complete.any(|(other, _)| other != i) {
            return Some((
                false,
                "This bare value fits multiple records. Scan the labelled record to identify it."
                    .into(),
            ));
        }
        if self.records[i].encoded && self.upper_seen && self.lower_seen {
            return Some((false, MIXED_CASE.into()));
        }
        let record = &mut self.records[i];
        let previous = std::mem::replace(&mut record.matched, true);
        let outcome = if previous {
            "Already scanned"
        } else {
            "Matched"
        };
        Some((true, format!("{outcome} · {}", record.label)))
    }
}

#[cfg(test)]
mod tests {
    use super::Checklist;

    fn read(check: &mut Checklist, text: &str) -> Option<(bool, String)> {
        text.bytes().for_each(|b| check.push(b));
        check.finish()
    }

    #[test]
    fn bare_readback_requires_a_unique_record() {
        let mut check = Checklist::new(
            [
                ("First", "card digest: 0123456789abcdef"),
                ("Second", "--seat-check 0123456789abcdef"),
            ]
            .into_iter(),
        );
        let result = read(&mut check, "0123456789abcdef");
        assert_eq!(
            result,
            Some((
                false,
                "This bare value fits multiple records. Scan the labelled record to identify it."
                    .into()
            ))
        );
        assert_eq!(check.remaining().count(), 2);
        assert!(read(&mut check, "card digest: 0123456789abcdef").is_some_and(|(ok, _)| ok));
        assert_eq!(check.remaining().count(), 1);
    }

    #[test]
    fn saved_records_are_expectations_and_duplicates_do_not_increment() {
        let mut check = Checklist::new(
            [
                ("Key part 1", "mk1abc"),
                ("Key part 2", "mk1def"),
                ("Another copy", "MK1 ABC"),
            ]
            .into_iter(),
        );
        assert_eq!(check.count(), 2);
        assert_eq!(check.remaining().count(), 2);
        assert_eq!(
            read(&mut check, "MK1 DEF"),
            Some((true, "Matched · Key part 2".into()))
        );
        assert_eq!(check.finish(), None);
        assert_eq!(
            read(&mut check, "mk1def"),
            Some((true, "Already scanned · Key part 2".into()))
        );
        assert_eq!(check.remaining().collect::<Vec<_>>(), ["Key part 1"]);
        assert!(matches!(read(&mut check, "mk1ab"), Some((false, _))));
        assert!(matches!(read(&mut check, "mr1card"), Some((false, _))));
        assert_eq!(check.remaining().count(), 1);
        // Losing focus mid-scan cannot splice one entry onto another.
        check.push(b'm');
        check.reset_line();
        assert!(matches!(read(&mut check, "k1abc"), Some((false, _))));
        check.reject_line();
        assert!(matches!(read(&mut check, "mk1abc"), Some((false, _))));
        assert_eq!(check.remaining().count(), 1);
    }

    #[test]
    fn readback_accepts_minted_check_with_or_without_its_option() {
        let mut check = Checklist::new(
            [
                ("Seat 2", "--seat-check 01234567:@2=sc:abcd"),
                ("Card digest", "card digest: 0000000000000001"),
                ("Seat key", "seat key: xpubAbC"),
            ]
            .into_iter(),
        );
        assert!(matches!(
            read(&mut check, "01234567:@2=sc:abcd"),
            Some((true, _))
        ));
        assert!(matches!(
            read(&mut check, "0000000000000001"),
            Some((true, _))
        ));
        assert!(matches!(
            read(&mut check, "seat key: xpubabc"),
            Some((false, _))
        ));
        assert!(matches!(
            read(&mut check, "seat key: xpubAbC"),
            Some((true, _))
        ));
        assert_eq!(check.remaining().count(), 0);
    }

    const MIXED_CASE_TEXT: &str = "This record mixes capital and small letters, and Restore refuses it. A record must be all capitals or all small letters, on the copy and in the scan.";

    fn alternate(s: &str) -> String {
        s.chars()
            .enumerate()
            .map(|(i, c)| {
                if i % 2 == 0 {
                    c.to_ascii_uppercase()
                } else {
                    c
                }
            })
            .collect()
    }

    /// cx1205 rwb-4: Restore refuses a mixed-case mr1 (restore/scan.rs:74), so the
    /// physical readback must not mark it matched.
    #[test]
    fn cx1205_rwb4_mixed_case_mr1_not_matched() {
        const MR1: &str =
            "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
        let mixed = alternate(MR1);
        assert!(
            mr_codec::codex32::unwrap(MR1).is_ok(),
            "control: the card is valid"
        );
        assert!(
            mr_codec::codex32::unwrap(&mixed).is_err(),
            "Restore refuses mixed case"
        );
        let mut check = Checklist::new([("Card", MR1)].into_iter());
        assert_eq!(
            read(&mut check, &mixed),
            Some((false, MIXED_CASE_TEXT.into()))
        );
        assert_eq!(check.remaining().count(), 1);
        for ok in [MR1.to_ascii_uppercase(), MR1.to_owned()] {
            let mut c = Checklist::new([("Card", MR1)].into_iter());
            assert_eq!(
                read(&mut c, &ok),
                Some((true, "Matched · Card".into())),
                "{ok}"
            );
        }
    }

    /// cx1205 rwb-4: the same for an mk1 key part (Restore's decode_string refuses mixed case).
    #[test]
    fn cx1205_rwb4_mixed_case_mk1_not_matched() {
        const MK1: &str = "mk1pppf4dpqpcq42f5mzjdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7rpmzutcucy57627";
        let mut check = Checklist::new([("Key", MK1)].into_iter());
        assert_eq!(
            read(&mut check, &alternate(MK1)),
            Some((false, MIXED_CASE_TEXT.into()))
        );
        assert_eq!(
            read(&mut check, &format!("Mk1 {}", &MK1[3..])),
            Some((false, MIXED_CASE_TEXT.into()))
        );
        assert_eq!(check.remaining().count(), 1);
        assert_eq!(
            read(&mut check, &MK1.to_ascii_uppercase()),
            Some((true, "Matched · Key".into()))
        );
    }
}
