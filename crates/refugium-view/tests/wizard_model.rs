//! The create wizard's state machine (plan U3; UI §8, §8.1, §8.2), over the
//! stand-in drafts. Verdicts come from the fixtures; these tests check only
//! where the machine lets the user go.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::fixtures::wizard as fx;
use refugium_view::wizard::{
    DetailLevel, Lifecycle, Pending, Preset, Step, StepState, Verdict, WizardError, WizardModel,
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
    assert_eq!(Step::RegisterSigners.numeral(), "VIII");
}

#[test]
fn preset_names_are_mrs() {
    assert_eq!(Preset::OwnerHeir.mr_name(false), "owner-heir");
    assert_eq!(Preset::TwoOfThreeHeir.mr_name(true), "2of3-heir-tr");
    assert_eq!(Preset::ThreeOfFiveTwoHeirs.mr_name(false), "3of5-2heirs");
}

#[test]
fn clean_draft_walks_steps_1_to_9_and_finishes() {
    let mut m = WizardModel::new(fx::clean_draft());
    assert_eq!(m.current(), Step::Setup);
    assert_eq!(m.lifecycle(), Lifecycle::Draft);
    for s in &Step::ALL[1..] {
        assert_eq!(m.continue_verdict(), Verdict::Open, "before {s:?}");
        m.proceed().unwrap();
        assert_eq!(m.current(), *s);
    }
    // Step 8 made the setup live (UI §8 step 8, §8.2).
    assert_eq!(m.lifecycle(), Lifecycle::Live);
    m.proceed().unwrap();
    assert_eq!(m.lifecycle(), Lifecycle::Finished);
    assert_eq!(m.proceed(), Err(WizardError::Closed));
}

#[test]
fn live_from_leaving_step_8_and_read_only() {
    let mut m = WizardModel::new(fx::clean_draft());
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
fn several_refusals_block_progress_together() {
    let mut m = WizardModel::new(fx::refusals_draft());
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
    let mut m = WizardModel::new(fx::override_draft());
    m.proceed().unwrap();
    let text = m.view().refusals[0].text.clone();
    assert_eq!(m.continue_verdict(), Verdict::Closed(text));
}

#[test]
fn a_consent_needs_advanced_then_clears_its_refusal() {
    let mut m = WizardModel::new(fx::override_draft());
    m.proceed().unwrap();
    assert_eq!(m.resolve(0), Err(WizardError::NeedsAdvanced));
    assert!(matches!(m.proceed(), Err(WizardError::Blocked(_))));
    m.set_level(DetailLevel::Advanced).unwrap();
    m.resolve(0).unwrap();
    assert!(m.is_consented(Step::PeopleRoles, 0));
    assert_eq!(m.continue_verdict(), Verdict::Open);
    m.proceed().unwrap();
    m.proceed().unwrap();
    assert_eq!(m.current(), Step::CheckMint);
    // Step 4's device refusal sends the user back to step 2 (UI §8 step 4).
    assert!(matches!(m.continue_verdict(), Verdict::Closed(_)));
    m.resolve(0).unwrap();
    assert_eq!(m.current(), Step::PeopleRoles);
    // The consent given at step 2 still holds after going back.
    assert!(m.is_consented(Step::PeopleRoles, 0));
}

#[test]
fn closed_entry_gate_is_the_disabled_reason() {
    let m = WizardModel::new(fx::resumed_draft());
    assert_eq!(
        m.continue_verdict(),
        Verdict::Closed(fx::GATE_STEP7.to_owned())
    );
}

#[test]
fn resume_opens_at_the_last_step() {
    let m = WizardModel::new(fx::resumed_draft());
    assert!(m.resumed());
    assert_eq!(m.current(), Step::Engrave);
    assert_eq!(m.resume_note().unwrap(), "Resumed at step VI, Engrave.");
    assert_eq!(m.step_state(Step::Setup), StepState::Done);
    assert_eq!(m.step_state(Step::ClosingSitting), StepState::Locked);
    assert!(WizardModel::new(fx::clean_draft()).resume_note().is_none());
}

#[test]
fn revisiting_is_free_and_forward_only_to_reached_steps() {
    let mut m = WizardModel::new(fx::clean_draft());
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
fn edit_before_any_plate_applies_at_once() {
    let mut m = WizardModel::new(fx::clean_draft());
    for _ in 0..3 {
        m.proceed().unwrap();
    }
    m.go_to(Step::PeopleRoles).unwrap();
    assert!(m.can_edit());
    m.request_edit().unwrap();
    assert!(m.pending().is_none());
    assert_eq!(m.furthest(), Step::PeopleRoles);
    assert_eq!(m.step_state(Step::SeedsKeys), StepState::Locked);
}

#[test]
fn edit_after_a_plate_needs_the_destroy_list_confirmed() {
    let mut m = WizardModel::new(fx::resumed_draft());
    m.go_to(Step::PeopleRoles).unwrap();
    m.request_edit().unwrap();
    match m.pending() {
        Some(Pending::Edit { step, plates }) => {
            assert_eq!(*step, Step::PeopleRoles);
            assert_eq!(plates, &fx::resumed_draft().plates_to_destroy);
        }
        other => panic!("{other:?}"),
    }
    // Nothing else moves while it waits.
    assert_eq!(
        m.proceed(),
        Err(WizardError::Blocked(
            "Answer the confirmation above first.".into()
        ))
    );
    assert_eq!(m.go_to(Step::Setup), Err(WizardError::Pending));
    // Cancel keeps everything.
    m.cancel().unwrap();
    assert_eq!(m.furthest(), Step::Engrave);
    m.request_edit().unwrap();
    m.confirm().unwrap();
    assert_eq!(m.furthest(), Step::PeopleRoles);
    assert!(!m.draft().any_plate_engraved());
    assert_eq!(m.cancel(), Err(WizardError::NothingPending));
}

#[test]
fn abandon_is_for_drafts_and_confirmed() {
    let mut m = WizardModel::new(fx::resumed_draft());
    m.request_abandon().unwrap();
    assert_eq!(m.pending(), Some(&Pending::Abandon));
    assert!(!m.draft().abandon.is_empty());
    m.confirm().unwrap();
    assert_eq!(m.lifecycle(), Lifecycle::Abandoned);
    assert_eq!(m.go_to(Step::Setup), Err(WizardError::Closed));
    assert!(matches!(m.continue_verdict(), Verdict::Closed(_)));
}

#[test]
fn preset_and_taproot_at_step_1_only() {
    let mut m = WizardModel::new(fx::clean_draft());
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
    // Once step 1 is passed, a preset change is an edit (UI §8.2).
    m.go_to(Step::Setup).unwrap();
    assert_eq!(
        m.select_preset(Preset::OwnerHeir),
        Err(WizardError::NotHere)
    );
    m.request_edit().unwrap();
    m.select_preset(Preset::OwnerHeir).unwrap();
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
            "Plate mr1 card, copy 2 of setup FAM-2 is not shown as \"engraving completed\". The plate is spoiled, as the resume rule treats an interrupted engraving: destroy it and engrave it again."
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
    ] {
        for (i, s) in d.steps.iter().enumerate() {
            assert_eq!(s.step, Step::ALL[i], "{}", d.code);
        }
        assert_eq!(d.steps[0].entry, Verdict::Open);
    }
}
