//! Who a wait is for, when somebody else can spend now: a wallet with a wait whose policy has more
//! than one path open at any time. Its screens list who can spend, and their sentences on the wait
//! name the path that has it. Every other wallet's sentences stay as they are.

use super::label::{Lock, Part, PartKind, Reading, read_label};
use super::texts;
use crate::balance::plain::{ANY_TIME, plain_paths};

/// A wallet with a wait that somebody else can spend from now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Others {
    reading: Reading,
    /// Each path's "who", in label order: the plain line's, or mr's key names where the plain rule
    /// cannot read the label.
    names: Vec<String>,
    /// Whether the names are the plain line's.
    plain: bool,
}

/// The one answer to "can anyone else spend now" for a wallet with a wait: `Some` when the policy
/// has a wait and more than one path open at any time. `None` also for a label that is not read.
pub fn others(label: &str, roles_known: bool) -> Option<Others> {
    let reading = read_label(label)?;
    if !(reading.is_wait && reading.others_open_now()) {
        return None;
    }
    // mr writes `row: <row>` into a variant's label; it is not a path.
    let paths: Vec<&str> = label
        .split("; ")
        .filter(|p| !p.starts_with("row: "))
        .collect();
    let read =
        plain_paths(&paths.join("; "), roles_known).filter(|p| p.len() == reading.parts.len());
    let plain = read.is_some();
    let names = match read {
        Some(p) => p.into_iter().map(|(who, _, _)| who).collect(),
        None => reading.parts.iter().map(|p| p.keys().to_owned()).collect(),
    };
    Some(Others {
        reading,
        names,
        plain,
    })
}

/// A path's "who" in the list "Who can spend, and from when" (board D4).
pub(crate) fn listed(who: &str) -> &str {
    match who {
        "Owner" => texts::WHO_YOU,
        "Heir" => texts::WHO_HEIRS,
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
    let mut out = text.replace("Your heirs", &start);
    // "Heir 2, 26,280 blocks": a comma keeps the name's number and the wait's apart.
    if who.ends_with(|c: char| c.is_ascii_digit()) {
        for digit in '0'..='9' {
            out = out.replace(&format!("your heirs {digit}"), &format!("{who}, {digit}"));
        }
    }
    out.replace("your heirs", who)
}

impl Others {
    /// Whether the page's list names every path (else it shows mr's label unfolded).
    pub fn listed(&self) -> bool {
        self.plain
    }

    /// One line per path open now, in the list's words: "Heir 1: any time".
    pub(crate) fn open_lines(&self) -> Vec<String> {
        self.reading
            .parts
            .iter()
            .zip(&self.names)
            .filter(|(p, _)| p.kind == PartKind::Open)
            .map(|(_, who)| format!("{}: {ANY_TIME}", listed(who)))
            .collect()
    }

    /// The paths `keep` holds for, by name: "A", "A and B" or "A, B and C".
    fn names(&self, keep: impl Fn(&Part) -> bool) -> String {
        let v: Vec<&str> = self
            .reading
            .parts
            .iter()
            .zip(&self.names)
            .filter(|(p, _)| p.kind != PartKind::Open && keep(p))
            .map(|(_, who)| who.as_str())
            .collect();
        join(&v)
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

    /// Who the epoch's calendar date is for.
    pub(crate) fn calendar(&self) -> String {
        self.names(|p| {
            p.kind == PartKind::Date
                && p.locks.iter().any(
                    |l| matches!(l, Lock::FromDate(d) if Some(d) == self.reading.calendar_date.as_ref()),
                )
        })
    }

    /// Everyone who has to wait, for a sentence on the wait and the dates together.
    pub(crate) fn later(&self) -> String {
        self.names(|_| true)
    }

    /// Who a coin confirmed at `h` opens to first; `reached` as in
    /// [`Reading::coin_open_height_reached`].
    pub(crate) fn first(&self, h: u64, reached: bool) -> String {
        let open = self.reading.coin_open_height_reached(h, reached);
        self.names(|p| open.is_some() && self.reading.part_open_height(p, h, reached) == open)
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
