//! The create wizard's state machine (plan U3; UI §8, §8.1, §8.2), over the
//! stand-in drafts. Verdicts come from the fixtures; these tests check only
//! where the machine lets the user go.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::rc::Rc;

use refugium_view::fixtures::wizard as fx;
use refugium_view::wizard::texts;
use refugium_view::wizard::{
    Change, Consented, DetailLevel, DraftView, Edit, EditConsequence, Lifecycle, Pending,
    PlateMark, Preset, Refusal, Resolution, SafetyModel, Source, Step, StepState, Verdict,
    WizardError, WizardModel,
};

#[test]
fn steps_are_the_specs_nine_in_order() {
    let titles: Vec<&str> = Step::ALL.iter().map(|s| s.title()).collect();
    assert_eq!(
        titles,
        [
            "Setup",
            "People and roles",
            "Seeds and keys",
            "Check and mint",
            "Plate plan",
            "Engrave",
            "Closing sitting",
            "Register signers",
            "First address",
        ]
    );
    for (i, s) in Step::ALL.iter().enumerate() {
        assert_eq!(usize::from(s.number()), i + 1);
        assert_eq!(Step::from_number(s.number()), Some(*s));
    }
    assert_eq!(Step::from_number(0), None);
    assert_eq!(Step::from_number(10), None);
    assert_eq!(Step::FirstAddress.next(), None);
    assert_eq!(Step::Setup.prev(), None);
    assert_eq!(Step::RegisterSigners.numeral(), "8");
    let all: Vec<&str> = Step::ALL.iter().map(|s| s.numeral()).collect();
    assert_eq!(all, ["1", "2", "3", "4", "5", "6", "7", "8", "9"]);
}

#[test]
fn preset_names_are_mrs() {
    assert_eq!(Preset::OwnerHeir.mr_name(false), "owner-heir");
    assert_eq!(Preset::TwoOfThreeHeir.mr_name(true), "2of3-heir-tr");
    assert_eq!(Preset::ThreeOfFiveTwoHeirs.mr_name(false), "3of5-2heirs");
}

#[test]
fn clean_draft_walks_steps_1_to_9_and_finishes() {
    let mut m = fx::model(fx::clean_draft());
    assert_eq!(m.current(), Step::Setup);
    assert_eq!(m.lifecycle(), Lifecycle::Draft);
    for s in &Step::ALL[1..] {
        assert_eq!(m.continue_verdict(), Verdict::Open, "before {s:?}");
        m.proceed().unwrap();
        assert_eq!(m.current(), *s);
    }
    // A9 (the stand-in) recorded step 8's registration: live (UI §8.2).
    assert_eq!(m.lifecycle(), Lifecycle::Live);
    m.proceed().unwrap();
    assert_eq!(m.lifecycle(), Lifecycle::Finished);
    assert_eq!(m.proceed(), Err(WizardError::Closed));
}

#[test]
fn live_is_a9s_answer_and_read_only() {
    let mut m = fx::model(fx::clean_draft());
    while m.current() != Step::RegisterSigners {
        m.proceed().unwrap();
    }
    assert_eq!(m.lifecycle(), Lifecycle::Draft);
    assert!(m.can_visit(Step::Setup));
    m.proceed().unwrap();
    assert_eq!(m.lifecycle(), Lifecycle::Live);
    // UI §8.2: no step can be revisited, no edit, no abandon.
    assert_eq!(m.go_to(Step::Setup), Err(WizardError::Live));
    assert_eq!(m.back(), Err(WizardError::Live));
    assert!(!m.can_visit(Step::RegisterSigners));
    assert_eq!(m.request_abandon(), Err(WizardError::Live));
    assert!(!m.can_edit());
}

#[test]
fn resumed_at_8_after_a_registration_is_live_and_never_abandoned() {
    // Review GUI-M1-R2-B I4: "live" is A9's field, not the step position. A
    // draft resumed at step 8 with a registration is live at once.
    let mut m = fx::model(fx::registered_at_8_draft());
    assert_eq!(m.current(), Step::RegisterSigners);
    assert_eq!(m.lifecycle(), Lifecycle::Live);
    assert!(!m.can_abandon());
    assert_eq!(m.request_abandon(), Err(WizardError::Live));
    assert_eq!(m.back(), Err(WizardError::Live));
    assert_eq!(m.go_to(Step::PeopleRoles), Err(WizardError::Live));
    assert!(!m.can_edit());
    assert_eq!(m.request_edit(), Err(WizardError::Live));
    assert!(m.pending().is_none());
    // And the same step 8 without a registration is a draft.
    let mut d = fx::registered_at_8_draft();
    d.live = false;
    let m = fx::model(d);
    assert_eq!(m.lifecycle(), Lifecycle::Draft);
    assert!(m.can_abandon());
}

#[test]
fn several_refusals_block_progress_together() {
    let mut m = fx::model(fx::refusals_draft());
    m.proceed().unwrap();
    assert_eq!(m.current(), Step::PeopleRoles);
    assert_eq!(m.standing().len(), 3);
    match m.continue_verdict() {
        Verdict::Closed(r) => assert_eq!(
            r,
            "3 refusals above stand: each needs its own fix before you go on."
        ),
        Verdict::Open => panic!("open with refusals"),
    }
    assert!(matches!(m.proceed(), Err(WizardError::Blocked(_))));
    assert_eq!(m.current(), Step::PeopleRoles);
    // UI §10.2: no override where mr has none, in any level.
    m.set_level(DetailLevel::Advanced).unwrap();
    for i in 0..3 {
        assert_eq!(m.resolve(i), Err(WizardError::NoSuchAction));
    }
    assert!(matches!(m.proceed(), Err(WizardError::Blocked(_))));
    // Unreached steps stay locked.
    assert_eq!(m.go_to(Step::SeedsKeys), Err(WizardError::NotReached));
    assert_eq!(m.step_state(Step::SeedsKeys), StepState::Locked);
}

