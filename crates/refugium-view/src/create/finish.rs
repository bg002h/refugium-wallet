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
}

/// Every `--seat-check` value in `stdout` that `seatcheck::parse` accepts and whose set id is
/// `set_id`'s (full or its eight-digit prefix), each once, in the order printed.
pub fn seat_checks(stdout: &[String], set_id: &str) -> Vec<String> {
    const MARK: &str = "`--seat-check ";
    let set_id = set_id.to_ascii_lowercase();
    let mut out: Vec<String> = Vec::new();
    for line in stdout {
        let mut rest = line.as_str();
        while let Some((_, after)) = rest.split_once(MARK) {
            let value = after.split('`').next().unwrap_or(after);
            rest = &after[value.len()..];
            let Ok(arg) = seatcheck::parse(value) else {
                continue;
            };
            let ours = arg
                .set_id
                .as_deref()
                .is_some_and(|id| !id.is_empty() && set_id.starts_with(id));
            if ours && !out.iter().any(|o| o == value) {
                out.push(value.to_owned());
            }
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
        .spawn(move || mr_codec::api::record_plates(card, keys, crate::restore::session_network()))
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|_| "record_plates did not finish".to_owned())?
        .map_err(|f| format!("{}{}", crate::mr_panel::FAILURE_PREFIX, f.message))?;
    Ok(HeldInputs {
        card: src.card.clone(),
        digest: src.digest.clone(),
        plates,
        seat_checks: seat_checks(&src.stdout, &src.set_id),
    })
}
