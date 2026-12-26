//! Stand-in drafts for the create wizard (plan U3) until plan A9 and the mr
//! library (plan M0) supply the real ones.
//!
//! TODO(plan A9, M0b): every verdict, refusal, list and note here is what
//! `create_plan`, `build_kits`, `plates_to_destroy` and A9's gates will return;
//! TODO(plan A2): the plate marks and drafts come from the profile store.
//!
//! mr's texts are copied from mnemonic-refugium at `a63892c` (mr-cli
//! `create.rs` presets, their descriptions and the privacy note; mr-codec
//! `error.rs` refusals and `current.rs` warnings), so the screens show the
//! library's words. Heights are sample values; their dates are worded from
//! the mainnet fixture's tip by mr's own rule (`tip::height_when`, UI §5.4).
//! Never real data: no key, address or seed appears here.
//!
//! [`StandInA9`] answers the navigation's questions (plan A9's
//! [`SafetyModel`]) from these drafts: which consent clears which refusal,
//! what a change costs, when the setup goes live. Its answers are written by
//! hand for these drafts; nothing in the navigation computes them.

use std::rc::Rc;

use crate::dashboard::fixtures::MAINNET_TIP;
use crate::dashboard::format::{self, Dating};
use crate::wizard::texts::{self, fill};
use crate::wizard::{
    AbandonItem, Change, Consented, DraftStore, DraftView, Edit, EditConsequence, Line, PlateMark,
    Preset, PresetView, Refusal, Resolution, SafetyModel, Section, Source, Step, StepView,
    StoredSetup, Tone, Verdict, WizardModel,
};

/// mr's preset privacy note (mr-cli `create.rs` `PRESET_PRIVACY`, verbatim).
pub const MR_PRESET_PRIVACY: &str = "privacy: every preset's lock is `after(1260000)` plus a multiple of Δ (52,560 blocks unless `--delta-blocks` is given), and heir 1's lock `older(65535)`, so a spend that reveals the script marks the wallet as a Refugium preset and gives its epoch; for no shared mark, write the same template with another deadline in place of the preset";

/// mr's note for the `3of5-2heirs` presets (mr-cli `create.rs` `preset_notes`).
pub const MR_HEIR1_DUTY: &str = "heir 1's `older(65535)` does not move with the epoch: the quorum must spend or refresh each UTXO within about 410 days, or heir 1 can spend it (§7a, per-UTXO deadlines)";

/// mr's six template presets with their descriptions, verbatim from mr-cli
/// `create.rs` `TEMPLATE_PRESETS` (name, description) at `a63892c`. The
/// preset cards' blurbs are these, never the UI's words (UI §8; review
/// GUI-M1-R2-B I3). `tests/wizard_texts.rs` pins them.
pub const MR_PRESET_DESCRIPTIONS: [(&str, &str); 6] = [
    (
        "owner-heir",
        "the owner spends any time, the heir after the epoch deadline",
    ),
    (
        "owner-heir-tr",
        "the owner spends any time, the heir after the epoch deadline",
    ),
    ("2of3-heir", "2-of-3, or the heir after the deadline"),
    ("2of3-heir-tr", "2-of-3, or the heir after the deadline"),
    (
        "3of5-2heirs",
        "3-of-5, or heir 1 after older(65535) (per UTXO: the quorum refreshes each within about 410 days), or heir 2 after the deadline",
    ),
    (
        "3of5-2heirs-tr",
        "3-of-5, or heir 1 after older(65535) (per UTXO: the quorum refreshes each within about 410 days), or heir 2 after the deadline",
    ),
];

/// mr's description of `preset` (its `wsh` name; the `-tr` one is the same).
pub fn mr_description(preset: Preset) -> &'static str {
    let name = preset.mr_name(false);
    MR_PRESET_DESCRIPTIONS
        .iter()
        .find(|(n, _)| *n == name)
        .map_or("", |(_, d)| d)
}

/// mr's warning that names the to-deadline alternative (mr-codec `current.rs`
/// `older_lines`, at `a63892c`), the library's only wording of "a
/// to-deadline row": UI §8 step 1's alternative for `3of5-2heirs`. Filled for
/// heir 1's path (`@5`) with a sample lead of 1y, as mr's own tests do. Plan
/// M0b is to word it for the preset itself (spec gap, see the fold report).
pub fn mr_to_deadline_alternative() -> String {
    let n = format::wait_text(65_535);
    format!(
        "if this is an heir's path: at slot 0, path @5 opens {n} after each deposit, before your lead of 1y: use a to-deadline row (§10) or refresh each UTXO within {n}"
    )
}

