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

pub use refugium_words::wizard::*;

use super::step::Step;

/// UI §8 step 7: one failure's mapping.
pub const REENGRAVE: &str = "re-engrave plate X (destroy the old one)";
/// UI §4.6.2 "What you will need", accessibility said plainly (§5.5: "step 1's
/// card says so").
pub const SEEDHAMMER_NO_SCREEN_READER: &str = "The SeedHammer has no screen reader, and ms1 plates are unlocked or typed on its touchscreen. A user who needs a screen reader runs every other sitting on the offline computer, whose image carries one, and needs a sighted helper they trust with the seed for ms1 engraving.";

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
    ("§8 step 6", CUSTODY_BROKEN),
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

/// The lead of the live note.
pub const LIVE_LEAD: &str = "READ-ONLY";
/// The lead of the revisit note.
pub const REVISIT_LEAD: &str = "REVISITING";

/// [`REVISITING`] for `step`, named by its Arabic number (owner decision
/// 2026-10-06: "say 'Step 2' wherever text is spoken").
pub fn revisiting(step: Step) -> String {
    fill(REVISITING, &[("<n>", &step.number().to_string())])
}

/// [`BACK_TO_STEP`] for `step`: its Arabic number and its title.
pub fn back_to_step(step: Step) -> String {
    fill(
        BACK_TO_STEP,
        &[
            ("<n>", &step.number().to_string()),
            ("<step>", step.title()),
        ],
    )
}

/// UI §10.3's next-start guidance for one unfinished plate: the lead, the
/// question (owner question 5's default), §8 step 6's direction verbatim with
/// its custody clause, and the sitting's rules.
pub fn plate_guidance(setup_code: &str, plate: &str) -> String {
    let lead = fill(
        PLATE_GUIDANCE_LEAD,
        &[("<plate>", plate), ("<setup code>", setup_code)],
    );
    format!(
        "{lead} {PLATE_GUIDANCE_ASK} {SPOILED_PLATE}; {CUSTODY_BROKEN}. {PLATE_GUIDANCE_SITTING}"
    )
}
