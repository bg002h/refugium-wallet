//! The create wizard on Slint's testing backend (addendum G-19; plan U3 and lane
//! U's Done-when). The rules live in refugium-view's wizard model; these check
//! that the screen renders its verdicts and forwards the user's actions.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::ui::{AppWindow, Route, ShellBridge, WizardBridge};
use mr_gui::{shell, wizard};
use refugium_view::fixtures::{self, wizard as fx};
use refugium_view::wizard::{DraftStore, Step, texts};
use slint::{ComponentHandle, Model};

fn app() -> AppWindow {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_no_event_loop);
    let app = AppWindow::new().unwrap();
    // Tall enough that no control is scrolled out of the testing API's view
    // (it skips elements a Flickable clips away).
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 4000.0));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(refugium_node::fake::ScriptedCore::new().factory()),
        std::rc::Rc::new(mr_gui::clock::InstantClock::new()),
    ));
    app.show().unwrap();
    app.invoke_open_profile(0);
    by_label(&app, "New setup").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::CreateWizard);
    app
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

fn step(app: &AppWindow) -> i32 {
    app.global::<WizardBridge>().get_step()
}

/// The primary action, found by its role and its label.
fn primary(app: &AppWindow, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(app, label)
        .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .unwrap_or_else(|| panic!("no button {label:?}"))
}

fn press(app: &AppWindow, label: &str) {
    primary(app, label).invoke_accessible_default_action();
}

#[test]
fn clean_preset_walks_steps_1_to_9() {
    let app = app();
    let want = [
        (1, "Continue to people", "Who can spend, and when?"),
        (2, "Continue", "Who holds what?"),
        (3, "Continue", "Make the seeds"),
        (4, "Mint", "Check and mint"),
        (5, "Continue", "Plate plan"),
        (6, "Continue", "Engrave the public plates"),
        (7, "Continue", "Closing sitting"),
        (8, "Continue", "Register signers"),
        (9, "Finish", "First address"),
    ];
    for (n, action, heading) in want {
        assert_eq!(step(&app), n);
        assert!(has_label(&app, heading), "step {n}: {heading}");
        // The kicker shows the mockup's numeral, and is spoken in Arabic as the
        // rail says it (review GUI-M1-R2-B N3).
        let roman = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"][n as usize - 1];
        assert_eq!(
            app.global::<WizardBridge>().get_step_kicker(),
            format!("STEP {roman} OF IX")
        );
        assert!(has_label(&app, &format!("Step {n} of 9")));
        let b = primary(&app, action);
        assert_eq!(b.accessible_enabled(), Some(true), "step {n}");
        b.invoke_accessible_default_action();
    }
    // Finish leaves for the Overview; opening the wizard again starts afresh.
    assert_eq!(route(&app), Route::Overview);
    by_label(&app, "New setup").invoke_accessible_default_action();
    assert_eq!(step(&app), 1);
}

#[test]
fn rail_names_every_step_and_its_state() {
    let app = app();
    press(&app, "Continue to people");
    for label in [
        "Step 1, Setup, done",
        "Step 2, People and roles, current step",
        "Step 3, Seeds and keys, not reached yet",
        "Step 9, First address, not reached yet",
    ] {
        assert!(has_label(&app, label), "{label}");
    }
    // A done step is a tab the user can go back to; an unreached one is text.
    let done = by_label(&app, "Step 1, Setup, done");
    assert_eq!(done.accessible_role(), Some(AccessibleRole::Tab));
    assert_eq!(
        by_label(&app, "Step 3, Seeds and keys, not reached yet").accessible_role(),
        Some(AccessibleRole::Text)
    );
    assert_eq!(
        by_label(&app, "Step 2, People and roles, current step").accessible_item_selected(),
        Some(true)
    );
    done.invoke_accessible_default_action();
    assert_eq!(step(&app), 1);
    assert!(has_label(&app, "Step 2, People and roles, reached"));
}