/// The sample epoch-0 deadline, block 1,260,000, worded from the mainnet
/// fixture's tip by mr's rule (review GUI-M1-R2-B M1).
fn heir_deadline() -> String {
    format!(
        "from {}",
        format::when(1_260_000, Dating::Live(MAINNET_TIP))
    )
}

/// The same deadline's date alone, "about Mon YYYY".
fn deadline_date() -> String {
    format::height_when(1_260_000, MAINNET_TIP, false)
}

/// Heir 1's relative wait, worded by the library.
fn heir1_wait() -> String {
    format!("{} after each deposit", format::wait_text(65_535))
}

fn quorum(who: &str) -> Line {
    Line::new(format!("{who}: any time")).tone(Tone::Quorum)
}

fn heir(who: &str, when: &str) -> Line {
    Line::new(format!("{who}: {when}"))
        .tone(Tone::Heir)
        .tag("Heir")
}

fn done(text: impl Into<String>) -> Line {
    Line::new(text).tone(Tone::Done)
}

fn outstanding(text: impl Into<String>) -> Line {
    Line::new(text).tone(Tone::Outstanding)
}

fn muted(text: impl Into<String>) -> Line {
    Line::new(text).tone(Tone::Muted)
}

/// The three preset cards: mr's descriptions, durations worded by the
/// library, and each preset's own notes (mr-cli `preset_notes`).
pub fn presets() -> Vec<PresetView> {
    let card = |preset: Preset, title: &str, paths: Vec<Line>| PresetView {
        preset,
        title: title.into(),
        blurb: mr_description(preset).into(),
        paths,
        notes: notes(preset),
        alternative: (preset == Preset::ThreeOfFiveTwoHeirs).then(mr_to_deadline_alternative),
    };
    let deadline = heir_deadline();
    vec![
        card(
            Preset::OwnerHeir,
            "Owner and heir",
            vec![quorum("You"), heir("Your heir", &deadline)],
        ),
        card(
            Preset::TwoOfThreeHeir,
            "2-of-3 and heir",
            vec![quorum("Any 2 of 3 keys"), heir("Your heir", &deadline)],
        ),
        card(
            Preset::ThreeOfFiveTwoHeirs,
            "3-of-5 and two heirs",
            vec![
                quorum("Any 3 of 5 keys"),
                heir("Heir 1 alone", &heir1_wait()),
                heir("Heir 2 alone", &deadline),
            ],
        ),
    ]
}

/// mr-cli `preset_notes` for `preset`, verbatim.
fn notes(preset: Preset) -> Vec<String> {
    let mut v = vec![MR_PRESET_PRIVACY.to_owned()];
    if preset == Preset::ThreeOfFiveTwoHeirs {
        v.push(MR_HEIR1_DUTY.to_owned());
    }
    v
}

/// What marks a step fed from these fixtures (review GUI-M1-R2-B M1).
const SAMPLE: &str = "Sample data until plan A9 and the mr library (plan M0) exist:";

fn view(step: Step, heading: &str, intro: &str, sections: Vec<Section>) -> StepView {
    StepView {
        step,
        heading: heading.into(),
        intro: intro.into(),
        sections,
        refusals: Vec::new(),
        entry: Verdict::Open,
        action_verdict: Verdict::Open,
        consented: Vec::new(),
        action: "Continue".into(),
        stand_in: String::new(),
        secret_placeholder: None,
    }
}

/// The slot-table section's epoch-step line: mr's preset Δ and mr's own
/// duration words for it (`guard::SUGGESTED_DELTA_BLOCKS`,
/// `guard::delta_duration`), never literals.
fn epoch_step_line() -> String {
    use mr_codec::eval::EpochAxis;
    use mr_codec::guard::{SUGGESTED_DELTA_BLOCKS, delta_duration};
    let axis = EpochAxis {
        delta_height: Some(SUGGESTED_DELTA_BLOCKS),
        ..EpochAxis::default()
    };
    format!(
        "Each epoch moves the heir deadline by {} blocks, {}",
        mr_codec::tip::fmt_int(i128::from(SUGGESTED_DELTA_BLOCKS)),
        delta_duration(&axis)
    )
}