#[test]
fn one_refusal_is_its_own_reason() {
    let mut m = fx::model(fx::override_draft());
    m.proceed().unwrap();
    let text = m.view().refusals[0].text.clone();
    assert_eq!(m.continue_verdict(), Verdict::Closed(text));
}

#[test]
fn a_steps_own_action_gate_closes_its_action() {
    // Review GUI-M1-R2-B M8: Mint has its own gate, naming the missing letter.
    let mut m = fx::model(fx::mint_waiting_draft());
    for _ in 0..3 {
        m.proceed().unwrap();
    }
    assert_eq!(m.current(), Step::CheckMint);
    assert_eq!(
        m.continue_verdict(),
        Verdict::Closed(fx::MINT_WAITS.to_owned())
    );
    assert!(matches!(m.proceed(), Err(WizardError::Blocked(_))));
}

#[test]
fn a_consent_needs_advanced_then_clears_its_refusal() {
    let mut m = fx::model(fx::override_draft());
    m.proceed().unwrap();
    assert_eq!(m.resolve(0), Err(WizardError::NeedsAdvanced));
    assert!(matches!(m.proceed(), Err(WizardError::Blocked(_))));
    m.set_level(DetailLevel::Advanced).unwrap();
    m.resolve(0).unwrap();
    // A9 answered: the refusal is gone and the consent is kept listed.
    assert!(m.standing().is_empty());
    assert_eq!(m.view().consented[0].flag, "--accept-12-word E");
    assert_eq!(m.continue_verdict(), Verdict::Open);
    m.proceed().unwrap();
    m.proceed().unwrap();
    assert_eq!(m.current(), Step::CheckMint);
    // Step 4's device refusal sends the user back to step 2 (UI §8 step 4).
    assert!(matches!(m.continue_verdict(), Verdict::Closed(_)));
    m.resolve(0).unwrap();
    assert_eq!(m.current(), Step::PeopleRoles);
    // The consent given at step 2 still holds after going back.
    assert_eq!(m.view().consented.len(), 1);
    // Withdrawn (review GUI-M1-R2-B M5): the refusal stands again.
    m.withdraw(0).unwrap();
    assert!(m.view().consented.is_empty());
    assert_eq!(m.standing().len(), 1);
    assert!(matches!(m.continue_verdict(), Verdict::Closed(_)));
}

/// A9 for one test: a consent exposes a second refusal; a change costs the
/// first plate and leaves another plate's mark as A9 reports it.
#[derive(Debug)]
struct ScriptedA9;

fn refusal(text: &str) -> Refusal {
    Refusal {
        text: text.into(),
        source: Source::Mr,
        resolution: Resolution::NoOverride,
    }
}

impl SafetyModel for ScriptedA9 {
    fn entered(&self, _: &DraftView, _: Step) -> Option<DraftView> {
        None
    }
    fn change(&self, d: &DraftView, step: Step, edit: Edit) -> Change {
        let mut d = d.clone();
        match edit {
            Edit::Consent(_) => {
                d.steps[step.index()].refusals = vec![refusal("seeds A and C have 12 words")];
                return Change {
                    draft: d,
                    consequence: None,
                };
            }
            Edit::Withdraw(_) => {
                return Change {
                    draft: d,
                    consequence: None,
                };
            }
            Edit::Preset(_) | Edit::Taproot(_) | Edit::StandIn => {}
        }
        d.reached = Some(Step::SeedsKeys.max(step));
        d.plates = vec![
            PlateMark {
                label: "card".into(),
                started: false,
                completed: false,
            },
            PlateMark {
                label: "mk1".into(),
                started: true,
                completed: true,
            },
        ];
        Change {
            draft: d,
            consequence: Some(EditConsequence {
                plates_to_destroy: vec!["card".into()],
                seeds_to_reexport: vec!["seed B".into()],
                policy_sitting: true,
                registrations_to_delete: vec!["Coldcard 1".into()],
            }),
        }
    }
}

#[test]
fn a_consent_is_a9s_answer_and_can_expose_another_refusal() {
    // Review GUI-M1-R2-B I7: the machine never clears a refusal itself.
    let mut m = WizardModel::new(fx::override_draft(), Rc::new(ScriptedA9));
    m.proceed().unwrap();
    m.set_level(DetailLevel::Manual).unwrap();
    m.resolve(0).unwrap();
    assert_eq!(
        m.continue_verdict(),
        Verdict::Closed("seeds A and C have 12 words".into())
    );
    assert!(matches!(m.proceed(), Err(WizardError::Blocked(_))));
}

