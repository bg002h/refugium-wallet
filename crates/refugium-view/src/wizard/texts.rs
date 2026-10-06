//! The wizard's fixed texts.
//!
//! [`SPEC`] holds every text the wizard shows verbatim from the UI spec, each
//! with its section; a test (`tests/wizard_texts.rs`) checks each one against
//! `design/SPEC_ui_refugium_wallet.md` with whitespace folded. Placeholders in
//! angle brackets (`<date>`, `<L>`) are the spec's own; [`fill`] replaces them.
//!
//! The few texts the spec fixes in substance but not in words are kept apart, in
//! [`COMPOSED`], marked for the UI owner (plan U0), like the shell's
//! `LINUX_DIAGNOSTIC_POINTER`.

/// UI §8 step 2: the hot-seat confirmation.
pub const HOT_SEAT_CONFIRM: &str = "This seat's seed lives in Refugium on this online computer. Whoever steals it can spend these coins by this path from <date>";
/// UI §8 step 2.
pub const LETTERS_FREE: &str = "letters free: N of 16";
/// UI §8 step 5: an ms1 plate made in the creator's sitting.
pub const ENGRAVED_IN_SITTING: &str = "engraved in the seed sitting";
/// UI §8 step 5: an ms1 plate made by its holder.
pub const ENGRAVED_BY: &str = "engraved by <holder>";
/// UI §8 step 5: the hint beside "Kept at".
pub const KEPT_AT_HINT: &str = "use a code only you understand, not a list of ordinary words";
/// UI §8 step 6: the first ending tick.
pub const TICK_WIPED: &str = "wipe payload written; SeedHammer unplugged and in your custody";
/// UI §8 step 6: the second ending tick.
pub const TICK_OVERWRITE_FAILED: &str = "overwrite failed; the SeedHammer is kept at least as carefully as an ms1 plate, never where one is kept";
/// UI §8 step 6, the BOOTSEL row's next action.
pub const BOOTSEL_NOT_SEEN: &str =
    "Check the button route and cable; if it keeps failing, use another provisioned SeedHammer";
/// UI §8 step 6: what an interrupted engraving means (also UI §10.3's pointer).
pub const SPOILED_PLATE: &str = "the plate is spoiled, as the resume rule treats an interrupted engraving: destroy it and engrave it again";
/// UI §8 step 7: one failure's mapping.
pub const REENGRAVE: &str = "re-engrave plate X (destroy the old one)";
/// UI §8 step 7: one failure's mapping.
pub const TYPE_HOT_CHILD_AGAIN: &str = "type the hot child again";
/// UI §8 step 7: one failure's mapping.
pub const MINT_AGAIN: &str = "mint again with the inputs mr names (step 4)";
/// UI §8 step 9: both limits in words.
pub const FIRST_ADDRESS_LIMITS: &str = "No non-quorum path can spend before block H (about Mon YYYY); heir 1 can spend this deposit <library duration> after it confirms: write that date on your deadline sheet";
/// UI §8.1: Start or Resume refused for an engraver not in progress or provisioned.
pub const MS1_WAIT: &str = "ms1 plates wait for a newly provisioned SeedHammer";
/// UI §8.2: the only change to a live setup.
pub const MOVE_TO_NEW_SETUP: &str = "Move to a new setup";
/// UI §8.2 "Abandon": an ms1 plate another setup still uses.
pub const KEEP_PLATE: &str = "keep plate <L>: it serves <setup code>";
/// UI §4.6.3 "Resume": a remade seed's keys are void.
pub const SEED_REMADE: &str = "seed <old L> was made again: export the new seed's keys";
/// UI §7 Receive and §8 step 9: a holder's outstanding sitting.
pub const HOLDER_WAY_OUT: &str =
    "If <holder> cannot run their sitting: retire this setup and create it again (Recovery manual)";
/// UI §4.6.2 "What you will need", accessibility said plainly (§5.5: "step 1's
/// card says so").
pub const SEEDHAMMER_NO_SCREEN_READER: &str = "The SeedHammer has no screen reader, and ms1 plates are made only from words typed on its touchscreen. A user who needs a screen reader runs every other sitting on the offline computer, whose image carries one, and needs a sighted helper they trust with the seed for ms1 engraving.";

