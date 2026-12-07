//! Build my own's step 4 page text (S5-1, S5-2): the intro, the four section
//! headings and the order explanation.

use super::derive::{Seats, is_sorted, seat_name};
use super::people::People;
use super::plane::Plane;

/// The text under step 4's title: W2-P-01 (W2-1, in place of S5-1's Q3).
pub const INTRO: &str = crate::create::texts::W2_P_01;

/// Step 4's section headings (W2-1; S5-1's "Letters and key order", "Your seeds",
/// "Make each seed" and "Each seat's key", and W2's three new ones).
pub mod heading {
    /// Section 1.
    pub const LETTERS: &str = "Letters and key order";
    /// Section 2.
    pub const SEEDS: &str = "Your seeds";
    /// S5-6's section, shown only with a record seed.
    pub const MAKE: &str = "Make each seed";
    /// Section 3, shown when a seed is grown.
    pub const ROOT: &str = "The root";
    /// Section 4, shown when a person can have a phone wallet (§W2-12).
    pub const PHONE: &str = "Phone wallet";
    /// Section 5, shown with a sitting seed.
    pub const PLATES: &str = "Plates";
    /// Section 6, shown with a sitting seed.
    pub const SITTING: &str = "The sitting";
    /// The last section.
    pub const KEYS: &str = "Each seat's key";
}

/// The explanation's three paragraphs (S5-2).
pub const PARAGRAPHS: [&str; 3] = [
    "Each seed has a letter, A to P. The letter is the block of 128 words in the English word list that the seed's first word falls in: B is the block from avoid to cable. You make each seed below so that its first word falls in its letter's block. The letter is engraved next to the seed's plate, so people can tell the plates apart.",
    "Each refuge's script lists its keys in a fixed order: @0, @1, @2 and so on, one place for each seat. The Refugium plate records which seed fills each place (its seat map), so no one has to remember the order. Keep the Refugium plate: rebuilding a refuge needs the Refugium plate as well as the seeds.",
    "Whether the order changes a refuge's addresses depends on the refuge:",
];

/// The explanation's closing paragraph: W2-P-02 (W2-1, in place of S5-2's Q1).
pub const CLOSING: &str = crate::create::texts::W2_P_02;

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
    /// The section headings shown now, in order (W2-1).
    pub headings: Vec<&'static str>,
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
                format!("{name}: its keys are sorted, so their order does not change its addresses. Rebuilding it still needs every one of its keys and the Refugium plate.")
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

/// A seed block's backup label and first-word reference (S5-5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeedWords {
    /// The holder and the selected backup label.
    pub title: String,
    /// The text shown first when open.
    pub flip: &'static str,
    /// The 128 lines "<7-bit number> <word>".
    pub lines: Vec<String>,
}

/// S5 text `LEAD`.
pub const LEAD: &str = "Run these commands in a terminal on this computer, in a folder kept for this Refugium's seeds. Each seed's words go into its own file, named by its letter (seed-B.txt for letter B), typed into the terminal, never on a command line.";

/// S5 text `PROGRAM`.
pub const PROGRAM: &str = "These commands use the `mnemonic` program, version 0.106.0 or later. Check it first; this prints `mnemonic` and its version:";

/// S5 text `NOT_FOUND`.
pub const NOT_FOUND: &str = "If the terminal says `mnemonic` is not found, or the version is older, install it from mnemonic-toolkit (github.com/bg002h/mnemonic-toolkit, the Install section of its README; `--only mnemonic` installs this program alone), then check again. A command that says `mnemonic` is not found has not read your seed's file: your words are not wrong.";

/// S5 text `FLIP`.
pub const FLIP: &str = "Flip a coin 7 times. Heads is 1, tails is 0, and the first flip is the leftmost digit. The 7 digits are the number of your first word in this list.";

/// S5 text `S1`.
pub const S1: &str = "Choose word 1 with 7 coin flips from letter <L>'s 128 words (Your seeds, above). Make words 2 to 23 at random: 22 Entropia pill draws (toss each pill and take the word facing up), or dice or coins as the manual's \"Making a lettered seed\" page shows. Never choose them yourself. Then type word 1 and words 2 to 23 into the seed's file: run this command, type the 23 words, press Enter, then Ctrl-D:";