#[test]
fn a_change_takes_a9s_draft_marks_and_reach_unchanged() {
    // Review GUI-M1-R2-B I5, I6, I7: the change is made first, its cost is
    // A9's for that change, the steps left reached are A9's, and the machine
    // never touches a plate mark.
    let mut m = WizardModel::new(fx::resumed_draft(), Rc::new(ScriptedA9));
    let before = m.draft().plates.clone();
    m.go_to(Step::PeopleRoles).unwrap();
    m.request_edit().unwrap();
    match m.pending() {
        Some(Pending::Edit { step, change, .. }) => {
            assert_eq!(*step, Step::PeopleRoles);
            let c = change.consequence.as_ref().unwrap();
            assert_eq!(c.plates_to_destroy, ["card"]);
            assert_eq!(c.seeds_to_reexport, ["seed B"]);
            assert!(c.policy_sitting);
            assert_eq!(c.registrations_to_delete, ["Coldcard 1"]);
        }
        other => panic!("{other:?}"),
    }
    // Shown after the change is made: the screen shows the changed draft.
    assert_eq!(m.draft().plates[1].label, "mk1");
    // "Keep everything" undoes it.
    m.cancel().unwrap();
    assert_eq!(m.draft().plates, before);
    assert_eq!(m.furthest(), Step::Engrave);
    m.request_edit().unwrap();
    m.confirm().unwrap();
    assert_eq!(m.furthest(), Step::SeedsKeys);
    assert!(m.draft().plates[1].completed, "a mark A9 kept is kept");
}

#[test]
fn closed_entry_gate_is_the_disabled_reason() {
    let m = fx::model(fx::resumed_draft());
    assert_eq!(
        m.continue_verdict(),
        Verdict::Closed(fx::GATE_STEP7.to_owned())
    );
}

#[test]
fn resume_opens_at_the_last_step() {
    let m = fx::model(fx::resumed_draft());
    assert!(m.resumed());
    assert_eq!(m.current(), Step::Engrave);
    // Spoken, so Arabic (owner decision 2026-10-06: "say 'Step 2' wherever
    // text is spoken").
    assert_eq!(m.resume_note().unwrap(), "Resumed at step 6, Engrave.");
    assert_eq!(m.step_state(Step::Setup), StepState::Done);
    assert_eq!(m.step_state(Step::ClosingSitting), StepState::Locked);
    assert!(fx::model(fx::clean_draft()).resume_note().is_none());
}

#[test]
fn revisiting_is_free_and_forward_only_to_reached_steps() {
    let mut m = fx::model(fx::clean_draft());
    for _ in 0..3 {
        m.proceed().unwrap();
    }
    m.go_to(Step::Setup).unwrap();
    assert_eq!(m.step_state(Step::CheckMint), StepState::Open);
    assert_eq!(m.step_state(Step::PeopleRoles), StepState::Open);
    m.go_to(Step::CheckMint).unwrap();
    assert_eq!(m.go_to(Step::PlatePlan), Err(WizardError::NotReached));
    m.back().unwrap();
    assert_eq!(m.current(), Step::SeedsKeys);
}

#[test]
fn edit_with_no_cost_applies_at_once() {
    let mut m = fx::model(fx::clean_draft());
    for _ in 0..3 {
        m.proceed().unwrap();
    }
    m.go_to(Step::PeopleRoles).unwrap();
    assert!(m.can_edit());
    m.request_edit().unwrap();
    // The stand-in A9 answers no cost (no plate engraved) and step 2 reached.
    assert!(m.pending().is_none());
    assert_eq!(m.furthest(), Step::PeopleRoles);
    assert_eq!(m.step_state(Step::SeedsKeys), StepState::Locked);
}

#[test]
fn edit_after_a_plate_waits_for_its_consequence_to_be_confirmed() {
    let mut m = fx::model(fx::resumed_draft());
    m.go_to(Step::PeopleRoles).unwrap();
    m.request_edit().unwrap();
    match m.pending() {
        Some(Pending::Edit { step, change, .. }) => {
            assert_eq!(*step, Step::PeopleRoles);
            let c = change.consequence.as_ref().unwrap();
            assert_eq!(
                c.plates_to_destroy,
                ["mr1 card, copy 1", "mr1 card, copy 2"]
            );
            assert!(!c.seeds_to_reexport.is_empty());
            assert!(c.policy_sitting);
            assert!(!c.registrations_to_delete.is_empty());
        }
        other => panic!("{other:?}"),
    }
    // Nothing else moves while it waits.
    assert_eq!(
        m.proceed(),
        Err(WizardError::Blocked(
            "Answer the confirmation first.".into()
        ))
    );
    assert_eq!(m.go_to(Step::Setup), Err(WizardError::Pending));
    // Cancel keeps everything.
    m.cancel().unwrap();
    assert_eq!(m.furthest(), Step::Engrave);
    assert_eq!(m.draft().plates, fx::resumed_plates());
    m.request_edit().unwrap();
    m.confirm().unwrap();
    assert_eq!(m.furthest(), Step::PeopleRoles);
    // A9's marks: the destroyed card copies are cleared, the mk1 plate's
    // mark is as A9 reported it.
    let mk1 = &m.draft().plates[2];
    assert_eq!(mk1, &fx::resumed_plates()[2]);
    assert!(!m.draft().plates[0].started);
    assert_eq!(m.cancel(), Err(WizardError::NothingPending));
}

#[test]
fn abandon_is_for_drafts_and_confirmed() {
    let mut m = fx::model(fx::resumed_draft());
    m.request_abandon().unwrap();
    assert_eq!(m.pending(), Some(&Pending::Abandon));
    assert!(!m.draft().abandon.is_empty());
    m.confirm().unwrap();
    assert_eq!(m.lifecycle(), Lifecycle::Abandoned);
    assert_eq!(m.go_to(Step::Setup), Err(WizardError::Closed));
    assert!(matches!(m.continue_verdict(), Verdict::Closed(_)));
}