#[test]
fn refusals_block_progress_with_the_reason_in_text() {
    let app = app();
    wizard::load(&app, fx::refusals_draft(), &fx::store_clean());
    press(&app, "Continue to people");
    assert_eq!(step(&app), 2);
    let d = fx::refusals_draft();
    for r in &d.steps[1].refusals {
        let label = format!("REFUSED BY {}: {}", r.source.label(), r.text);
        assert!(has_label(&app, &label), "{label}");
    }
    let reason = "3 refusals above stand: each needs its own fix before you go on.";
    let b = primary(&app, "Continue");
    assert_eq!(b.accessible_enabled(), Some(false));
    assert_eq!(b.accessible_description().unwrap(), reason);
    assert!(has_label(&app, &format!("Continue is disabled: {reason}")));
    b.invoke_accessible_default_action();
    assert_eq!(step(&app), 2);
    // No override anywhere (UI §10.2), Advanced included.
    by_label(&app, "Advanced").invoke_accessible_default_action();
    assert!(
        !common::dump(&app)
            .iter()
            .any(|n| n.label.starts_with("Consent"))
    );
}

#[test]
fn a_consent_is_offered_in_advanced_only() {
    let app = app();
    wizard::load(&app, fx::override_draft(), &fx::store_clean());
    press(&app, "Continue to people");
    assert!(has_label(&app, texts::CONSENT_IN_ADVANCED));
    assert!(!has_label(&app, "Consent: --accept-12-word E"));
    by_label(&app, "Advanced").invoke_accessible_default_action();
    assert_eq!(
        by_label(&app, "Advanced").accessible_item_selected(),
        Some(true)
    );
    press(&app, "Consent: --accept-12-word E");
    assert_eq!(primary(&app, "Continue").accessible_enabled(), Some(true));
    // The consent stays listed with what it answered, and can be withdrawn
    // (review GUI-M1-R2-B M5).
    let d = fx::override_draft();
    let text = &d.steps[1].refusals[0].text;
    assert!(has_label(
        &app,
        &format!("Consented: --accept-12-word E: {text}")
    ));
    press(&app, "Withdraw");
    assert_eq!(primary(&app, "Continue").accessible_enabled(), Some(false));
    press(&app, "Consent: --accept-12-word E");
    press(&app, "Continue");
    press(&app, "Continue");
    assert_eq!(step(&app), 4);
    // Step 4's device refusal goes back to step 2, named as spoken: Arabic
    // (owner decision 2026-10-06: "say 'Step 2' wherever text is spoken").
    assert!(!has_label(&app, "Back to step II, People and roles"));
    press(&app, "Back to step 2, People and roles");
    assert_eq!(step(&app), 2);
}

/// The rail item whose label starts with `prefix`, whatever its state.
fn rail_item(app: &AppWindow, prefix: &str) -> ElementHandle {
    let label = common::dump(app)
        .into_iter()
        .map(|n| n.label)
        .find(|l| l.starts_with(prefix))
        .unwrap_or_else(|| panic!("no rail item {prefix:?}"));
    by_label(app, &label)
}

#[test]
fn the_rail_never_passes_a_withdrawn_consents_refusal() {
    // Review GUI-M1-R3 I1: consent at step 2, go on to step 3, come back,
    // withdraw: the refusal stands again and neither the rail nor Continue
    // gets past it.
    let app = app();
    wizard::load(&app, fx::override_draft(), &fx::store_clean());
    press(&app, "Continue to people");
    by_label(&app, "Advanced").invoke_accessible_default_action();
    press(&app, "Consent: --accept-12-word E");
    press(&app, "Continue");
    assert_eq!(step(&app), 3);
    rail_item(&app, "Step 2, People and roles").invoke_accessible_default_action();
    assert_eq!(step(&app), 2);
    press(&app, "Withdraw");
    assert_eq!(primary(&app, "Continue").accessible_enabled(), Some(false));
    rail_item(&app, "Step 3, Seeds and keys").invoke_accessible_default_action();
    assert_eq!(step(&app), 2);
    assert!(has_label(&app, "Step 3, Seeds and keys, not reached yet"));
    // Even a forwarded rail pick is refused by the model.
    app.global::<WizardBridge>().invoke_go_to(3);
    assert_eq!(step(&app), 2);
    press(&app, "Continue");
    assert_eq!(step(&app), 2);
}

