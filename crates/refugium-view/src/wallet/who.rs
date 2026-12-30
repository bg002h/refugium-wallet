//! Who a wait is for, when somebody else can spend now: a wallet with a wait whose policy has more
//! than one path open at any time. Its screens list who can spend, and their sentences on the wait
//! name the path that has it. Every other wallet's sentences stay as they are.

use super::label::{Lock, Part, PartKind, Passed, Reading, read_label};
use super::texts;
use crate::balance::plain::{ANY_TIME, plain_paths, when_words};

/// A wallet with a wait that somebody else can spend from now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Others {
    reading: Reading,
    /// Each path as (who, when), in label order ([`path_rows`]).
    rows: Vec<(String, String)>,
}

/// Each path of `label` (read as `reading`) as (who, when), in label order: the plain line's words,
/// or mr's key names ("@1 + 1 of @2, @3") where the plain rule cannot read the label. mr's names
/// also stand where the first path is one key that has to wait while another path is open: the plain
/// rule calls the first path the owner's, and here that would give an heir's wait to the owner.
pub(crate) fn path_rows(
    label: &str,
    reading: &Reading,
    roles_known: bool,
) -> Vec<(String, String)> {
    // mr writes `row: <row>` into a variant's label; it is not a path.
    let paths: Vec<&str> = label
        .split("; ")
        .filter(|p| !p.starts_with("row: "))
        .collect();
    let owner_waits = |rows: &[(String, String, bool)]| {
        rows.first()
            .is_some_and(|(who, when, _)| who == "Owner" && when != ANY_TIME)
            && rows.iter().any(|(_, when, _)| when == ANY_TIME)
    };
    let plain = plain_paths(&paths.join("; "), roles_known)
        .filter(|rows| rows.len() == reading.parts.len() && !owner_waits(rows));
    let rows: Vec<(String, String)> = match plain {
        Some(rows) => rows.into_iter().map(|(who, when, _)| (who, when)).collect(),
        None => reading
            .parts
            .iter()
            .map(|p| {
                let when = p.when();
                let words = when_words(when).unwrap_or_else(|| when.to_owned());
                (p.keys().to_owned(), words)
            })
            .collect(),
    };
    // "1-of-3" is one path; each of its keys can use it alone.
    rows.into_iter()
        .zip(&reading.parts)
        .map(|((who, when), p)| {
            let alone = when == ANY_TIME && p.one_key_of_several();
            let when = if alone {
                texts::WHEN_EACH_KEY_ALONE.to_owned()
            } else {
                when
            };
            (who, when)
        })
        .collect()
}

/// The one answer to "can anyone else spend now" for a wallet with a wait: `Some` when the policy
/// has a wait and more than one path open at any time. `None` also for a label that is not read.
pub fn others(label: &str, roles_known: bool) -> Option<Others> {
    let reading = read_label(label)?;
    if !(reading.is_wait && reading.others_open_now()) {
        return None;
    }
    let rows = path_rows(label, &reading, roles_known);
    Some(Others { reading, rows })
}

/// A path's "who" in the list "Who can spend, and from when" (board D4).
pub(crate) fn listed(who: &str) -> &str {
    match who {
        "Owner" => texts::WHO_YOU,
        "Heir" => texts::WHO_HEIRS,
        other => other,
    }
}

/// A path's "who" inside a sentence: "your heirs and 2-of-2", never "Heir and 2-of-2".
pub(crate) fn in_sentence(who: &str) -> &str {
    match who {
        "Owner" => "you",
        "Heir" => "your heirs",
        other => other,
    }
}