#[test]
fn each_preset_carries_mrs_own_notes_and_alternative() {
    // Review GUI-M1-R2-B I2: the selected preset's notes, not the draft's.
    let d = fx::clean_draft();
    let three = d.preset_view(Preset::ThreeOfFiveTwoHeirs).unwrap();
    assert_eq!(three.notes, [fx::MR_PRESET_PRIVACY, fx::MR_HEIR1_DUTY]);
    assert_eq!(
        three.alternative.as_deref(),
        Some(fx::mr_to_deadline_alternative().as_str())
    );
    assert!(
        three
            .alternative
            .as_ref()
            .unwrap()
            .contains("to-deadline row")
    );
    let owner = d.preset_view(Preset::OwnerHeir).unwrap();
    assert_eq!(owner.notes, [fx::MR_PRESET_PRIVACY]);
    assert!(owner.alternative.is_none());
}

#[test]
fn advanced_lines_only_at_advanced() {
    let d = fx::clean_draft();
    let lines: Vec<_> = d.steps[0].sections.iter().flat_map(|s| &s.lines).collect();
    assert!(lines.iter().any(|l| !l.shown_at(DetailLevel::Guided)));
    assert!(lines.iter().all(|l| l.shown_at(DetailLevel::Advanced)));
    assert!(lines.iter().all(|l| l.shown_at(DetailLevel::Manual)));
}

#[test]
fn next_start_guidance_only_for_an_unfinished_plate() {
    let g = fx::store_with_unfinished_plate().next_start_guidance();
    assert_eq!(
        g,
        [
            "Plate mr1 card, copy 2 of setup FAM-2 is not shown as \"engraving completed\". Did the SeedHammer finish it and show the digest? If yes, mark it \"engraving completed\": the closing sitting checks it. If not, or if you are unsure, the plate is spoiled, as the resume rule treats an interrupted engraving: destroy it and engrave it again; if custody was broken, run an image check, rows C6 and C7, before the cycle is run again. A sitting left open follows its resume rule and the wipe rule (Recovery manual)."
        ]
    );
    assert!(fx::store_clean().next_start_guidance().is_empty());
    assert!(
        refugium_view::wizard::DraftStore::default()
            .next_start_guidance()
            .is_empty()
    );
}

#[test]
fn every_draft_has_nine_steps_in_order() {
    for d in [
        fx::clean_draft(),
        fx::refusals_draft(),
        fx::override_draft(),
        fx::resumed_draft(),
        fx::mint_waiting_draft(),
        fx::registered_at_8_draft(),
    ] {
        for (i, s) in d.steps.iter().enumerate() {
            assert_eq!(s.step, Step::ALL[i], "{}", d.code);
        }
        assert_eq!(d.steps[0].entry, Verdict::Open);
    }
}

#[test]
fn withdrawing_a_consent_on_a_revisited_step_closes_the_rail_past_it() {
    // Review GUI-M1-R3 I1: a withdrawal is a change answered by A9; the reach
    // is A9's answer, so the rail cannot step around the refusal again.
    let mut m = fx::model(fx::override_draft());
    m.proceed().unwrap();
    m.set_level(DetailLevel::Advanced).unwrap();
    m.resolve(0).unwrap();
    m.proceed().unwrap();
    assert_eq!(m.current(), Step::SeedsKeys);
    m.go_to(Step::PeopleRoles).unwrap();
    m.withdraw(0).unwrap();
    assert!(m.pending().is_none(), "no plate engraved: no cost");
    assert_eq!(m.standing().len(), 1);
    assert!(!m.continue_verdict().is_open());
    assert_eq!(m.furthest(), Step::PeopleRoles);
    assert_eq!(m.step_state(Step::SeedsKeys), StepState::Locked);
    assert!(!m.can_visit(Step::SeedsKeys));
    assert!(m.go_to(Step::SeedsKeys).is_err());
    assert!(m.go_to(Step::CheckMint).is_err());
    assert_eq!(m.current(), Step::PeopleRoles);
    assert!(matches!(m.proceed(), Err(WizardError::Blocked(_))));
    assert_eq!(m.current(), Step::PeopleRoles);
}

/// `override_draft` left at step 6 with its step-2 consent given and plates
/// engraved.
fn engraved_with_a_consent() -> DraftView {
    let mut d = fx::override_draft();
    let s2 = &mut d.steps[Step::PeopleRoles.index()];
    let refusal = s2.refusals.remove(0);
    s2.consented.push(Consented {
        flag: "--accept-12-word E".into(),
        refusal,
    });
    d.steps[Step::CheckMint.index()].refusals.clear();
    d.plates = fx::resumed_plates();
    d.resume_at = Some(Step::Engrave);
    d.reached = Some(Step::Engrave);
    d
}