#[test]
fn the_rail_speaks_the_models_reason_when_it_refuses_a_step() {
    // Owner decision 2026-10-06 (card, 16:19Z): "give the rail a spoken
    // reason". A rail step it cannot take carries, as its accessible
    // description, the reason the model answers: for a step past a standing
    // refusal, the same words as Continue's.
    let app = app();
    let mut d = fx::override_draft();
    d.resume_at = Some(Step::SeedsKeys);
    d.reached = Some(Step::SeedsKeys);
    wizard::load(&app, d, &fx::store_clean());
    assert_eq!(step(&app), 3);
    let continue_reason = primary(&app, "Continue").accessible_description().unwrap();
    assert!(
        continue_reason.starts_with("Step 2, People and roles,"),
        "{continue_reason}"
    );
    rail_item(&app, "Step 1, Setup").invoke_accessible_default_action();
    assert_eq!(step(&app), 1);
    // A step it can take, and the current step, carry no reason.
    for prefix in ["Step 1, Setup", "Step 2, People and roles"] {
        assert_eq!(
            rail_item(&app, prefix)
                .accessible_description()
                .unwrap_or_default(),
            "",
            "{prefix}"
        );
    }
    // Past the standing refusal: the model's reason, Continue's words.
    let blocked = by_label(&app, "Step 3, Seeds and keys, reached");
    assert_eq!(blocked.accessible_role(), Some(AccessibleRole::Text));
    assert_eq!(blocked.accessible_description().unwrap(), continue_reason);
    blocked.invoke_accessible_default_action();
    assert_eq!(step(&app), 1);
    // Not reached yet: says so, in Arabic.
    assert_eq!(
        by_label(&app, "Step 4, Check and mint, not reached yet")
            .accessible_description()
            .unwrap(),
        texts::fill(
            texts::NOT_REACHED,
            &[("<n>", "4"), ("<step>", "Check and mint")]
        )
    );
    // The revisit announcement names the step in Arabic too.
    assert!(has_label(
        &app,
        &format!("REVISITING: {}", texts::revisiting(Step::Setup))
    ));
    assert!(has_label(
        &app,
        "REVISITING: You are back at step 1. Later steps stay as they are unless you change this one."
    ));
    // No Roman numeral anywhere a screen reader speaks a step.
    for n in common::dump(&app) {
        for t in [&n.label, &n.description] {
            assert!(!names_a_roman_step(t), "{t}");
        }
    }
}

/// Whether `t` says "step" followed by a Roman numeral.
fn names_a_roman_step(t: &str) -> bool {
    let words: Vec<&str> = t
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    words.windows(2).any(|w| {
        w[0].eq_ignore_ascii_case("step") && w[1].chars().all(|c| matches!(c, 'I' | 'V' | 'X'))
    })
}

#[test]
fn advanced_shows_the_slot_table_and_taproot() {
    let app = app();
    let classic = "classic, with `--reorder-slot` where mr requires it, or edited rows";
    assert!(!has_label(&app, classic));
    // The card is spoken with mr's description and its paths (review I3, N4).
    assert!(
        common::dump(&app).iter().any(|n| n.label.starts_with(
            "Owner and heir (owner-heir). the owner spends any time, the heir after the epoch deadline. You: any time; Your heir: from block 1,260,000, estimated between "
        )),
        "{:#?}",
        common::dump(&app)
    );
    by_label(&app, "Advanced").invoke_accessible_default_action();
    assert!(has_label(&app, classic));
    press(&app, "Use taproot (-tr)");
    assert!(
        common::dump(&app)
            .iter()
            .any(|n| n.label.starts_with("Owner and heir (owner-heir-tr)"))
    );
    // Manual shows the template, not the presets.
    by_label(&app, "Manual").invoke_accessible_default_action();
    assert!(!app.global::<WizardBridge>().get_show_presets());
    assert!(app.global::<WizardBridge>().get_show_template());
}

#[test]
fn picking_a_preset_selects_it_and_shows_its_own_notes() {
    let app = app();
    let label = common::dump(&app)
        .into_iter()
        .find(|n| {
            n.label
                .starts_with("3-of-5 and two heirs (3of5-2heirs). 3-of-5, or heir 1")
        })
        .unwrap()
        .label;
    let card = by_label(&app, &label);
    assert_eq!(card.accessible_role(), Some(AccessibleRole::RadioButton));
    assert_eq!(card.accessible_checked(), Some(false));
    // Review GUI-M1-R2-B I2: owner-heir shows only the privacy note.
    assert!(has_label(&app, &format!("mr: {}", fx::MR_PRESET_PRIVACY)));
    assert!(!has_label(&app, &format!("mr: {}", fx::MR_HEIR1_DUTY)));
    card.invoke_accessible_default_action();
    assert_eq!(by_label(&app, &label).accessible_checked(), Some(true));
    let presets = app.global::<WizardBridge>().get_presets();
    assert_eq!(presets.iter().filter(|p| p.selected).count(), 1);
    // The selected 3-of-5's duty and mr's to-deadline alternative (I2).
    assert!(has_label(&app, &format!("mr: {}", fx::MR_HEIR1_DUTY)));
    assert!(has_label(
        &app,
        &format!("mr: {}", fx::mr_to_deadline_alternative())
    ));
}