/// `text`, one of the wallet's sentences on "your heirs", with `who` in their place; as it is when
/// `who` is empty.
pub(crate) fn named(text: &str, who: &str) -> String {
    let who = match who {
        "" | "Heir" => return text.to_owned(),
        "Owner" => "you",
        other => other,
    };
    let mut start: String = who.to_owned();
    if let Some(first) = start.get(..1).map(str::to_uppercase) {
        start.replace_range(..1, &first);
    }
    // One pass each, so that a name with "your heirs" in it is not replaced again.
    let mut pieces = text.split("your heirs");
    let mut out = pieces.next().unwrap_or_default().to_owned();
    for piece in pieces {
        out.push_str(who);
        // "Heir 2, 26,280 blocks": a comma keeps the name's number and the wait's apart.
        let number = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
        if number(who.chars().last())
            && number(piece.strip_prefix(' ').and_then(|p| p.chars().next()))
        {
            out.push(',');
        }
        out.push_str(piece);
    }
    if text.contains("Your heirs") {
        out = out.replace("Your heirs", &start);
    }
    out
}

impl Others {
    /// One line per path open now, in the list's words: "Heir 1: any time".
    pub(crate) fn open_lines(&self) -> Vec<String> {
        self.reading
            .parts
            .iter()
            .zip(&self.rows)
            .filter(|(p, _)| p.kind == PartKind::Open)
            .map(|(_, (who, when))| format!("{}: {when}", listed(who)))
            .collect()
    }

    /// The paths `keep` holds for, by name: "A", "A and B" or "A, B and C".
    fn names(&self, keep: impl Fn(&Part) -> bool) -> String {
        let v: Vec<&str> = self
            .reading
            .parts
            .iter()
            .zip(&self.rows)
            .filter(|(p, _)| p.kind != PartKind::Open && keep(p))
            .map(|(_, (who, _))| who.as_str())
            .collect();
        match v.as_slice() {
            // `named` keeps the sentence's own "your heirs" for a lone "Heir".
            [one] => (*one).to_owned(),
            v => join(&v.iter().map(|who| in_sentence(who)).collect::<Vec<_>>()),
        }
    }

    /// Who the wallet's wait (`<WAIT>`, the shortest) is for.
    pub(crate) fn wait(&self) -> String {
        let shortest = |secs: bool| {
            self.reading
                .parts
                .iter()
                .flat_map(|p| &p.locks)
                .filter_map(|l| match l {
                    Lock::Wait { n, seconds } if *seconds == secs => Some(*n),
                    _ => None,
                })
                .min()
        };
        let (blocks, seconds) = (shortest(false), shortest(true));
        self.names(|p| {
            p.locks.iter().any(|l| {
                matches!(l, Lock::Wait { n, seconds: s }
                    if Some(*n) == if *s { seconds } else { blocks })
            })
        })
    }

    /// Who the epoch's height is for.
    pub(crate) fn height(&self) -> String {
        self.names(|p| {
            p.kind == PartKind::Date
                && p.locks.iter().any(
                    |l| matches!(l, Lock::FromHeight(h) if Some(*h) == self.reading.epoch_date),
                )
        })
    }

    /// Who the calendar date `date` is for: the heirs who wait for nothing else, else those whose
    /// own wait has it.
    pub(crate) fn calendar(&self, date: &str) -> String {
        let has = |p: &Part| {
            p.locks
                .iter()
                .any(|l| matches!(l, Lock::FromDate(d) if d == date))
        };
        let alone = |p: &Part| p.kind == PartKind::Date && has(p);
        if self.reading.parts.iter().any(alone) {
            self.names(alone)
        } else {
            self.names(has)
        }
    }

    /// Everyone who has to wait, for a sentence on the wait and the dates together.
    pub(crate) fn later(&self) -> String {
        self.names(|_| true)
    }

    /// The paths at these places of the label, by name.
    pub(crate) fn at_parts(&self, places: &[usize]) -> String {
        let parts = &self.reading.parts;
        self.names(|p| {
            places
                .iter()
                .any(|i| parts.get(*i).is_some_and(|q| std::ptr::eq(p, q)))
        })
    }

    /// Who a coin confirmed at `h` opens to first; `passed` as in
    /// [`Reading::coin_open_height_reached`].
    pub(crate) fn first(&self, h: u64, passed: Passed<'_>) -> String {
        let open = self.reading.coin_open_height_reached(h, passed);
        self.names(|p| open.is_some() && self.reading.part_open_height(p, h, passed) == open)
    }
}

/// "A", "A and B" or "A, B and C".
pub(crate) fn join(v: &[&str]) -> String {
    match v {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}