/// S5 text `S2A`.
pub const S2A: &str = "List the 8 words that can end it:";

/// S5 text `S2B`.
pub const S2B: &str = "It prints two warnings first; the 8 words follow. If it prints an error and no words, a word in the file is misspelled or missing (mnemonic counts positions from 0: position 0 is word 1): run the first command again and type the 23 words again. If it lists more than 8 words, the file holds fewer than 23: run the first command again and type all 23 words.";

/// S5 text `S2C`.
pub const S2C: &str = "Flip a coin 3 times (heads 1, tails 0, first flip leftmost). The number, 0 to 7, picks your last word: 0 is the first word listed, 7 the last. Add it to the file: run this command, type that one word, press Enter, then Ctrl-D:";

/// S5 text `S3A`.
pub const S3A: &str = "Check that the file holds 24 words; this prints 24:";

/// S5 text `S3B`.
pub const S3B: &str = "If it prints any other number, the file is wrong: go back to the first command, type the 23 words again, and repeat the steps after it.";

/// S5 text `S4`.
pub const S4: &str = "Write the 24 words on paper for the plate, in order. The key for each of this seed's seats is made in Each seat's key, below.";

/// S5 text `SIGNER`.
pub const SIGNER: &str = "Use a signer that can load this wallet's descriptor. For a Coldcard, that means EDGE firmware (6.6.1X or later on a Mk4 or Mk5, 6.6.1QX or later on a Q).";

/// S5 text `RLEAD`.
pub const RLEAD: &str = "Make this seat's key record from its seed's file, then paste the line it prints into the field above:";

/// S5 text `RREM`.
pub const RREM: &str = "If it prints nothing, or an error and no record, the file does not hold 24 words or its words are wrong: check them against your paper; to type them again, run `umask 077; cat > seed-<L>.txt`, type the 24 words, press Enter, then Ctrl-D.";

/// The words of letter `letter`'s block, each as "<7-bit number> <word>"
/// (S5-5): the number is the word's index in the block, in binary.
pub fn words_lines(letter: char) -> Vec<String> {
    let l = (letter as u8).wrapping_sub(b'A') as usize & 0x0f;
    let (first, _) = mr_codec::seeds::block_bounds(l as u8);
    let all = mr_codec::seeds::SeedLanguage::English.words();
    let start = all.iter().position(|w| *w == first).unwrap_or(l * 128);
    (0..128)
        .map(|i| format!("{i:07b} {}", all[start + i]))
        .collect()
}

fn command(text: &str, spoken: &str, l: char) -> Piece {
    let f = |t: &str| t.replace("<L>", &l.to_string());
    Piece::Command(Command {
        text: f(text),
        spoken: f(spoken),
    })
}

/// The program text, version command and "not found" text (S5-6), once.
pub fn program() -> Vec<Piece> {
    vec![
        Piece::Text(PROGRAM.to_owned()),
        Piece::Command(Command {
            text: "mnemonic --version".to_owned(),
            spoken: "Copy the command that checks mnemonic's version".to_owned(),
        }),
        Piece::Text(NOT_FOUND.to_owned()),
    ]
}

/// One seed's texts and commands (S5-6) for letter `l`.
pub fn seed_pieces(l: char) -> Vec<Piece> {
    let t = |s: &str| Piece::Text(s.replace("<L>", &l.to_string()));
    vec![
        t(S1),
        command(
            "umask 077; cat > seed-<L>.txt",
            "Copy the command that makes seed-<L>.txt",
            l,
        ),
        t(S2A),
        command(
            "mnemonic final-word --from phrase=- < seed-<L>.txt",
            "Copy the command that lists the words that can end seed-<L>.txt",
            l,
        ),
        t(S2B),
        t(S2C),
        command(
            "cat >> seed-<L>.txt",
            "Copy the command that adds the last word to seed-<L>.txt",
            l,
        ),
        t(S3A),
        command(
            "wc -w < seed-<L>.txt",
            "Copy the command that counts the words in seed-<L>.txt",
            l,
        ),
        t(S3B),
        t(S4),
    ]
}