#[test]
fn resume_shows_its_step_and_the_closed_gate() {
    let app = app();
    wizard::load(
        &app,
        fx::resumed_draft(),
        &fx::store_with_unfinished_plate(),
    );
    assert_eq!(step(&app), 6);
    // Spoken, so Arabic (owner decision 2026-10-06).
    assert!(has_label(&app, "RESUMED: Resumed at step 6, Engrave."));
    assert!(!has_label(&app, "RESUMED: Resumed at step VI, Engrave."));
    let b = primary(&app, "Continue");
    assert_eq!(b.accessible_enabled(), Some(false));
    assert_eq!(b.accessible_description().unwrap(), fx::GATE_STEP7);
}

#[test]
fn edit_after_engraving_shows_its_cost_once_made() {
    // UI §8.2 (review GUI-M1-R2-B I5): the change is made, then A9's answer
    // for it is listed: plates to destroy, seeds to export again, the policy
    // sitting and the registrations to delete. The safe choice is primary.
    let app = app();
    wizard::load(&app, fx::resumed_draft(), &DraftStore::default());
    by_label(&app, "Step 2, People and roles, done").invoke_accessible_default_action();
    assert!(!app.global::<WizardBridge>().get_confirming());
    press(&app, "Change this step");
    assert!(has_label(
        &app,
        &format!("{}: {}", texts::EDIT_TITLE, texts::EDIT_NOTE)
    ));
    for l in [
        "Needs you: Destroy plate mr1 card, copy 1",
        "Needs you: Destroy plate mr1 card, copy 2",
        "Needs you: Export again or sit again: seed B, for seat @1",
        &format!("Needs you: {}", texts::EDIT_POLICY_SITTING),
        "Needs you: Delete on its device: Coldcard 1: the draft registration of member (0, 0)",
    ] {
        assert!(has_label(&app, l), "{l}");
    }
    let confirm = app.global::<WizardBridge>().get_confirm();
    assert!(confirm.safe_primary);
    assert_eq!(confirm.cancel_label, texts::KEEP_EVERYTHING);
    // "Keep everything" undoes it.
    press(&app, texts::KEEP_EVERYTHING);
    assert!(!app.global::<WizardBridge>().get_confirming());
    assert!(has_label(&app, "Step 6, Engrave, reached"));
    press(&app, "Change this step");
    press(&app, texts::EDIT_CONFIRM);
    assert!(!app.global::<WizardBridge>().get_confirming());
    assert!(has_label(&app, "Step 3, Seeds and keys, not reached yet"));
}

#[test]
fn a_setup_resumed_after_registering_is_read_only() {
    // Review GUI-M1-R2-B I4: live is A9's field; no abandon, no edit, no back.
    let app = app();
    wizard::load(&app, fx::registered_at_8_draft(), &DraftStore::default());
    assert_eq!(step(&app), 8);
    assert!(has_label(
        &app,
        &format!("READ-ONLY: {}", texts::LIVE_READ_ONLY)
    ));
    assert!(!has_label(&app, "Abandon this draft"));
    assert!(!has_label(&app, "Change this step"));
    assert!(!has_label(&app, "Back"));
}

#[test]
fn mint_has_its_own_gate_with_the_letter_named() {
    // Review GUI-M1-R2-B M8.
    let app = app();
    wizard::load(&app, fx::mint_waiting_draft(), &DraftStore::default());
    for a in ["Continue to people", "Continue", "Continue"] {
        press(&app, a);
    }
    let b = primary(&app, "Mint");
    assert_eq!(b.accessible_enabled(), Some(false));
    assert_eq!(b.accessible_description().unwrap(), fx::MINT_WAITS);
}

