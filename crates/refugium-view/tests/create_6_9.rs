//! Create steps 6 to 9 (the Create 6-9 spec and plan): the model rows.
//! Each test function carries its TRACE or plan row name. Fixtures are in `support/c69.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)]
#[path = "support/c69.rs"]
mod c69;
#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
#[allow(dead_code)]
mod support;

use c69::{bmo_minted, connected, preset_example, preset_minted};
use refugium_view::create::{CreateModel, RailStatus};

/// T-CE-40 for `step`.
fn locked(step: &str) -> String {
    format!("Finish {step} first.")
}

/// The first rail title before step `n` (1-based) whose status is not Done, before the
/// Minted card makes step 5 (preset) or step 6 (Build my own) count as done.
fn first_not_done_before(m: &CreateModel, n: usize) -> &'static str {
    m.rail()
        .iter()
        .take(n - 1)
        .find(|r| r.status != RailStatus::Done)
        .map(|r| r.title)
        .expect("a step before is not done")
}

// ---- phase A ------------------------------------------------------------------

#[test]
fn c69_step5_bar() {
    let (node, _sc) = connected(324_700);
    let mut m = preset_minted();
    assert!(m.open_step(5));
    let bar = m.action_bar(&node);
    let p = bar.primary.expect("a primary");
    assert_eq!(
        (p.label.as_str(), p.opens, p.enabled),
        ("Continue to Engrave", Some(6), true)
    );
    let s = bar
        .save_secondary
        .expect("the save button is the secondary");
    assert_eq!(
        (s.label.as_str(), s.opens, s.enabled),
        ("Save as text file…", None, true)
    );
    assert_eq!(bar.reason, None);
    // A change that clears the card closes step 5 (the model moves to step 4, where the primary
    // is Mint), so T-CE-41 cannot show on a bar of step 5: its text is pinned in `texts()`.
    let creator = m.participants()[0];
    m.set_name(creator, "Anne");
    assert!(m.minted().is_none(), "the edit cleared the Minted card");
    assert_eq!(m.current_step(), 4);
    assert!(!m.step_open(5) && !m.step_open(6));
    assert!(m.texts().iter().any(|t| t == "Mint the Refugium first."));
    let p = m.action_bar(&node).primary.expect("a primary");
    assert_eq!(p.label, "Mint");
}

#[test]
fn c69p_a_end_note_text_gone() {
    const Q5: &str = "Create ends here in this version";
    const Q6: &str = "Engraving, the closing sitting, signer registration";
    const Q7: &str = "Next, on the offline computer: engrave each plate";
    const T42: &str = "Next: engrave each plate, check each kit, register your signers and show the first address. Each is a step of its own, in the rail.";
    const T43: &str = "Engrave the Refugium plate and each kit's plates (Engrave), and do every item of the closing checklist (Closing sitting).";
    let preset = preset_minted();
    let bmo = bmo_minted();
    for m in [&preset, &bmo] {
        let dump = format!("{:?}", m.step5().expect("Minted"));
        assert!(!dump.contains(Q5), "no Q-5 text");
        assert!(!dump.contains(Q7), "no Q-7 text");
        let texts = m.texts().join("\n");
        assert!(!texts.contains(Q6), "no Q-6 text");
        assert!(!texts.contains(Q5), "no Q-5 text");
        assert_eq!(m.todo().last().map(String::as_str), Some(T43));
    }
    assert_eq!(preset.step5().unwrap().closing_line, None);
    assert_eq!(bmo.step5().unwrap().closing_line, Some(T42));
    for item in preset.rail().iter().chain(bmo.rail().iter()) {
        let r = item.reason.as_deref().unwrap_or_default();
        assert!(!r.contains(Q6), "no Q-6 reason on step {}", item.number);
    }
}