/// Every verbatim text above, with the section it comes from.
pub const SPEC: &[(&str, &str)] = &[
    ("§8 step 2", HOT_SEAT_CONFIRM),
    ("§8 step 2", LETTERS_FREE),
    ("§8 step 5", ENGRAVED_IN_SITTING),
    ("§8 step 5", ENGRAVED_BY),
    ("§8 step 5", KEPT_AT_HINT),
    ("§8 step 6", TICK_WIPED),
    ("§8 step 6", TICK_OVERWRITE_FAILED),
    ("§8 step 6", BOOTSEL_NOT_SEEN),
    ("§8 step 6", SPOILED_PLATE),
    ("§8 step 7", REENGRAVE),
    ("§8 step 7", TYPE_HOT_CHILD_AGAIN),
    ("§8 step 7", MINT_AGAIN),
    ("§8 step 9", FIRST_ADDRESS_LIMITS),
    ("§8.1", MS1_WAIT),
    ("§8.2", MOVE_TO_NEW_SETUP),
    ("§8.2", KEEP_PLATE),
    ("§4.6.3", SEED_REMADE),
    ("§7", HOLDER_WAY_OUT),
    ("§4.6.2", SEEDHAMMER_NO_SCREEN_READER),
];

/// UI §10.3: the next-start guidance's lead, for a plate not marked
/// "engraving completed". The spec fixes what it points to ("treat a plate not
/// shown as 'engraving completed' as §8 step 6, §8.2 and §4.6.3 'Resume'
/// direct"), not the lead's words; to be confirmed by the UI owner (U0).
pub const PLATE_GUIDANCE_LEAD: &str =
    "Plate <plate> of setup <setup code> is not shown as \"engraving completed\".";

/// The wizard's own words where the spec fixes the substance only. Each is
/// to be confirmed by the UI owner (U0).
pub const COMPOSED: &[&str] = &[
    PLATE_GUIDANCE_LEAD,
    SEVERAL_REFUSALS,
    CONSENT_IN_ADVANCED,
    LIVE_READ_ONLY,
    RESUMED_AT,
    REVISITING,
    EDIT_TITLE,
    EDIT_NOTE,
    EDIT_CONFIRM,
    ABANDON_TITLE,
    ABANDON_NOTE,
    ABANDON_CONFIRM,
];

/// The disabled "Continue" reason when more than one refusal stands (UI §8.1:
/// a disabled Continue always shows its reason in text).
pub const SEVERAL_REFUSALS: &str =
    "<n> refusals above stand: each needs its own fix before you go on.";
/// Beside a consent while the switch is on Guided (plan A9a: consents are offered
/// in Advanced).
pub const CONSENT_IN_ADVANCED: &str = "This consent is offered in Advanced.";
/// A live setup's steps (UI §8.2: "A live setup is read-only").
pub const LIVE_READ_ONLY: &str =
    "This setup is live: its steps are read-only. Changing it means \"Move to a new setup\".";
/// The resume note (UI §8.2 "Resume").
pub const RESUMED_AT: &str = "Resumed at step <n>, <step>.";

/// The lead of the live note.
pub const LIVE_LEAD: &str = "READ-ONLY";
/// The lead of the revisit note.
pub const REVISIT_LEAD: &str = "REVISITING";
/// Beside a revisited step of a draft (UI §8.2: "Every step can be revisited").
pub const REVISITING: &str =
    "You are back at step <n>. Later steps stay as they are unless you change this one.";
/// The confirmation of a change after the first plate is engraved (UI §8.2).
pub const EDIT_TITLE: &str = "CHANGE AFTER ENGRAVING";
/// Its note; the plates listed under it are `plates_to_destroy`'s.
pub const EDIT_NOTE: &str = "This change makes these plates useless: destroy them before going on.";
/// Its confirm button.
pub const EDIT_CONFIRM: &str = "Change it and destroy these plates";
/// The abandon confirmation (UI §8.2 "Abandon").
pub const ABANDON_TITLE: &str = "ABANDON THIS DRAFT";
/// Its note; the list under it is A9's abandon list.
pub const ABANDON_NOTE: &str = "Every copy outside Refugium, each with what to do:";
/// Its confirm button.
pub const ABANDON_CONFIRM: &str = "Abandon this draft";

/// Replace each `(placeholder, value)` in `text`.
pub fn fill(text: &str, values: &[(&str, &str)]) -> String {
    values
        .iter()
        .fold(text.to_owned(), |t, (k, v)| t.replace(k, v))
}

/// UI §10.3's next-start guidance for one unfinished plate: the lead, then §8
/// step 6's direction, verbatim.
pub fn plate_guidance(setup_code: &str, plate: &str) -> String {
    let lead = fill(
        PLATE_GUIDANCE_LEAD,
        &[("<plate>", plate), ("<setup code>", setup_code)],
    );
    let mut direction = SPOILED_PLATE.to_owned();
    if let Some(first) = direction.get(..1) {
        direction = first.to_uppercase() + direction.get(1..).unwrap_or_default();
    }
    format!("{lead} {direction}.")
}