fn step1() -> StepView {
    let mut v = view(
        Step::Setup,
        "Who can spend, and when?",
        "Pick the refuge of your setup. Every preset's heir deadline moves by the same step each epoch, and every future epoch is backed up by the same plates. No plate count yet.",
        vec![
            Section::new(
                "Slot table",
                vec![
                    muted("none (Guided)"),
                    Line::new(
                        "classic, with `--reorder-slot` where mr requires it, or edited rows",
                    )
                    .advanced(),
                    Line::new(epoch_step_line()).advanced(),
                ],
            ),
            Section::new(
                "What you will need",
                vec![
                    Line::new(
                        "The offline computer: a second x86 computer that will never go online again",
                    ),
                    Line::new(
                        "The SeedHammer II, bought new and sealed, with its own USB-PD wall supply",
                    ),
                    Line::new(
                        "The one-time engraver provisioning, which burns a key into the SeedHammer and cannot be undone; nothing about it is needed now",
                    ),
                    Line::new("Signers: one Coldcard, at the Coldcard firmware floor"),
                    Line::new(texts::SEEDHAMMER_NO_SCREEN_READER).tone(Tone::Muted),
                ],
            ),
        ],
    );
    v.action = "Continue to people".into();
    v.stand_in = format!(
        "{SAMPLE} the presets are M0b's table; the dates are worded from the mainnet sample tip."
    );
    v
}

fn step2(people: Vec<Line>, seats: Vec<Line>, free: u8) -> StepView {
    let mut v = view(
        Step::PeopleRoles,
        "Who holds what?",
        "One participant per row. Seats pick seeds; a seed may fill several seats. Names are kept only in this profile's encrypted file.",
        vec![
            Section::new("People", people),
            Section::new(
                "Seats and seeds",
                seats
                    .into_iter()
                    .chain([muted(fill(
                        texts::LETTERS_FREE,
                        &[("N", &free.to_string())],
                    ))])
                    .collect(),
            ),
            Section::new(
                "Spending wallet and devices",
                vec![
                    Line::new("Spending wallet: on, the shared hot child of seed A"),
                    Line::new(
                        "Load schedule: seed A stays on Coldcard 1; heirs' seeds live only on their plates",
                    ),
                    done("Sibling cards: none on these paths (attested)"),
                ],
            ),
        ],
    );
    v.stand_in = format!("{SAMPLE} the people, seats and refusals are A9's and M0b's.");
    v
}

/// UI §8 step 2's hot-seat confirmation, for a draft with a hot seat only
/// (review GUI-M1-R2-B M4), its date beside the height (UI §5.4).
/// TODO(plan A9): a confirm control, recorded by A9, in place of this line.
fn hot_seat_line() -> Line {
    Line::new(fill(
        texts::HOT_SEAT_CONFIRM,
        &[(
            "<date>",
            &format::when(1_260_000, Dating::Live(MAINNET_TIP)),
        )],
    ))
    .tone(Tone::Action)
    .advanced()
}

fn step3() -> StepView {
    let mut v = view(
        Step::SeedsKeys,
        "Make the seeds",
        "The seed sitting runs on the offline computer. Per seed: a words phase with this computer closed, then an export phase.",
        vec![
            Section::new(
                "Before the sitting",
                vec![
                    done("Engraver CHIPID and revision id: in"),
                    done("Holders' letters: none needed"),
                    done("Coldcard firmware read: at the entropy floor"),
                ],
            ),
            Section::new(
                "Seed sitting, session 1",
                vec![
                    done(
                        "Seed A: made, typed into the SeedHammer, letter checked; keys exported for seat @0",
                    ),
                    done(
                        "Seed B: made, typed into the SeedHammer, letter checked; keys exported for seat @1",
                    ),
                    done(
                        "Final words phase: every ms1 plate engraved and typed back; SeedHammer powered off",
                    ),
                    done("Image-check code and each plate's result code: typed here"),
                ],
            ),
            Section::new(
                "If the export fails",
                vec![muted(
                    "Device not found · locked · Coldcard not on EDGE · below the entropy floor · not in Testnet Mode · two seats return the same key: each shows the device's text and a next action",
                )],
            ),
        ],
    );
    v.stand_in =
        "The sitting (plan S6), the exports (plan A3b) and the codes (plan A7) are sample records."
            .into();
    v.secret_placeholder = Some("Hot-seed field".into());
    v
}