#[test]
fn a_withdrawal_after_engraving_shows_its_plate_cost() {
    // Review GUI-M1-R3 I1: a withdrawal after engraving is a change like any
    // other: A9's consequence is shown and confirmed first.
    let mut m = fx::model(engraved_with_a_consent());
    m.go_to(Step::PeopleRoles).unwrap();
    m.withdraw(0).unwrap();
    match m.pending() {
        Some(Pending::Edit { step, change, .. }) => {
            assert_eq!(*step, Step::PeopleRoles);
            let c = change.consequence.as_ref().unwrap();
            assert_eq!(
                c.plates_to_destroy,
                ["mr1 card, copy 1", "mr1 card, copy 2"]
            );
        }
        other => panic!("{other:?}"),
    }
    // The change is made and shown: the refusal stands in the changed draft.
    assert_eq!(m.standing().len(), 1);
    assert!(!m.continue_verdict().is_open());
    // "Keep everything" keeps the consent and the reach.
    m.cancel().unwrap();
    assert_eq!(m.view().consented.len(), 1);
    assert!(m.standing().is_empty());
    assert_eq!(m.furthest(), Step::Engrave);
    // Confirmed: the refusal stands and the rail closes past it.
    m.withdraw(0).unwrap();
    m.confirm().unwrap();
    assert_eq!(m.standing().len(), 1);
    assert_eq!(m.furthest(), Step::PeopleRoles);
    assert!(m.go_to(Step::SeedsKeys).is_err());
    assert!(!m.draft().plates[0].started, "A9's marks for the change");
}

#[test]
fn a_consent_on_a_revisited_step_after_engraving_shows_its_cost() {
    let mut d = fx::override_draft();
    d.steps[Step::CheckMint.index()].refusals.clear();
    d.plates = fx::resumed_plates();
    d.resume_at = Some(Step::Engrave);
    d.reached = Some(Step::Engrave);
    let mut m = fx::model(d);
    m.set_level(DetailLevel::Advanced).unwrap();
    m.go_to(Step::PeopleRoles).unwrap();
    m.resolve(0).unwrap();
    assert!(matches!(m.pending(), Some(Pending::Edit { .. })));
    m.confirm().unwrap();
    assert!(m.standing().is_empty());
    assert_eq!(m.view().consented.len(), 1);
}