#[test]
fn abandon_lists_every_copy_then_leaves() {
    let app = app();
    wizard::load(&app, fx::resumed_draft(), &fx::store_clean());
    press(&app, "Abandon this draft");
    assert!(app.global::<WizardBridge>().get_confirming());
    assert!(has_label(
        &app,
        "Needs you: ms1 plate A: keep plate A: it serves FAM-1"
    ));
    // The confirm button shares the label; the one in the card is the amber one.
    let buttons: Vec<_> = ElementHandle::find_by_accessible_label(&app, texts::ABANDON_CONFIRM)
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .collect();
    assert_eq!(
        buttons.len(),
        1,
        "the footer's abandon hides while it is asked"
    );
    buttons[0].invoke_accessible_default_action();
    assert_eq!(route(&app), Route::Overview);
}

#[test]
fn a_live_setup_is_read_only() {
    let app = app();
    for a in [
        "Continue to people",
        "Continue",
        "Continue",
        "Mint",
        "Continue",
        "Continue",
        "Continue",
        "Continue",
    ] {
        press(&app, a);
    }
    assert_eq!(step(&app), 9);
    assert!(has_label(
        &app,
        &format!("READ-ONLY: {}", texts::LIVE_READ_ONLY)
    ));
    assert!(has_label(&app, "Step 1, Setup, done"));
    assert_eq!(
        by_label(&app, "Step 1, Setup, done").accessible_role(),
        Some(AccessibleRole::Text)
    );
    // The rail says why it will not go back (owner decision 2026-10-06).
    assert_eq!(
        by_label(&app, "Step 1, Setup, done")
            .accessible_description()
            .unwrap(),
        texts::LIVE_READ_ONLY
    );
    assert!(!has_label(&app, "Abandon this draft"));
    assert!(!has_label(&app, "Back"));
}

#[test]
fn leave_keeps_the_draft() {
    let app = app();
    press(&app, "Continue to people");
    press(&app, "Leave for now");
    assert_eq!(route(&app), Route::Overview);
    by_label(&app, "New setup").invoke_accessible_default_action();
    assert_eq!(step(&app), 2);
}

#[test]
fn secret_entry_is_a_marked_placeholder_never_a_text_field() {
    let app = app();
    for a in ["Continue to people", "Continue"] {
        press(&app, a);
    }
    assert_eq!(step(&app), 3);
    let p = by_label(
        &app,
        "Hot-seed field, placeholder: the secret widget (plan U1) is not built yet",
    );
    assert_eq!(p.accessible_role(), Some(AccessibleRole::Text));
    assert!(
        !common::dump(&app)
            .iter()
            .any(|n| n.role == AccessibleRole::TextInput)
    );
}

#[test]
fn next_start_guidance_on_the_profile_that_stores_it() {
    // UI §10.3 (review GUI-M1-R2-B I9): the profile's stored record, not a
    // test's injected store: opening "Testnet practice" shows it in the
    // wizard; the mainnet profile, which stores none, shows none.
    let text = texts::plate_guidance("FAM-2", "mr1 card, copy 2");
    let app = app();
    assert!(
        !common::dump(&app)
            .iter()
            .any(|n| n.label.starts_with("WORK IN PROGRESS"))
    );
    by_label(&app, "Switch profile").invoke_accessible_default_action();
    app.invoke_open_profile(2);
    by_label(&app, "New setup").invoke_accessible_default_action();
    assert!(has_label(&app, &format!("WORK IN PROGRESS: {text}")));
    // The draft follows the profile's unit (review M2).
    let d = fx::clean_draft_for("tBTC");
    assert!(d.steps[8].sections[2].lines[1].text.ends_with("tBTC"));
}

#[test]
fn next_start_guidance_with_an_unfinished_plate_and_none_without() {
    // Plan U3 Done-when (RC28-M4): the app restarted with a plate not marked
    // "engraving completed" shows UI §10.3's guidance; with none, none.
    let text = texts::plate_guidance("FAM-2", "mr1 card, copy 2");
    let app = app();
    wizard::load(&app, fx::clean_draft(), &fx::store_with_unfinished_plate());
    assert!(has_label(&app, &format!("WORK IN PROGRESS: {text}")));
    let app2 = self::app();
    wizard::load(&app2, fx::clean_draft(), &fx::store_clean());
    assert!(
        !common::dump(&app2)
            .iter()
            .any(|n| n.label.starts_with("WORK IN PROGRESS"))
    );
}