fn step4(codes_in: bool) -> StepView {
    let mut v = view(
        Step::CheckMint,
        "Check and mint",
        "Pre-flight from the synced node's tip, then the mint. Write the policy check on the check sheet before you mint.",
        vec![
            Section::new(
                "Pre-flight",
                vec![
                    done("Signer warnings: none"),
                    done("Draft registration on Coldcard 1: member (0, 0), index 0"),
                    Line::new("Policy check: write it on the check sheet"),
                    Line::new("`--check-all-epochs`: off; mr checks each row to two horizons")
                        .advanced(),
                ],
            ),
            Section::new(
                "Plate result codes",
                vec![if codes_in {
                    done("Seeds A and B: result codes in")
                } else {
                    outstanding("Seed B: result code missing")
                }],
            ),
        ],
    );
    v.action = "Mint".into();
    v.stand_in =
        "Nothing is minted here; the mint is plan M0b's `create`, gated by plan A9.".into();
    v.entry = Verdict::Open;
    if !codes_in {
        // A9's Mint gate (UI §8 step 4: "the disabled reason names the
        // letters still missing"); its words pending U0.
        v.action_verdict = Verdict::Closed(MINT_WAITS.into());
    }
    v
}

/// The Mint gate's reason in the fixture with seed B's code missing. Pending
/// U0 (A9 words it).
pub const MINT_WAITS: &str = "Mint waits for the plate result code of seed B.";

fn step5() -> StepView {
    let mut v = view(
        Step::PlatePlan,
        "Plate plan",
        "The kits, as mr's one kit rule makes them. \"Kept at\" is optional.",
        vec![
            Section::new(
                "Kit 1 · Alice",
                vec![
                    Line::new("mr1 card, copy 1").tag("mr1"),
                    Line::new(format!("ms1 plate A · {}", texts::ENGRAVED_IN_SITTING)).tag("ms1"),
                ],
            ),
            Section::new(
                "Kit 2 · Bob",
                vec![
                    Line::new("Sealed bag: mr1 card, copy 2, and mk1 plate for seat @1")
                        .tag("SEALED")
                        .tone(Tone::Heir),
                    Line::new(format!(
                        "ms1 plate B · {} (outside the bag)",
                        texts::ENGRAVED_IN_SITTING
                    ))
                    .tag("ms1"),
                ],
            ),
            Section::new(
                "Kept at",
                vec![muted(format!("Optional: {}", texts::KEPT_AT_HINT))],
            ),
            Section::new(
                "Running total",
                vec![Line::new("2 mr1 cards · 2 ms1 plates · 1 mk1 plate")],
            ),
        ],
    );
    v.stand_in = "The kits are plan M0b's `build_kits`; the kit sheets are plan A11.".into();
    v
}

/// Step 6 over a set of plate marks.
fn step6(plates: &[PlateMark], ticked: bool) -> StepView {
    let queue = plates
        .iter()
        .map(|p| {
            if p.completed {
                done(format!("{}: engraving completed", p.label))
            } else if p.started {
                Line::new(format!("{}: not marked \"engraving completed\"", p.label))
                    .tone(Tone::Action)
            } else {
                outstanding(format!("{}: waiting", p.label))
            }
        })
        .collect();
    let mut v = view(
        Step::Engrave,
        "Engrave the public plates",
        "The offline Sitting computer writes each payload to the SeedHammer; this computer never connects to it. Compare the digest with all 8 groups on the check sheet.",
        vec![
            Section::new("Queue", queue),
            Section::new(
                "If something goes wrong",
                vec![
                    muted(format!(
                        "Disconnect, jam or power loss: {}; {}",
                        texts::SPOILED_PLATE,
                        texts::CUSTODY_BROKEN
                    )),
                    muted(format!(
                        "SeedHammer not seen in BOOTSEL: {}",
                        texts::BOOTSEL_NOT_SEEN
                    )),
                ],
            ),
            Section::new(
                "Ending tick",
                vec![if ticked {
                    done(texts::TICK_WIPED)
                } else {
                    outstanding(format!(
                        "{} — or — {}",
                        texts::TICK_WIPED,
                        texts::TICK_OVERWRITE_FAILED
                    ))
                }],
            ),
        ],
    );
    v.stand_in = "The engraving runs on the offline computer (plan S5); the marks are plan A9's, kept in plan A2's store.".into();
    v
}