#[test]
fn the_rail_and_continue_never_pass_a_standing_refusal() {
    // Review GUI-M1-R3 I1, defence in depth: even with a reach past it (here a
    // draft resumed past a refusal), navigation forward refuses to pass a
    // step whose refusal stands, and says why.
    let mut d = fx::override_draft();
    d.resume_at = Some(Step::SeedsKeys);
    d.reached = Some(Step::SeedsKeys);
    let refusal = d.steps[Step::PeopleRoles.index()].refusals[0].text.clone();
    let mut m = fx::model(d);
    assert_eq!(m.current(), Step::SeedsKeys);
    match m.continue_verdict() {
        Verdict::Closed(r) => {
            assert!(r.contains(&refusal), "{r}");
            // Spoken as the rail says a step: Arabic, never "Step II".
            assert!(r.starts_with("Step 2, People and roles,"), "{r}");
        }
        Verdict::Open => panic!("Continue passes step 2's refusal"),
    }
    assert!(matches!(m.proceed(), Err(WizardError::Blocked(_))));
    assert_eq!(m.current(), Step::SeedsKeys);
    // Back is free; forward over step 2 is not.
    m.go_to(Step::Setup).unwrap();
    assert!(m.can_visit(Step::PeopleRoles));
    assert!(!m.can_visit(Step::SeedsKeys));
    match m.go_to(Step::SeedsKeys) {
        Err(WizardError::Blocked(r)) => assert!(r.contains(&refusal), "{r}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(m.current(), Step::Setup);
}

/// A9 for one test: entering a step answers that later steps are to be done
/// again.
#[derive(Debug)]
struct ReachOnEntryA9;

impl SafetyModel for ReachOnEntryA9 {
    fn entered(&self, d: &DraftView, step: Step) -> Option<DraftView> {
        let mut d = d.clone();
        d.reached = Some(step);
        Some(d)
    }
    fn change(&self, d: &DraftView, _: Step, _: Edit) -> Change {
        Change {
            draft: d.clone(),
            consequence: None,
        }
    }
}

#[test]
fn the_reach_after_entering_a_step_is_a9s() {
    let mut m = WizardModel::new(fx::clean_draft(), Rc::new(ReachOnEntryA9));
    for _ in 0..3 {
        m.proceed().unwrap();
    }
    m.go_to(Step::PeopleRoles).unwrap();
    m.proceed().unwrap();
    assert_eq!(m.current(), Step::SeedsKeys);
    assert_eq!(m.furthest(), Step::SeedsKeys);
    assert_eq!(m.go_to(Step::CheckMint), Err(WizardError::NotReached));
}

/// `resumed_draft` (plates engraved, furthest step 6, resumed there) with a
/// consentable refusal standing on step 6 itself.
fn engraved_with_a_refusal_on_the_furthest_step() -> DraftView {
    let mut d = fx::resumed_draft();
    d.steps[Step::Engrave.index()].refusals = vec![Refusal {
        text: "a later-step guardrail".into(),
        source: Source::Mr,
        resolution: Resolution::Consent {
            flag: "--accept-later".into(),
        },
    }];
    d
}

#[test]
fn a_consent_on_the_furthest_step_after_engraving_is_not_a_change_of_an_earlier_step() {
    // Review GUI-M1-R4 M1: UI §8.2's cost is for a change of an earlier step;
    // a consent on the step the user is on destroys nothing and drops nothing.
    let mut m = fx::model(engraved_with_a_refusal_on_the_furthest_step());
    m.set_level(DetailLevel::Advanced).unwrap();
    let plates = m.draft().plates.clone();
    let note = m.resume_note();
    assert!(note.is_some());
    m.resolve(0).unwrap();
    assert!(m.pending().is_none(), "no plate dialog for this consent");
    assert!(m.standing().is_empty());
    assert_eq!(m.view().consented.len(), 1);
    assert_eq!(m.draft().plates, plates);
    assert_eq!(m.furthest(), Step::Engrave);
    assert_eq!(m.resume_note(), note);
    // Withdrawn on the same step: likewise.
    m.withdraw(0).unwrap();
    assert!(m.pending().is_none());
    assert_eq!(m.standing().len(), 1);
    assert_eq!(m.draft().plates, plates);
    assert_eq!(m.furthest(), Step::Engrave);
    assert_eq!(m.resume_note(), note);
}

#[test]
fn repicking_the_committed_taproot_withdraws_a_pending_step_1_pick() {
    let mut m = WizardModel::new(fx::clean_draft(), Rc::new(ScriptedA9));
    m.set_level(DetailLevel::Advanced).unwrap();
    assert!(!m.taproot());
    m.set_taproot(true).unwrap();
    assert!(m.pending().is_some());
    assert!(m.taproot());
    m.set_taproot(true).unwrap();
    assert!(m.pending().is_some());
    m.set_taproot(false).unwrap();
    assert!(m.pending().is_none(), "no stale pending change");
    assert!(!m.taproot());
    // A pending pick of the other kind is not silently replaced.
    m.set_taproot(true).unwrap();
    assert_eq!(
        m.select_preset(Preset::OwnerHeir),
        Err(WizardError::Pending)
    );
    assert!(m.taproot());
}

#[test]
fn the_stand_in_keys_its_furthest_rule_off_the_models_furthest() {
    // Review GUI-M1-R5 M3: a draft whose `reached` is None (A9 never set it)
    // while the model has moved on: an edit on an earlier step is a change of
    // an earlier step, never free.
    let mut d = fx::clean_draft();
    assert!(d.reached.is_none());
    d.plates = vec![PlateMark {
        label: "mr1 card, copy 1".into(),
        started: true,
        completed: false,
    }];
    let mut m = fx::model(d);
    m.proceed().unwrap();
    m.proceed().unwrap();
    assert_eq!(m.furthest(), Step::SeedsKeys);
    m.go_to(Step::PeopleRoles).unwrap();
    m.request_edit().unwrap();
    assert!(
        matches!(m.pending(), Some(Pending::Edit { .. })),
        "an earlier-step edit after engraving waits for its cost"
    );
}

/// Whether `s` names anything with a Roman numeral (a word of I, V and X only).
fn has_roman(s: &str) -> bool {
    s.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|w| !w.is_empty() && w.chars().all(|c| matches!(c, 'I' | 'V' | 'X')))
}

#[test]
fn has_roman_finds_a_roman_step_and_not_an_arabic_one() {
    assert!(has_roman("Resumed at step VI, Engrave."));
    assert!(has_roman("Back to step II, People and roles"));
    assert!(!has_roman("Resumed at step 6, Engrave."));
}

#[test]
fn spoken_step_texts_use_arabic_numbers() {
    // Owner decision 2026-10-06 (card, 16:19Z): "say 'Step 2' wherever text is
    // spoken". The kicker and the rail disc keep the mockup's look; what a
    // screen reader hears names the step by its Arabic number.
    for s in Step::ALL {
        let n = s.number().to_string();
        for t in [texts::revisiting(s), texts::back_to_step(s)] {
            assert!(!has_roman(&t), "{s:?}: {t}");
            assert!(t.contains(&format!("step {n}")), "{s:?}: {t}");
        }
        let mut d = fx::clean_draft();
        d.resume_at = Some(s);
        d.reached = Some(s);
        let note = fx::model(d).resume_note().unwrap();
        assert!(!has_roman(&note), "{s:?}: {note}");
        assert!(note.contains(&format!("step {n},")), "{s:?}: {note}");
    }
    assert_eq!(
        texts::back_to_step(Step::PeopleRoles),
        "Back to step 2, People and roles"
    );
    assert_eq!(
        texts::revisiting(Step::PeopleRoles),
        "You are back at step 2. Later steps stay as they are unless you change this one."
    );
}

#[test]
fn every_refusal_and_rail_reason_speaks_arabic() {
    // Every reason the model gives, for Continue and for each rail step, over
    // every fixture draft at every step it can stand on.
    let drafts = [
        fx::clean_draft(),
        fx::refusals_draft(),
        fx::override_draft(),
        fx::mint_waiting_draft(),
        fx::resumed_draft(),
    ];
    for d in drafts {
        for at in Step::ALL {
            let mut d = d.clone();
            d.resume_at = Some(at);
            d.reached = Some(at);
            let m = fx::model(d);
            if let Verdict::Closed(r) = m.continue_verdict() {
                assert!(!has_roman(&r), "{at:?}: {r}");
            }
            for s in Step::ALL {
                if let Some(r) = m.visit_refusal(s) {
                    assert!(!has_roman(&r), "{at:?} -> {s:?}: {r}");
                }
            }
        }
    }
}

#[test]
fn the_rail_refusal_is_the_models_reason() {
    // Owner decision 2026-10-06: the rail gives a spoken reason when it
    // refuses a move, and it is the model's: the reason go_to answers, the
    // same one Continue shows.
    let mut d = fx::override_draft();
    d.resume_at = Some(Step::SeedsKeys);
    d.reached = Some(Step::SeedsKeys);
    let mut m = fx::model(d);
    let Verdict::Closed(continue_reason) = m.continue_verdict() else {
        panic!("Continue passes step 2's refusal");
    };
    m.go_to(Step::Setup).unwrap();
    // A step it can take, and the current step, carry no refusal.
    assert_eq!(m.visit_refusal(Step::PeopleRoles), None);
    assert_eq!(m.visit_refusal(Step::Setup), None);
    // Forward past a standing refusal: go_to's reason, Continue's words.
    let r = m.visit_refusal(Step::SeedsKeys).unwrap();
    assert!(!m.can_visit(Step::SeedsKeys));
    assert_eq!(
        m.clone().go_to(Step::SeedsKeys),
        Err(WizardError::Blocked(r.clone()))
    );
    assert_eq!(r, continue_reason);
    assert!(r.starts_with("Step 2, People and roles,"), "{r}");
    // A step not reached yet says so, naming it in Arabic.
    let r = m.visit_refusal(Step::CheckMint).unwrap();
    assert_eq!(
        m.clone().go_to(Step::CheckMint),
        Err(WizardError::NotReached)
    );
    assert_eq!(
        r,
        texts::fill(
            texts::NOT_REACHED,
            &[("<n>", "4"), ("<step>", "Check and mint")]
        )
    );
    // can_visit and visit_refusal agree on every step.
    for s in Step::ALL {
        assert_eq!(
            m.can_visit(s),
            s != m.current() && m.visit_refusal(s).is_none(),
            "{s:?}"
        );
    }
}

#[test]
fn the_rail_and_continue_give_the_same_reason_for_the_next_step() {
    // Review GUI-M1-wording-R1 M1: with a refusal on an earlier step and
    // another on the current one, Continue and the rail item for the next step
    // speak one reason: the current step's own, checked first.
    let mut d = fx::override_draft();
    d.resume_at = Some(Step::ALL[4]);
    d.reached = Some(Step::ALL[4]);
    let mut m = fx::model(d);
    m.go_to(Step::ALL[3]).unwrap();
    let Verdict::Closed(continue_reason) = m.continue_verdict() else {
        panic!("Continue is refused");
    };
    let r = m.visit_refusal(Step::ALL[4]).expect("the rail refuses");
    assert_eq!(r, continue_reason);
    assert!(!m.can_visit(Step::ALL[4]));
    assert_eq!(m.clone().go_to(Step::ALL[4]), Err(WizardError::Blocked(r)));
}

#[test]
fn a_step_with_several_refusals_is_named_with_their_count() {
    // Review GUI-M1-wording-R1 M2: the rail's reason says how many refusals
    // stand on the step it names, then the first.
    let mut d = fx::refusals_draft();
    d.resume_at = Some(Step::SeedsKeys);
    d.reached = Some(Step::SeedsKeys);
    let mut m = fx::model(d);
    m.go_to(Step::Setup).unwrap();
    let n = m.draft().step(Step::PeopleRoles).refusals.len();
    assert!(n > 1, "the fixture holds several refusals on step 2");
    let r = m.visit_refusal(Step::SeedsKeys).expect("the rail refuses");
    let first = &m.draft().step(Step::PeopleRoles).refusals[0].text;
    assert_eq!(
        r,
        texts::fill(
            texts::EARLIER_SEVERAL_REFUSALS,
            &[
                ("<n>", "2"),
                ("<step>", "People and roles"),
                ("<count>", &n.to_string()),
                ("<refusal>", first)
            ]
        )
    );
    assert!(r.starts_with(&format!(
        "Step 2, People and roles, has {n} refusals standing; the first: "
    )));
}

#[test]
fn a_live_setups_rail_says_it_is_read_only() {
    let mut m = fx::model(fx::clean_draft());
    while m.current() != Step::RegisterSigners {
        m.proceed().unwrap();
    }
    m.proceed().unwrap();
    assert_eq!(m.lifecycle(), Lifecycle::Live);
    assert_eq!(m.go_to(Step::Setup), Err(WizardError::Live));
    assert_eq!(
        m.visit_refusal(Step::Setup).as_deref(),
        Some(texts::LIVE_READ_ONLY)
    );
}

// ---- restored from 12e93ea5 (RW-1 port) ----


#[test]
fn preset_and_taproot_at_step_1_only() {
    let mut m = fx::model(fx::clean_draft());
    m.select_preset(Preset::ThreeOfFiveTwoHeirs).unwrap();
    assert_eq!(m.preset(), Preset::ThreeOfFiveTwoHeirs);
    assert_eq!(m.set_taproot(true), Err(WizardError::NeedsAdvanced));
    m.set_level(DetailLevel::Advanced).unwrap();
    m.set_taproot(true).unwrap();
    assert!(m.taproot());
    // Back to Guided drops `-tr`.
    m.set_level(DetailLevel::Guided).unwrap();
    assert!(!m.taproot());
    m.set_level(DetailLevel::Manual).unwrap();
    assert_eq!(
        m.select_preset(Preset::OwnerHeir),
        Err(WizardError::NotHere)
    );
    m.set_level(DetailLevel::Guided).unwrap();
    m.proceed().unwrap();
    assert_eq!(
        m.select_preset(Preset::OwnerHeir),
        Err(WizardError::NotHere)
    );
    // Once step 1 is passed, picking another preset is a change of an earlier
    // step (UI §8.2), answered by A9: with no plate, at once.
    m.go_to(Step::Setup).unwrap();
    m.select_preset(Preset::OwnerHeir).unwrap();
    assert_eq!(m.preset(), Preset::OwnerHeir);
    assert_eq!(m.furthest(), Step::Setup);
    assert_eq!(m.set_taproot(true), Err(WizardError::NeedsAdvanced));
}


#[test]
fn a_preset_change_after_engraving_shows_its_cost_with_the_new_preset() {
    let mut m = fx::model(fx::resumed_draft());
    m.go_to(Step::Setup).unwrap();
    m.select_preset(Preset::ThreeOfFiveTwoHeirs).unwrap();
    assert!(matches!(m.pending(), Some(Pending::Edit { .. })));
    assert_eq!(m.preset(), Preset::ThreeOfFiveTwoHeirs);
    m.cancel().unwrap();
    assert_eq!(m.preset(), Preset::OwnerHeir);
}


/// An A9 that records every edit it is asked to answer.
#[derive(Debug, Default)]
struct RecordingA9(std::cell::RefCell<Vec<(Step, Edit)>>);


impl SafetyModel for RecordingA9 {
    fn entered(&self, _: &DraftView, _: Step) -> Option<DraftView> {
        None
    }
    fn change(&self, d: &DraftView, step: Step, edit: Edit) -> Change {
        self.0.borrow_mut().push((step, edit));
        let mut d = d.clone();
        if let Edit::Preset(p) = edit {
            d.preset = p;
        }
        Change {
            draft: d,
            consequence: None,
        }
    }
}


#[test]
fn step_1_picks_before_the_step_is_passed_go_through_a9() {
    // Review GUI-M1-R3 M3: A9 must know the pick to run the plan for it.
    let a9 = Rc::new(RecordingA9::default());
    let mut m = WizardModel::new(fx::clean_draft(), a9.clone());
    m.select_preset(Preset::ThreeOfFiveTwoHeirs).unwrap();
    m.set_level(DetailLevel::Advanced).unwrap();
    m.set_taproot(true).unwrap();
    assert_eq!(m.preset(), Preset::ThreeOfFiveTwoHeirs);
    assert!(m.taproot());
    assert_eq!(
        *a9.0.borrow(),
        [
            (Step::Setup, Edit::Preset(Preset::ThreeOfFiveTwoHeirs)),
            (Step::Setup, Edit::Taproot(true)),
        ]
    );
    // The same pick again asks nothing.
    m.select_preset(Preset::ThreeOfFiveTwoHeirs).unwrap();
    m.set_taproot(true).unwrap();
    assert_eq!(a9.0.borrow().len(), 2);
}


#[test]
fn repicking_the_committed_preset_withdraws_a_pending_step_1_pick() {
    // Review GUI-M1-R5 M2: ScriptedA9 prices every step-1 pick, so the pick
    // waits. Picking the committed value again must clear it, not leave the
    // pending change showing; a third value replaces it, never stacks.
    let mut m = WizardModel::new(fx::clean_draft(), Rc::new(ScriptedA9));
    let committed = m.preset();
    let (x, y) = match committed {
        Preset::OwnerHeir => (Preset::ThreeOfFiveTwoHeirs, Preset::TwoOfThreeHeir),
        _ => (Preset::OwnerHeir, Preset::ThreeOfFiveTwoHeirs),
    };
    assert_ne!(x, y);
    m.select_preset(x).unwrap();
    assert!(m.pending().is_some());
    assert_eq!(m.preset(), x);
    // The pending value again: nothing changes.
    m.select_preset(x).unwrap();
    assert_eq!(m.preset(), x);
    // A third value replaces the pending pick.
    m.select_preset(y).unwrap();
    assert_eq!(m.preset(), y);
    assert!(matches!(m.pending(), Some(Pending::Edit { preset: Some(p), .. }) if *p == y));
    // The committed value withdraws it.
    m.select_preset(committed).unwrap();
    assert!(m.pending().is_none(), "no stale pending change");
    assert_eq!(m.preset(), committed);
}


#[test]
fn a_free_pick_on_the_furthest_step_does_not_freeze_the_reach_for_later_edits() {
    // Review GUI-M1-R6 Minor 1: A9 leaves `reached` unset; a free pick at
    // step 1 (the furthest step then) must not leave a stale reach behind,
    // so after two proceeds an edit on step 2 still waits for its cost.
    let mut d = fx::clean_draft();
    assert!(d.reached.is_none());
    d.plates = vec![PlateMark {
        label: "mr1 card, copy 1".into(),
        started: true,
        completed: false,
    }];
    let mut m = fx::model(d);
    let other = [
        Preset::OwnerHeir,
        Preset::TwoOfThreeHeir,
        Preset::ThreeOfFiveTwoHeirs,
    ]
    .into_iter()
    .find(|p| *p != m.preset())
    .unwrap();
    m.select_preset(other).unwrap();
    assert!(m.pending().is_none(), "a pick on the furthest step is free");
    m.proceed().unwrap();
    m.proceed().unwrap();
    assert_eq!(m.furthest(), Step::SeedsKeys);
    m.go_to(Step::PeopleRoles).unwrap();
    m.request_edit().unwrap();
    assert!(
        matches!(m.pending(), Some(Pending::Edit { .. })),
        "an earlier-step edit after engraving waits for its cost"
    );
}
