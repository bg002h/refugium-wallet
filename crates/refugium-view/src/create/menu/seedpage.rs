//! Build my own's step 4 page text (S5-1, S5-2): the intro, the four section
//! headings and the order explanation.

use super::derive::{Seats, is_sorted, seat_name};
use super::people::People;
use super::plane::Plane;

/// The text under step 4's title (S5-1).
pub const INTRO: &str = "Here you make every seed this card needs, on this computer, and bring each seat's public key back to this page. Refugium shows the commands; it never sees a seed's words.";

/// The four section headings, in order (S5-1).
pub const HEADINGS: [&str; 4] = [
    "Letters and key order",
    "Your seeds",
    "Make each seed",
    "Each seat's key",
];

/// The explanation's three paragraphs (S5-2).
pub const PARAGRAPHS: [&str; 3] = [
    "Each seed has a letter, A to P. The letter is the block of 128 words in the English word list that the seed's first word falls in: B is the block from avoid to cable. You make each seed below so that its first word falls in its letter's block. The letter is engraved next to the seed's plate, so people can tell the plates apart.",
    "Each refuge's script lists its keys in a fixed order: @0, @1, @2 and so on, one place for each seat. The card records which seed fills each place (its seat map), so no one has to remember the order. Keep the card: rebuilding a refuge needs the card as well as the seeds.",
    "Whether the order changes a refuge's addresses depends on the refuge:",
];

/// The explanation's closing paragraph (S5-2).
pub const CLOSING: &str = "In this version every seed is made on its own. Growing an heir's seed from yours, as a second backup, comes in a later version.";

/// The explanation (S5-2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Explanation {
    /// The three paragraphs.
    pub paragraphs: [&'static str; 3],
    /// One line per refuge that has a path, in plane order.
    pub refuges: Vec<String>,
    /// The closing paragraph.
    pub closing: &'static str,
}

/// Step 4's page parts (S5-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step4Page {
    /// The text under the step's title.
    pub intro: &'static str,
    /// The four section headings, in order.
    pub headings: [&'static str; 4],
    /// The explanation under the first heading.
    pub explanation: Explanation,
}

/// The explanation's per-refuge lines (S5-2's table).
pub fn refuge_lines(people: &People, plane: &Plane, st: &Seats, now: u64) -> Vec<String> {
    let mut out = Vec::new();
    let mut first = 0;
    for r in plane.ordered() {
        let n = r.paths.len();
        if n > 0 {
            let name = plane.name(r.id);
            let mut used: Vec<usize> = st.paths[first..first + n].concat();
            used.sort_unstable();
            used.dedup();
            let sorted =
                matches!(r.paths.as_slice(), [p] if is_sorted(p, st.paths[first].len(), 0, now));
            out.push(if used.len() == 1 {
                format!("{name}: one key, so there is no key order.")
            } else if sorted {
                format!("{name}: its keys are sorted, so their order does not change its addresses. Rebuilding it still needs every one of its keys and the card.")
            } else {
                let list: Vec<String> = used
                    .iter()
                    .map(|&i| format!("@{i} {}", seat_name(people, plane, st, i)))
                    .collect();
                format!(
                    "{name}: key order matters. Swapping the seeds of two of its seats would give other addresses. Its order: {}",
                    list.join(", ")
                )
            });
        }
        first += n;
    }
    out
}

/// One piece of a seed's make section: a text, or a command line with its Copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A text (body role).
    Text(String),
    /// A command line (monospace) with its Copy button.
    Command(Command),
}

/// A command line and the spoken label of its Copy button (S5-E9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    /// The line, as drawn and as copied.
    pub text: String,
    /// The Copy button's spoken label.
    pub spoken: String,
}

/// One seed's subsection of "Make each seed" (S5-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MakeSeed {
    /// "<seed title> (letter <L>)".
    pub heading: String,
    /// The subsection's texts and commands, in order.
    pub pieces: Vec<Piece>,
}

/// The "Make each seed" section (S5-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MakeSection {
    /// The lead text, once.
    pub lead: &'static str,
    /// The program text, version command and "not found" text, once.
    pub program: Vec<Piece>,
    /// One subsection per seed, in seed order.
    pub seeds: Vec<MakeSeed>,
}

/// A seed block's "Show letter <L>'s 128 words" disclosure (S5-5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeedWords {
    /// "Show letter <L>'s 128 words".
    pub title: String,
    /// The text shown first when open.
    pub flip: &'static str,
    /// The 128 lines "<7-bit number> <word>".
    pub lines: Vec<String>,
}