fn step7(entry: Verdict) -> StepView {
    let mut v = view(
        Step::ClosingSitting,
        "Closing sitting",
        "Run the closing sitting on the offline computer, then type each run's result code here.",
        vec![
            Section::new(
                "Runs",
                vec![
                    done("Kit 1: passed, result code in"),
                    done("Kit 2: passed, result code in"),
                    done("Hot child's parentage: passed"),
                ],
            ),
            Section::new(
                "Plate spot-check",
                vec![done("mr1 card, copy 1: group 7, characters 1 to 4 match")],
            ),
            Section::new(
                "If a run fails",
                vec![
                    muted(texts::REENGRAVE),
                    muted(texts::TYPE_HOT_CHILD_AGAIN),
                    muted(texts::MINT_AGAIN),
                ],
            ),
        ],
    );
    v.entry = entry;
    v.stand_in =
        "The runs are plan S6's; the spot-check is plan A9's with plan A7's grouping.".into();
    v
}

fn step8() -> StepView {
    let mut v = view(
        Step::RegisterSigners,
        "Register signers",
        "Each registration's address is shown on the device and ticked against the check sheet, never against this screen. Registering makes the setup live: its steps become read-only.",
        vec![Section::new(
            "Coldcard 1 × member (0, 0)",
            vec![
                done("Registered (adopted from step 4's draft registration)"),
                done("Address at index 0 shown on the device and ticked against the check sheet"),
                done("Registration file deleted"),
            ],
        )],
    );
    v.stand_in = "Registration is plan A3b's; names come from `registration_name`.".into();
    v
}

fn step9(limits: String, unit: &str) -> StepView {
    let mut v = view(
        Step::FirstAddress,
        "First address",
        "The member and index fixed at step 4. Show the address on the signer and tick it against the check sheet; the address and Copy unlock only then.",
        vec![
            Section::new(
                "Address",
                vec![
                    done("Shown on Coldcard 1 and ticked against the check sheet"),
                    muted(
                        "A copied address is excluded from clipboard history and cleared after 60 seconds.",
                    ),
                ],
            ),
            Section::new(
                "Limits",
                vec![Line::new(limits).tone(Tone::Heir).tag("Heir")],
            ),
            Section::new(
                "Spending wallet",
                vec![
                    done("First BIP 86 address ticked against the check sheet's spending line"),
                    Line::new(format!(
                        "Hot-balance ceiling: {}",
                        format::amount_with_unit(1_000_000, unit)
                    )),
                ],
            ),
        ],
    );
    v.action = "Finish".into();
    v.stand_in = "No address is derived here; `current` and the hand-out are plan M0c's, the calendar file plan A11's.".into();
    v
}

/// UI §8 step 9's limits with the sample deadline filled.
fn limits_filled() -> String {
    fill(
        texts::FIRST_ADDRESS_LIMITS,
        &[(
            "block H (about Mon YYYY)",
            &format!("block 1,260,000 ({})", deadline_date()),
        )],
    )
}

fn owner_heir_limits() -> String {
    // The owner-heir set has no relative path: the library words the first limit only.
    limits_filled()
        .split(';')
        .next()
        .unwrap_or_default()
        .to_owned()
}

fn owner_heir_people() -> (Vec<Line>, Vec<Line>) {
    (
        vec![
            Line::new("Alice: creator").tag("You").tone(Tone::Quorum),
            Line::new("Bob: heir, card mode Sealed")
                .tag("Heir")
                .tone(Tone::Heir),
        ],
        vec![
            Line::new("Seat @0: seed A, made by the creator"),
            Line::new("Seat @1: seed B, made by the creator"),
        ],
    )
}

fn all_done_plates() -> Vec<PlateMark> {
    ["mr1 card, copy 1", "mr1 card, copy 2", "mk1 plate, seat @1"]
        .into_iter()
        .map(|l| PlateMark {
            label: l.into(),
            started: true,
            completed: true,
        })
        .collect()
}

