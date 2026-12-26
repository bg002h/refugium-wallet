//! Create's finish (SPEC_screens_plan SP-4 item 3, architect D1b): what the button gives
//! Restore, all from the Mint that gave the Minted card. Makes no Core call.

use mr_codec::seatcheck;

use crate::restore::HeldInputs;

/// The Mint that gave the Minted card, as the finish reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinishSource {
    /// The card's strings.
    pub card: Vec<String>,
    /// The card's digest.
    pub digest: String,
    /// The card's set id.
    pub set_id: String,
    /// The `keys.keys` of that Mint's request (pinned when the Mint landed).
    pub keys: Vec<String>,
    /// That Mint's printed lines.
    pub stdout: Vec<String>,
    /// Walk-create F10: the approval's node tip when every seed was born in the sitting.
    pub born: Option<refugium_node::node::Tip>,
}

/// Turn the codec's printed extra-plate label (independent seed or root child)
/// into the same argument as its ordinary kit notes. The codec validates the
/// set, seat and check before either Create or Restore accepts the value.
pub(crate) fn extra_plate_check(line: &str) -> Option<String> {
    let (set, rest) = line
        .trim()
        .strip_prefix("extra plate, set ")?
        .split_once(", seat ")?;
    let (seat, rest) = rest.split_once(", seed ")?;
    let (_, check) = rest.split_once(", sc:")?;
    let (check, placement) = check.split_once(": keep away from ")?;
    if placement.is_empty() || placement.contains("sc:") || placement.contains("--seat-check") {
        return None;
    }
    Some(format!("{set}:{seat}=sc:{check}"))
}

/// Every `--seat-check` value in `stdout` that `seatcheck::parse` accepts and whose set id is
/// `set_id`'s (full or its eight-digit prefix), each once, in the order printed.
pub fn seat_checks(stdout: &[String], set_id: &str) -> Vec<String> {
    const MARK: &str = "`--seat-check ";
    let set_id = set_id.to_ascii_lowercase();
    let mut out: Vec<String> = Vec::new();
    let mut keep = |value: &str| {
        let Ok(arg) = seatcheck::parse(value) else {
            return;
        };
        if arg
            .set_id
            .as_deref()
            .is_some_and(|id| !id.is_empty() && set_id.starts_with(id))
            && !out.iter().any(|o| o == value)
        {
            out.push(value.to_owned());
        }
    };
    for line in stdout {
        if let Some(value) = extra_plate_check(line) {
            keep(&value);
        }
        let mut rest = line.as_str();
        while let Some((_, after)) = rest.split_once(MARK) {
            let value = after.split('`').next().unwrap_or(after);
            rest = &after[value.len()..];
            keep(value);
        }
    }
    out
}

/// The three inputs of text (1'): the card and its digest, the plates `api::record_plates`
/// makes of the Mint's keys, and the Mint's seat checks. `Err` is the refusal of
/// `record_plates` as mr's failure line, `mr: ` and its message (no input is given then); since
/// mnemonic-refugium 7ec17c9 that includes a record whose fingerprint no seat at its path
/// declares and a misbound `@i=` record.
pub fn held_inputs(src: &FinishSource) -> Result<HeldInputs, String> {
    let (card, keys) = (src.card.clone(), src.keys.clone());
    // `record_plates` reads the card with mr's own stack need (§4.1.1 "Calling convention").
    let plates = std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            mr_codec::api::record_plates(
                card,
                keys,
                crate::restore::session_network(),
                mr_codec::api::PlateUse::Cut,
            )
        })
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|_| "record_plates did not finish".to_owned())?
        .map_err(|f| format!("{}{}", crate::mr_panel::FAILURE_PREFIX, f.message))?;
    Ok(HeldInputs {
        card: src.card.clone(),
        digest: src.digest.clone(),
        plates,
        seat_checks: seat_checks(&src.stdout, &src.set_id),
        born: src.born,
    })
}

use super::CreateModel;
use super::texts::{READY_LINE, READY_TITLE};
use refugium_node::node::Node;

impl CreateModel {
    /// The screen says whether the finish's run stands at Watching (Restore step 6's state).
    pub fn set_run_watching(&mut self, watching: bool) {
        self.run_watching = watching;
    }

    /// The screen says whether Restore holds the finish's inputs (Create's finish block, with the
    /// wallet-file question's buttons, shows then; fold rw181 I-1).
    pub fn set_finish_holds(&mut self, holds: bool) {
        self.finish_holds = holds;
    }

    /// The open saved file's name, empty with none open (set by the screen before it draws);
    /// RF-G1 names it.
    pub fn set_open_file_name(&mut self, name: &str) {
        name.clone_into(&mut self.open_file);
    }

    /// Test seam for the finish rows (review s2 I-4): change what the finish reads from the
    /// card the import made, as a Mint that printed no seat checks (`drop_seat_checks`) or a card
    /// whose digest is wrong (`corrupt_digest`) would have. Nothing in the app calls it.
    #[doc(hidden)]
    pub fn knob_finish_source(&mut self, drop_seat_checks: bool, corrupt_digest: bool) {
        let Some(m) = self.minted.as_mut() else {
            return;
        };
        if drop_seat_checks {
            m.stdout
                .retain(|l| !l.contains("--seat-check") && !l.contains("sc:"));
        }
        if corrupt_digest {
            m.view.digest = "0000000000000000".to_owned();
        }
    }

    /// The ready note (T-CE-29 and T-CE-30), shown while the import has made the card and the
    /// finish's run is at Watching (spec 3.3.7: the finish gate is the import alone).
    pub fn ready_note(&self) -> Option<(&'static str, &'static str)> {
        (self.setup_done() && self.run_watching).then_some((READY_TITLE, READY_LINE))
    }

    /// Whether the finish's run starts by itself now: the setup is done and the finish's
    /// enabling conditions hold.
    pub fn finish_due(&self, node: &Node) -> bool {
        self.setup_done() && self.finish_gate(node).enabled
    }

    /// The setup is done once the import has made the card and the walk stands (spec 3.3.7).
    pub(super) fn setup_done(&self) -> bool {
        self.minted.is_some() && self.sitting.walk.is_some()
    }
}