#[test]
fn c69p_a_numbering() {
    let preset = preset_minted();
    for n in 6u8..=9 {
        assert_eq!(preset.kicker(n), format!("STEP {n} OF 9"));
        assert_eq!(preset.kicker_spoken(n), format!("Step {n} of 9"));
    }
    let bmo = bmo_minted();
    for n in 7u8..=10 {
        assert_eq!(bmo.kicker(n), format!("STEP {n} OF 10"));
        assert_eq!(bmo.kicker_spoken(n), format!("Step {n} of 10"));
    }
    let titles: Vec<&str> = preset.rail().iter().skip(5).map(|r| r.title).collect();
    assert_eq!(
        titles,
        [
            "Engrave",
            "Closing sitting",
            "Register signers",
            "First address"
        ]
    );
    let titles: Vec<&str> = bmo.rail().iter().skip(6).map(|r| r.title).collect();
    assert_eq!(
        titles,
        [
            "Engrave",
            "Closing sitting",
            "Register signers",
            "First address"
        ]
    );
}

#[test]
fn c69p_a_rail_open_lock() {
    // A Minted preset: step 6 opens, steps 7 to 9 are locked by the first step before not done.
    let mut m = preset_minted();
    let rail = m.rail();
    assert!(rail[5].open, "step 6 opens with a Minted card");
    assert_eq!(rail[5].reason, None);
    for item in &rail[6..] {
        assert!(!item.open, "step {}", item.number);
        assert_eq!(item.reason.as_deref(), Some(locked("Engrave").as_str()));
    }
    for item in &rail[5..] {
        assert!(
            matches!(
                item.status,
                RailStatus::None | RailStatus::Done | RailStatus::Attention
            ),
            "step {}",
            item.number
        );
        assert_eq!(item.status, RailStatus::None, "nothing is done in A");
    }
    assert!(m.open_step(6));
    for n in 7..=9 {
        assert!(!m.open_step(n));
    }
    // No Minted card: step 6 is locked, naming the first step before it that is not done.
    let m = preset_example();
    let want = locked(first_not_done_before(&m, 6));
    let rail = m.rail();
    assert!(!rail[5].open);
    assert_eq!(rail[5].reason.as_deref(), Some(want.as_str()));
    assert_eq!(want, "Finish Check and mint first.");
    // Build my own: the same rule, one step later.
    let mut m = bmo_minted();
    let rail = m.rail();
    assert!(rail[6].open, "step 7 opens with a Minted card");
    for item in &rail[7..] {
        assert!(!item.open, "step {}", item.number);
        assert_eq!(item.reason.as_deref(), Some(locked("Engrave").as_str()));
    }
    assert!(m.open_step(7));
    assert!(!m.open_step(8));
}

#[test]
fn c69p_a_bar_steps_6_to_8() {
    let (node, _sc) = connected(324_700);
    let mut m = preset_minted();
    assert!(m.open_step(6));
    let bar = m.action_bar(&node);
    let b = bar.back.expect("a back button");
    assert_eq!(
        (b.label.as_str(), b.opens, b.enabled),
        ("Back to Plate plan", Some(5), true)
    );
    let p = bar.primary.expect("a primary");
    assert_eq!(
        (p.label.as_str(), p.opens, p.enabled),
        ("Continue to Closing sitting", Some(7), false)
    );
    assert_eq!(bar.reason.as_deref(), Some("Finish Engrave first."));
    let mut m = bmo_minted();
    assert!(m.open_step(7));
    let bar = m.action_bar(&node);
    let b = bar.back.expect("a back button");
    assert_eq!(
        (b.label.as_str(), b.opens, b.enabled),
        ("Back to Backup kits", Some(6), true)
    );
    let p = bar.primary.expect("a primary");
    assert_eq!(
        (p.label.as_str(), p.opens, p.enabled),
        ("Continue to Closing sitting", Some(8), false)
    );
    assert_eq!(bar.reason.as_deref(), Some("Finish Engrave first."));
}