fn abandon_list() -> Vec<AbandonItem> {
    let item = |what: &str, guide: &str| AbandonItem {
        what: what.into(),
        guide: guide.into(),
    };
    vec![
        item("mr1 card, copies 1 and 2", "destroy them"),
        item(
            "ms1 plate A",
            &fill(
                texts::KEEP_PLATE,
                &[("<L>", "A"), ("<setup code>", "FAM-1")],
            ),
        ),
        item("ms1 plate B", "destroy it"),
        item(
            "Seed B on Coldcard 1",
            "no other setup uses it: first make sure that its own seed is backed up, only then wipe it",
        ),
        item(
            "Plan sticks and the sitting drive's files for this draft",
            "wipe them in a sitting on the offline computer",
        ),
        item(
            "Device registrations, printed kit sheets, calendar events, the check sheet",
            "delete or destroy them",
        ),
        item(
            "The Core watch wallet and the SeedHammer's payload region",
            "remove the wallet; wipe the region",
        ),
        item(
            "The shared hot seed",
            "kept, and its wallet not swept, while any other setup uses it",
        ),
    ]
}

fn base(code: &str, preset: Preset, steps: [StepView; 9]) -> DraftView {
    DraftView {
        code: code.into(),
        presets: presets(),
        preset,
        live: false,
        manual_template: "wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))".into(),
        steps,
        resume_at: None,
        reached: None,
        plates: Vec::new(),
        abandon: abandon_list(),
    }
}

/// A clean `owner-heir` draft on mainnet: every gate open, no refusal. Walks
/// steps 1 to 9.
pub fn clean_draft() -> DraftView {
    clean_draft_for("BTC")
}

/// The clean draft with amounts in the profile's unit (UI §4.2; review
/// GUI-M1-R2-B M2).
pub fn clean_draft_for(unit: &str) -> DraftView {
    let (people, seats) = owner_heir_people();
    let plates = all_done_plates();
    base(
        "FAM-1",
        Preset::OwnerHeir,
        [
            step1(),
            step2(people, seats, 14),
            step3(),
            step4(true),
            step5(),
            step6(&plates, true),
            step7(Verdict::Open),
            step8(),
            step9(owner_heir_limits(), unit),
        ],
    )
}

/// A `2of3-heir` draft whose step 2 holds three refusals at once (plan M0b:
/// `create_plan` returns every refusal together), none with an override.
pub fn refusals_draft() -> DraftView {
    let mut d = clean_draft();
    d.code = "FAM-3".into();
    d.preset = Preset::TwoOfThreeHeir;
    let people = vec![
        Line::new("Alice: creator").tag("You").tone(Tone::Quorum),
        Line::new("Carol: co-signer, makes her seed on her own device").tag("Co-signer"),
        Line::new("Dana: heir, card mode Sealed")
            .tag("Heir")
            .tone(Tone::Heir),
    ];
    let seats = vec![
        Line::new("Seats @0 and @1: seed A, made by the creator"),
        Line::new("Seat @2: seed K, the hot child"),
        Line::new("Seat @3: seed D, made by the creator"),
    ];
    let mut s2 = step2(people, seats, 13);
    // This draft has a hot seat (@2): UI §8 step 2's confirmation applies.
    if let Some(sec) = s2.sections.get_mut(1) {
        sec.lines.push(hot_seat_line());
    }
    s2.refusals = vec![
        Refusal {
            text: "heir dana's kit spends today: its seeds satisfy a path of slot 0 that is open for a deposit at the tip at epoch 0 (thresh(2,@0,@1,@2)): the heir never holds a path that spends today".into(),
            source: Source::Mr,
            resolution: Resolution::NoOverride,
        },
        Refusal {
            text: "the hot seat's letter K also fills seat @2: a hot device holds its whole seed, so its thief would hold that seat's key in every wallet of this card".into(),
            source: Source::Mr,
            resolution: Resolution::NoOverride,
        },
        Refusal {
            text: "Fewer devices than a quorum: Carol's device is missing.".into(),
            source: Source::App,
            resolution: Resolution::NoOverride,
        },
    ];
    d.steps[Step::PeopleRoles.index()] = s2;
    d
}

