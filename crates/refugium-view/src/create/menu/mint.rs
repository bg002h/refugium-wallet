//! Step 5 of Build my own: Check and mint (spec S4-9).

use crate::create::warnings::{self, WarningLine};
use crate::mr_panel::Panel;

/// The warning lines a Build my own Mint shows above the fold: mr's, verbatim
/// (Warning C and the closing S4-9 paragraph).
pub fn warnings(panel: &Panel) -> Vec<WarningLine> {
    warnings::warning_lines(panel)
}

/// One refuge's block of mr's kit notes, as mr prints it (rows S4-M01, S4-M02).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MrBlock {
    /// The refuge's index in mr's output.
    pub index: usize,
    /// `refuge <k> "<name>" (shape <n>, id <id>): <m> spending paths`.
    pub header: String,
    /// Its `spending path <n>:` lines.
    pub paths: Vec<String>,
    /// Its `epoch move:` line, when mr prints one.
    pub epoch: Option<String>,
}

/// The first block of each refuge in `panel`, in mr's order, lines trimmed.
pub fn mr_blocks(panel: &Panel) -> Vec<MrBlock> {
    let mut out: Vec<MrBlock> = Vec::new();
    let mut open: Option<usize> = None;
    for line in panel.lines() {
        let t = line.text.trim();
        let header = t.strip_prefix("refuge ").and_then(|r| {
            let (k, rest) = r.split_once(' ')?;
            let k: usize = k.parse().ok()?;
            (rest.starts_with('"') && rest.contains("\" (shape ")).then_some(k)
        });
        if let Some(k) = header {
            open = if out.iter().any(|b| b.index == k) {
                None
            } else {
                out.push(MrBlock {
                    index: k,
                    header: t.to_owned(),
                    ..MrBlock::default()
                });
                Some(out.len() - 1)
            };
        } else if let Some(i) = open {
            if t.starts_with("spending path ") {
                out[i].paths.push(t.to_owned());
            } else if t.starts_with("epoch move:") {
                out[i].epoch = Some(t.to_owned());
                open = None;
            } else {
                open = None;
            }
        }
    }
    out
}

/// W84's sentence (S4-9 Minted item 3.4); `epoch` whether mr printed an epoch
/// move line for the refuge.
pub fn w84(name: &str, refuge: &str, epoch: bool) -> String {
    let tail = if epoch {
        refugium_words::create::IN_TIME_MRS_EPOCH_MOVE_LINE
    } else {
        refugium_words::create::BEFORE_THAT_PATH_OPENS
    };
    refugium_words::create::can_spend_from_alone_once_their(name, refuge, tail)
}

/// Row 1's lead (S4-9): a record at another seat's path; step 4 shows the path.
pub const LEAD_WRONG_PATH: &str = refugium_words::create::THE_SEATS_OF_EVERY_CLAUSE_THAT;
/// Row 2's lead (S4-9): one seed's records under two letters.
pub const LEAD_ONE_SEED_TWO_LETTERS: &str = refugium_words::create::THE_KEY_RECORDS_FOR_SEAT_A;
/// Row 3's lead (S4-9): two seeds under one letter.
pub const LEAD_TWO_SEEDS_ONE_LETTER: &str = refugium_words::create::SEAT_A_AND_SEAT_B_ARE;

/// Item 4 of "What Mint makes" (S4-9).
pub const SUMMARY_KITS: &str = refugium_words::create::MINT_MAKES_ONE_REFUGIUM_MR1_AND;