/// A `3of5-2heirs` draft whose step 2 holds mr's 12-word refusal, cleared by
/// its consent in Advanced, and whose step 4 holds a device refusal that sends
/// the user back to step 2.
pub fn override_draft() -> DraftView {
    let mut d = clean_draft();
    d.code = "FAM-5".into();
    d.preset = Preset::ThreeOfFiveTwoHeirs;
    let people = vec![
        Line::new("Alice: creator").tag("You").tone(Tone::Quorum),
        Line::new("Carol, Erin, Frank, Grace: co-signers").tag("Co-signer"),
        Line::new("Heidi: heir 1, card mode Executor holds")
            .tag("Heir")
            .tone(Tone::Heir),
        Line::new("Ivan: heir 2, card mode Open")
            .tag("Heir")
            .tone(Tone::Heir),
        Line::new("Judy: helper").tag("Executor"),
    ];
    let seats = vec![
        Line::new("Seats @0 to @4: seeds A, C, E, F, G"),
        Line::new("Seat @5: seed H · seat @6: seed I"),
    ];
    let mut s2 = step2(people, seats, 9);
    s2.refusals = vec![Refusal {
        text: "seed E has 12 words: a chosen word 1 leaves 117 random bits: make a 24-word seed instead, or pass `--accept-12-word E` only if its word 1 came at random".into(),
        source: Source::Mr,
        resolution: Resolution::Consent {
            flag: "--accept-12-word E".into(),
        },
    }];
    d.steps[Step::PeopleRoles.index()] = s2;
    d.steps[Step::CheckMint.index()].refusals = vec![Refusal {
        text: "Coldcard 2 refused the draft registration of member (0, 0).".into(),
        source: Source::Device,
        resolution: Resolution::ReturnTo(Step::PeopleRoles),
    }];
    d.steps[Step::FirstAddress.index()] = step9(
        fill(
            &limits_filled(),
            &[("<library duration>", &format::wait_text(65_535))],
        ),
        "BTC",
    );
    d
}

/// The clean draft with step 4's result code for seed B missing: Mint is
/// closed by its own gate, with the letter named (UI §8 step 4; review
/// GUI-M1-R2-B M8).
pub fn mint_waiting_draft() -> DraftView {
    let mut d = clean_draft();
    d.code = "FAM-4".into();
    d.steps[Step::CheckMint.index()] = step4(false);
    d
}

/// The plates of the resumed draft: one completed, one started and never
/// marked, one waiting.
pub fn resumed_plates() -> Vec<PlateMark> {
    vec![
        PlateMark {
            label: "mr1 card, copy 1".into(),
            started: true,
            completed: true,
        },
        PlateMark {
            label: "mr1 card, copy 2".into(),
            started: true,
            completed: false,
        },
        PlateMark {
            label: "mk1 plate, seat @1".into(),
            started: false,
            completed: false,
        },
    ]
}

/// An `owner-heir` draft left at step 6 and resumed there (UI §8.2): a plate
/// started and not marked "engraving completed", step 7's gate closed.
pub fn resumed_draft() -> DraftView {
    let mut d = clean_draft();
    d.code = "FAM-2".into();
    let plates = resumed_plates();
    d.steps[Step::Engrave.index()] = step6(&plates, false);
    d.steps[Step::ClosingSitting.index()] = step7(Verdict::Closed(GATE_STEP7.into()));
    d.resume_at = Some(Step::Engrave);
    d.reached = Some(Step::Engrave);
    d.plates = plates;
    d
}

/// An `owner-heir` draft resumed at step 8 after its first registration (UI
/// §8.2: live from the first registration in step 8): read-only, never
/// abandoned (review GUI-M1-R2-B I4).
pub fn registered_at_8_draft() -> DraftView {
    let mut d = clean_draft();
    d.code = "FAM-8".into();
    d.resume_at = Some(Step::RegisterSigners);
    d.reached = Some(Step::RegisterSigners);
    d.plates = all_done_plates();
    d.live = true;
    d
}

/// UI §8.1, verbatim: step 7's gate.
pub const GATE_STEP7: &str = "Step 7 opens when step 6 has engraved every public plate and one of its two ending ticks is in";

/// The stored record of the testnet4 fixture profile ("Testnet practice"):
/// a draft left with a plate started and never marked "engraving completed"
/// (UI §10.3). Shown at profile open as a D-2 item and in the wizard (owner
/// question 4 default).
pub fn store_for_testnet4() -> DraftStore {
    store_with_unfinished_plate()
}

/// The stored record of a fixture profile: only the testnet4 profile holds an
/// unfinished plate.
pub fn store_for(profile: &crate::profile::ProfileView) -> DraftStore {
    match profile.chain_label() {
        Some("testnet4") => store_for_testnet4(),
        _ => DraftStore::default(),
    }
}

/// A store whose setup has a plate started and not marked "engraving
/// completed" (UI §10.3; plan U3 Done-when).
pub fn store_with_unfinished_plate() -> DraftStore {
    DraftStore {
        setups: vec![StoredSetup {
            code: "FAM-2".into(),
            plates: resumed_plates(),
        }],
    }
}

/// A store whose every started plate is marked "engraving completed".
pub fn store_clean() -> DraftStore {
    DraftStore {
        setups: vec![StoredSetup {
            code: "FAM-1".into(),
            plates: all_done_plates(),
        }],
    }
}

/// A model over `draft` answered by [`StandInA9`].
pub fn model(draft: DraftView) -> WizardModel {
    WizardModel::new(draft, Rc::new(StandInA9))
}

/// Plan A9's stand-in: hand-written answers for these drafts. TODO(plan A9,
/// M0b): `create_plan`, `plates_to_destroy` and A2's records answer instead.
#[derive(Clone, Copy, Debug, Default)]
pub struct StandInA9;

/// What a change costs in these drafts once a plate is engraved: the card
/// depends on everything (UI §8.2), so every started card copy is destroyed;
/// the rest is sample data.
fn sample_consequence(d: &DraftView, step: Step) -> Option<EditConsequence> {
    let destroy: Vec<String> = d
        .plates
        .iter()
        .filter(|p| p.started && p.label.starts_with("mr1 card"))
        .map(|p| p.label.clone())
        .collect();
    if destroy.is_empty() {
        return None;
    }
    Some(EditConsequence {
        plates_to_destroy: destroy,
        seeds_to_reexport: if step <= Step::PeopleRoles {
            vec!["seed B, for seat @1".into()]
        } else {
            Vec::new()
        },
        policy_sitting: step <= Step::CheckMint,
        registrations_to_delete: vec!["Coldcard 1: the draft registration of member (0, 0)".into()],
    })
}

impl SafetyModel for StandInA9 {
    fn entered(&self, draft: &DraftView, step: Step) -> Option<DraftView> {
        // The sample registration of step 8 is recorded as the user leaves it
        // for step 9: from then on the setup is live (UI §8.2).
        (step == Step::FirstAddress && !draft.live).then(|| DraftView {
            live: true,
            reached: Some(draft.reached.map_or(step, |r| r.max(step))),
            ..draft.clone()
        })
    }

    fn change(&self, draft: &DraftView, step: Step, edit: Edit) -> Change {
        // An edit on the furthest step reached is not a change of an earlier
        // step (UI §8.2): nothing after it was done, so it costs nothing and
        // leaves the reach and the resume note alone (review GUI-M1-R4 M1).
        let on_furthest = draft.reached.is_none_or(|r| step >= r);
        let consequence = if on_furthest {
            None
        } else {
            sample_consequence(draft, step)
        };
        let mut d = draft.clone();
        match edit {
            Edit::Preset(p) => d.preset = p,
            Edit::Taproot(_) => {}
            Edit::Consent(i) => consent(&mut d.steps[step.index()], i),
            Edit::Withdraw(i) => withdraw(&mut d.steps[step.index()], i),
            Edit::StandIn => {}
        }
        if !on_furthest {
            // Every later step is to be done again in these samples, a consent
            // given or withdrawn included (the plan runs again); the plates to
            // destroy lose their marks, the others keep them (A9 reports them).
            d.reached = Some(step);
            d.resume_at = None;
        }
        if let Some(c) = &consequence {
            for p in &mut d.plates {
                if c.plates_to_destroy.contains(&p.label) {
                    p.started = false;
                    p.completed = false;
                }
            }
        }
        Change {
            draft: d,
            consequence,
        }
    }
}

/// The stand-in's plan run again with refusal `i`'s consent given: the refusal
/// moves to the consents, kept with what it answered (plan A9a).
fn consent(s: &mut StepView, i: usize) {
    if i < s.refusals.len() {
        let refusal = s.refusals.remove(i);
        if let Resolution::Consent { flag } = &refusal.resolution {
            s.consented.push(Consented {
                flag: flag.clone(),
                refusal,
            });
        } else {
            s.refusals.insert(i, refusal);
        }
    }
}

/// The stand-in's plan run again with consent `i` withdrawn: its refusal
/// stands again.
fn withdraw(s: &mut StepView, i: usize) {
    if i < s.consented.len() {
        let c = s.consented.remove(i);
        s.refusals.push(c.refusal);
    }
}
