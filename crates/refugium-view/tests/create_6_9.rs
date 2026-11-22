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

// ---- phase B: seams and helpers -------------------------------------------------

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use refugium_view::create::kits::TileKind;
use refugium_view::create::late::{
    self, EngraveRow, PlateSource, RangePicker, RangeState, WholeState,
};

/// The mk1 plate string of the plan's "Mutant values".
const FIXTURE: &str = "mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l";

/// A plate source that answers `plates` (the plan's seam for step 6's list).
#[derive(Debug)]
struct FixedPlates(Vec<String>);

impl PlateSource for FixedPlates {
    fn plates(&self, _card: &[String], _keys: &[String]) -> Result<Vec<String>, String> {
        Ok(self.0.clone())
    }
}

/// A plate source that returns an mr refusal.
#[derive(Debug)]
struct Refuses;

impl PlateSource for Refuses {
    fn plates(&self, _card: &[String], _keys: &[String]) -> Result<Vec<String>, String> {
        Err("mr: the keys do not belong to this card".to_owned())
    }
}

/// A picker that answers each pick from `picks` in turn (the last one again after that) and
/// counts its calls.
#[derive(Debug)]
struct SeqPicker {
    picks: Vec<(usize, usize)>,
    calls: AtomicUsize,
}

impl SeqPicker {
    fn new(picks: &[(usize, usize)]) -> Arc<SeqPicker> {
        Arc::new(SeqPicker {
            picks: picks.to_vec(),
            calls: AtomicUsize::new(0),
        })
    }
}

impl RangePicker for SeqPicker {
    fn pick(&self, _lo: usize, _hi: usize) -> (usize, usize) {
        let n = self.calls.fetch_add(1, Ordering::SeqCst);
        self.picks[n.min(self.picks.len() - 1)]
    }
}

/// A picker whose every call answers other positions than the one before.
#[derive(Debug, Default)]
struct StepPicker(AtomicUsize);

impl RangePicker for StepPicker {
    fn pick(&self, lo: usize, hi: usize) -> (usize, usize) {
        let n = self.0.fetch_add(1, Ordering::SeqCst);
        (lo + 1 + n, hi - n)
    }
}

/// Tick every row of step 6 but the label plate's.
fn tick_all(m: &mut CreateModel) {
    for r in m.engrave_rows() {
        m.set_engraved(r.kit, &r.string, true);
    }
}

/// Type every spot-check range of step 7 right.
fn match_every_range(m: &mut CreateModel) {
    for row in m.spot_rows() {
        for (i, rg) in row.ranges.iter().enumerate() {
            let want = late::range_chars(&row.string, rg.first);
            m.set_spot_range_text(row.kit, &row.string, i, &want);
        }
    }
}

/// Tick every closing line.
fn tick_closing(m: &mut CreateModel) {
    for r in m.closing_checklist().0 {
        m.set_closing_tick(&r.line, true);
    }
}

/// The preset example over `plates` with a fixed picker, every step 6 tick ticked and step 7
/// open; the row of the plate `FIXTURE`.
fn spot_model(picker: Arc<dyn RangePicker>) -> (CreateModel, EngraveRow) {
    let mut m = preset_minted();
    m.set_plate_source(Arc::new(FixedPlates(vec![
        format!("@0={FIXTURE}"),
        format!("@1={}", support::PLATE1),
    ])));
    m.set_range_picker(picker);
    tick_all(&mut m);
    assert!(m.open_step(7), "step 7 opens once step 6 is done");
    let row = m
        .engrave_rows()
        .into_iter()
        .find(|r| r.string == FIXTURE)
        .expect("the fixture plate is listed");
    (m, row)
}

// ---- phase B rows: step 6 ----------------------------------------------------------

#[test]
fn c69_rail_locked_reason() {
    let mut m = preset_minted();
    let rows = m.engrave_rows();
    assert_eq!(rows.len(), 6, "two cards and four key strings");
    // Nothing ticked, then all but one: step 7 stays locked with T-CE-40.
    assert!(!m.open_step(7));
    assert_eq!(m.rail()[6].reason.as_deref(), Some("Finish Engrave first."));
    for skip in 0..rows.len() {
        let mut m2 = m.clone();
        for (i, r) in rows.iter().enumerate() {
            if i != skip {
                m2.set_engraved(r.kit, &r.string, true);
            }
        }
        let rail = m2.rail();
        assert!(!rail[6].open, "step 7 is open with row {skip} unticked");
        assert_eq!(rail[6].reason.as_deref(), Some("Finish Engrave first."));
        assert!(!m2.open_step(7));
        assert_eq!(rail[5].status, RailStatus::None, "step 6 is not done");
    }
    // Every tick ticked: step 7 opens.
    tick_all(&mut m);
    let rail = m.rail();
    assert!(rail[6].open && rail[6].reason.is_none());
    assert_eq!(rail[5].status, RailStatus::Done);
    assert!(m.open_step(7));
}

#[test]
fn c69_engrave_label_optional() {
    use refugium_view::create::late::{LABEL_STRING, engrave_groups};
    // Build my own's real card, listed with root 1's label plate (the root fixture is the W2
    // sitting's; the list rule is the pure function's): the row is last in the Creator's
    // group, and step 6 is done with it unticked.
    let m = bmo_minted();
    let src = m.finish_source().expect("a card");
    let cards = m.step5().unwrap().cards;
    let plates = refugium_view::create::late::MrPlates;
    let groups = engrave_groups(&src, &cards, &plates, &[1]).unwrap();
    let creator = cards.iter().position(|c| c.role == "creator").unwrap();
    let rows = &groups[creator].rows;
    let last = rows.last().unwrap();
    assert!(last.label && last.string == LABEL_STRING, "{last:?}");
    assert_eq!(last.title, "Alice's kit, root 1's label plate");
    assert!(rows[..rows.len() - 1].iter().all(|r| !r.label));
    assert_eq!(rows.iter().filter(|r| r.label).count(), 1);
    assert_eq!(
        refugium_view::create::LABEL_OPTIONAL,
        "Optional: it can be engraved later."
    );
    let ticked: std::collections::BTreeSet<(usize, String)> = groups
        .iter()
        .flat_map(|g| &g.rows)
        .filter(|r| !r.label)
        .map(|r| (r.kit, r.string.clone()))
        .collect();
    assert!(
        late::rows_done(&groups, &ticked),
        "done with the label unticked"
    );
    let mut short = ticked.clone();
    let first = short.iter().next().cloned().unwrap();
    short.remove(&first);
    assert!(!late::rows_done(&groups, &short));
    // The kit lines of mr's label plate give the root numbers.
    let out = vec![
        "kit creator: label root 1's plate \"root 1\"".to_owned(),
        "kit heir1: other".to_owned(),
    ];
    assert_eq!(late::label_roots(&out), [1]);
}

#[test]
fn c69_engrave_rows_per_string() {
    let m = preset_minted();
    let groups = m.engrave_list().unwrap().unwrap();
    let titles: Vec<&str> = groups
        .iter()
        .flat_map(|g| &g.rows)
        .map(|r| r.title.as_str())
        .collect();
    assert_eq!(
        titles,
        [
            "Ann's kit, card string 1 of 1",
            "Ann's kit, key P, string 1 of 2",
            "Ann's kit, key P, string 2 of 2",
            "Ben's kit, card string 1 of 1",
            "Ben's kit, key B, string 1 of 2",
            "Ben's kit, key B, string 2 of 2",
        ]
    );
    // Seats 0 and 1 were typed as `[fingerprint/path]xpub` records: each row's string is a
    // plate string of `api::record_plates`, holding no `@`, `[` or space.
    let plates = mr_codec::api::record_plates(
        m.finish_source().unwrap().card,
        m.finish_source().unwrap().keys,
        refugium_view::create::NETWORK,
    )
    .unwrap();
    for r in groups.iter().flat_map(|g| &g.rows) {
        assert!(!r.string.contains(['@', '[', ' ']), "{:?}", r.string);
        if r.kind == TileKind::Key {
            assert!(
                plates
                    .iter()
                    .any(|p| p.split([' ', '=']).any(|s| s == r.string)),
                "{:?} is a plate string",
                r.string
            );
        }
    }
    // A whole-string entry of the first string with 0 differing shows T-CE-11.
    let (mut m, row) = spot_model(SeqPicker::new(&[(5, 17)]));
    let key = (row.kit, row.string.clone());
    m.set_spot_range_text(key.0, &key.1, 0, "aaaa");
    m.set_spot_range_text(key.0, &key.1, 0, "bbbb");
    m.set_spot_whole_text(key.0, &key.1, FIXTURE);
    let view = m
        .spot_rows()
        .into_iter()
        .find(|v| v.string == FIXTURE)
        .unwrap();
    assert!(view.matched);
    assert_eq!(view.whole, WholeState::Matched);
    assert_eq!(
        refugium_view::create::SPOT_MATCH,
        "Matches the plate Refugium Wallet made."
    );
}

#[test]
fn c69p_b_engrave_done() {
    let mut m = preset_minted();
    let rows = m.engrave_rows();
    for (i, r) in rows.iter().enumerate() {
        assert_eq!(r.tick_name(), format!("{}, Engraved", r.title));
        for s in &rows {
            m.set_engraved(s.kit, &s.string, true);
        }
        m.set_engraved(r.kit, &r.string, false);
        assert!(!m.engraved(r.kit, &r.string), "row {i}");
        assert!(!m.open_step(7), "one tick unticked: step 6 is not done");
    }
    tick_all(&mut m);
    assert!(m.rail()[5].status == RailStatus::Done);
}

#[test]
fn c69p_b_plates_refused() {
    let mut m = preset_minted();
    m.set_plate_source(Arc::new(Refuses));
    let refused = m.engrave_list().expect("a card");
    assert_eq!(
        refused.unwrap_err(),
        "mr: the keys do not belong to this card"
    );
    assert!(m.engrave_rows().is_empty());
    tick_all(&mut m);
    assert_eq!(m.rail()[5].status, RailStatus::None, "step 6 is not done");
    assert!(!m.rail()[6].open);
}

#[test]
fn c69p_b_heads() {
    use refugium_view::create as c;
    for (m, first) in [(preset_minted(), 6u8), (bmo_minted(), 7)] {
        assert_eq!(m.page_title(first), "Engrave");
        assert_eq!(m.page_intro(first), c::ENGRAVE_INTRO);
        assert_eq!(m.page_title(first + 1), "Closing sitting");
        assert_eq!(m.page_intro(first + 1), c::CLOSING_INTRO);
        assert_eq!(m.rail()[usize::from(first) - 1].title, "Engrave");
    }
    assert_eq!(
        c::ENGRAVE_INTRO,
        "Engrave every plate of every kit, then tick it here. Refugium Wallet does not engrave in this version: it keeps the list, so that no plate is missed."
    );
    assert_eq!(c::ENGRAVED, "Engraved");
    assert_eq!(
        c::ENGRAVE_SEED_NOTE,
        "Seed plates (MS1) are not listed: each is engraved where its seed is made."
    );
    assert_eq!(
        c::CLOSING_INTRO,
        "Check every plate before the first deposit: do each item of mr's closing checklist on your offline computer and tick it, then type back a few characters from each plate."
    );
    assert_eq!(c::CLOSING_LIST_HEADING, "mr's closing checklist");
    assert_eq!(c::CLOSING_DONE, "Done");
    assert_eq!(c::SPOT_HEADING, "Read back each plate");
    assert_eq!(
        c::SPOT_LEAD,
        "Read these characters from the steel, not from this screen. Refugium Wallet made these plates, so this reveals nothing new."
    );
    // A closing tick's accessible name is "<the line>, Done".
    let m = preset_minted();
    let (rows, _) = m.closing_checklist();
    assert!(!rows.is_empty());
    for r in rows {
        assert_eq!(r.tick_name, format!("{}, Done", r.line));
    }
}

// ---- phase B rows: step 7 ----------------------------------------------------------

#[test]
fn c69_closing_checklist_rows() {
    // The spec's rule on mr's own lines, computed here apart from the build.
    let stdout: Vec<String> = preset_minted()
        .minted()
        .unwrap()
        .panel
        .lines()
        .iter()
        .map(|l| l.text.clone())
        .collect();
    let at = stdout
        .iter()
        .position(|l| l == "closing checklist:")
        .unwrap();
    let all: Vec<String> = stdout[at + 1..]
        .iter()
        .take_while(|l| l.starts_with(' '))
        .filter_map(|l| l.strip_prefix("  - ").map(str::to_owned))
        .collect();
    let want: Vec<String> = all
        .iter()
        .filter(|l| {
            !(l.starts_with("before the first deposit to ")
                && l.contains("'s policy on a signer and check its first "))
        })
        .cloned()
        .collect();
    let mut m = preset_minted();
    let (rows, note) = m.closing_checklist();
    let got: Vec<&str> = rows.iter().map(|r| r.line.as_str()).collect();
    assert_eq!(got, want.iter().map(String::as_str).collect::<Vec<_>>());
    assert_eq!(note, all.len() != want.len());
    // The rule, on a card with two signer-screen lines: both are left out, T-CE-52 shows once.
    let sign = |k: u32| {
        format!(
            "  - before the first deposit to refuge {k}, register shape {k}'s policy on a signer and check its first `mr address --shape {k}` on the screen"
        )
    };
    let fixture = vec![
        "closing checklist:".to_owned(),
        "  - first".to_owned(),
        sign(1),
        "  - mentions a signer but is a row".to_owned(),
        sign(2),
        "    continuation, not a row".to_owned(),
        "  - last".to_owned(),
        "after".to_owned(),
        "  - not a row".to_owned(),
    ];
    let (rows, note) = late::closing_rows(&fixture);
    assert_eq!(rows, ["first", "mentions a signer but is a row", "last"]);
    assert!(note);
    assert_eq!(
        refugium_view::create::SIGNER_LINE_NOTE,
        "mr's line about registering on a signer and checking its first address is not listed: Register signers and First address do it."
    );
    // Step 7 is not done until each row is ticked, and every check is made.
    tick_all(&mut m);
    assert!(m.open_step(7));
    match_every_range(&mut m);
    assert!(!m.rail()[6].status.eq(&RailStatus::Done));
    let n = m.closing_checklist().0.len();
    for (i, r) in m.closing_checklist().0.iter().enumerate() {
        assert_eq!(m.rail()[6].status, RailStatus::None, "{i} of {n} ticked");
        m.set_closing_tick(&r.line, true);
    }
    assert_eq!(m.rail()[6].status, RailStatus::Done);
    assert!(m.open_step(8), "step 8 opens once step 7 is done");
}

#[test]
fn c69_spotcheck_match() {
    // The plan's mutant vectors: the range matcher.
    for (pos, typed, ok) in [
        (5, "pzry", true),
        (5, "PZ RY", true),
        (5, "pzryx", false),
        (5, "qpzr", false),
        (5, "zry9", false),
    ] {
        assert_eq!(late::range_matches(FIXTURE, pos, typed), ok, "{typed:?}");
    }
    assert_eq!(
        late::data_start(FIXTURE),
        4,
        "the data part starts at position 4"
    );
    // On the screen's model: a fixed picker answers position 5 and 17.
    let (mut m, row) = spot_model(SeqPicker::new(&[(5, 17)]));
    let view = m
        .spot_rows()
        .into_iter()
        .find(|v| v.string == FIXTURE)
        .unwrap();
    assert_eq!(view.ranges.len(), 2);
    assert_eq!((view.ranges[0].first, view.ranges[0].last), (5, 8));
    assert_eq!((view.ranges[1].first, view.ranges[1].last), (17, 20));
    assert_eq!(
        view.ranges[0].label,
        format!("{}: characters 5 to 8", row.title)
    );
    assert!(view.ranges[0].last < view.ranges[1].first, "no overlap");
    m.set_spot_range_text(row.kit, FIXTURE, 0, "PZ RY");
    let v = m
        .spot_rows()
        .into_iter()
        .find(|v| v.string == FIXTURE)
        .unwrap();
    assert_eq!(v.ranges[0].state, RangeState::Matched);
    assert_eq!(v.ranges[1].state, RangeState::Open);
    assert!(!v.matched);
    m.set_spot_range_text(row.kit, FIXTURE, 1, "dw0s");
    let v = m
        .spot_rows()
        .into_iter()
        .find(|v| v.string == FIXTURE)
        .unwrap();
    assert_eq!(late::range_chars(FIXTURE, 17), "dw0s");
    assert!(v.matched, "every range matched");
}

#[test]
fn c69_spotcheck_mismatch_twice() {
    let (mut m, row) = spot_model(SeqPicker::new(&[(5, 17)]));
    let view = |m: &CreateModel| {
        m.spot_rows()
            .into_iter()
            .find(|v| v.string == FIXTURE)
            .unwrap()
    };
    m.set_spot_range_text(row.kit, FIXTURE, 0, "aaaa");
    let v = view(&m);
    assert_eq!(v.ranges[0].state, RangeState::Differs, "T-CE-12");
    assert_eq!(v.whole_label, None);
    // A prefix or a longer text is no entry: nothing is counted.
    m.set_spot_range_text(row.kit, FIXTURE, 0, "aaa");
    m.set_spot_range_text(row.kit, FIXTURE, 0, "aaaaa");
    assert_eq!(view(&m).ranges[0].state, RangeState::Differs);
    m.set_spot_range_text(row.kit, FIXTURE, 0, "bbbb");
    let v = view(&m);
    assert_eq!(v.ranges[0].state, RangeState::DiffersTwice, "T-CE-13");
    assert_eq!(
        v.whole_label.as_deref(),
        Some(format!("{}, the whole plate", row.title).as_str())
    );
    // The other range is untouched, and the field stays editable: a match still counts.
    assert_eq!(v.ranges[1].state, RangeState::Open);
    m.set_spot_range_text(row.kit, FIXTURE, 0, "pzry");
    assert_eq!(view(&m).ranges[0].state, RangeState::Matched);
    assert_eq!(
        refugium_view::create::SPOT_DIFFERS,
        "These characters differ from the plate Refugium Wallet made. Read them again from the steel."
    );
    assert_eq!(
        refugium_view::create::SPOT_DIFFERS_TWICE,
        "They still differ. Type the whole plate as it is on the steel."
    );
}

/// Miss range 0 of the fixture row twice, so the whole-plate field shows.
fn miss_twice(m: &mut CreateModel, row: &EngraveRow) {
    m.set_spot_range_text(row.kit, FIXTURE, 0, "aaaa");
    m.set_spot_range_text(row.kit, FIXTURE, 0, "bbbb");
}

#[test]
fn c69_spotcheck_one_char() {
    let (mut m, row) = spot_model(Arc::new(StepPicker::default()));
    let before = m
        .spot_rows()
        .into_iter()
        .find(|v| v.string == FIXTURE)
        .unwrap();
    miss_twice(&mut m, &row);
    // The whole plate typed with one character changed.
    let mut typed: Vec<char> = FIXTURE.chars().collect();
    typed[10] = '0';
    let typed: String = typed.into_iter().collect();
    m.set_spot_whole_text(row.kit, FIXTURE, &typed);
    let v = m
        .spot_rows()
        .into_iter()
        .find(|v| v.string == FIXTURE)
        .unwrap();
    assert_eq!(
        v.misengraved.as_deref(),
        Some(
            format!(
                "One character differs: {} is misengraved. Destroy it, engrave it again, tick it again at Engrave, then check it here again.",
                row.title
            )
            .as_str()
        )
    );
    assert!(!m.engraved(row.kit, FIXTURE), "the step 6 tick is cleared");
    assert_eq!(m.rail()[5].status, RailStatus::Attention);
    assert_eq!(m.rail()[6].status, RailStatus::Attention);
    // The block is reset with two NEW ranges, and step 7 no longer lists the row as matched.
    assert_ne!(
        v.ranges
            .iter()
            .map(|r| (r.first, r.last))
            .collect::<Vec<_>>(),
        before
            .ranges
            .iter()
            .map(|r| (r.first, r.last))
            .collect::<Vec<_>>()
    );
    assert_eq!(v.ranges[0].state, RangeState::Open);
    assert!(!v.matched);
    // Ticking the row again at Engrave ends the attention.
    m.set_engraved(row.kit, FIXTURE, true);
    assert_eq!(m.rail()[5].status, RailStatus::Done);
    assert!(
        m.spot_rows()
            .into_iter()
            .find(|v| v.string == FIXTURE)
            .unwrap()
            .misengraved
            .is_none()
    );
}

#[test]
fn c69_spotcheck_many_chars() {
    // The plan's whole-plate vectors.
    for (typed, n) in [
        (FIXTURE.to_owned(), 0),
        (FIXTURE[..FIXTURE.len() - 1].to_owned(), 1),
        (format!("{FIXTURE}q"), 1),
        (FIXTURE.to_uppercase(), 0),
        (format!("{}q", &FIXTURE[..FIXTURE.len() - 2]), 2),
        (format!("{}b7q", &FIXTURE[..FIXTURE.len() - 3]), 2),
    ] {
        assert_eq!(late::whole_diff(FIXTURE, &typed), n, "{typed:?}");
    }
    assert_eq!(
        late::whole_diff(FIXTURE, "mk1 qpzry9x8gf2tvdw0s3jn54khce6mua7l"),
        0
    );
    let (mut m, row) = spot_model(SeqPicker::new(&[(5, 17)]));
    miss_twice(&mut m, &row);
    // Two characters changed: T-CE-16 with N = 2, the tick stays, the block stays.
    let mut typed: Vec<char> = FIXTURE.chars().collect();
    typed[10] = '0';
    typed[11] = '0';
    let typed: String = typed.into_iter().collect();
    m.set_spot_whole_text(row.kit, FIXTURE, &typed);
    let v = m
        .spot_rows()
        .into_iter()
        .find(|v| v.string == FIXTURE)
        .unwrap();
    assert_eq!(v.whole, WholeState::Differs(2));
    assert!(m.engraved(row.kit, FIXTURE), "the step 6 tick stays");
    assert_eq!(m.rail()[5].status, RailStatus::Done);
    assert!(v.misengraved.is_none());
    assert_eq!(
        refugium_view::create::SPOT_MANY_CHARS,
        "<N> characters differ from the plate Refugium Wallet made. Check that this is <plate title>, then type it again. Make no deposit until every plate matches."
    );
    // A text one character longer than the plate with the rest equal counts as 1 differing.
    m.set_spot_whole_text(row.kit, FIXTURE, &format!("{FIXTURE}q"));
    assert!(
        m.spot_rows()
            .into_iter()
            .find(|v| v.string == FIXTURE)
            .unwrap()
            .misengraved
            .is_some()
    );
    // A text shorter than the plate is not judged.
    let (mut m, row) = spot_model(SeqPicker::new(&[(5, 17)]));
    miss_twice(&mut m, &row);
    m.set_spot_whole_text(row.kit, FIXTURE, &FIXTURE[..FIXTURE.len() - 1]);
    let v = m
        .spot_rows()
        .into_iter()
        .find(|v| v.string == FIXTURE)
        .unwrap();
    assert_eq!(v.whole, WholeState::Open);
    assert!(v.misengraved.is_none() && m.engraved(row.kit, FIXTURE));
}

#[test]
fn c69_closing_done_needs_exchange() {
    // Part 2 and Part 3 done and the exchange complete: done; the exchange is the third leg.
    assert!(late::closing_is_done(true, true, true));
    assert!(!late::closing_is_done(true, true, false), "no account kept");
    assert!(!late::closing_is_done(true, false, true));
    assert!(!late::closing_is_done(false, true, true));
    // A Build my own card with no phone wallet planned has its exchange complete: step 8 is
    // done with every tick and check.
    let mut m = bmo_minted();
    assert!(m.exchange_complete());
    tick_all(&mut m);
    assert!(m.open_step(8));
    match_every_range(&mut m);
    tick_closing(&mut m);
    assert_eq!(m.rail()[7].status, RailStatus::Done);
}

#[test]
fn c69p_b_spot_ranges() {
    let picker = SeqPicker::new(&[(5, 17)]);
    let (mut m, _row) = spot_model(picker.clone());
    let n = picker.calls.load(Ordering::SeqCst);
    assert!(n > 0, "the ranges were picked when step 7 opened");
    let first = m.spot_rows();
    // Reopening step 7 gives the same ranges and no pick.
    assert!(m.open_step(6));
    assert!(m.open_step(7));
    assert_eq!(picker.calls.load(Ordering::SeqCst), n);
    let again = m.spot_rows();
    let ranges = |v: &[late::SpotRowView]| -> Vec<Vec<(usize, usize)>> {
        v.iter()
            .map(|r| r.ranges.iter().map(|g| (g.first, g.last)).collect())
            .collect()
    };
    assert_eq!(ranges(&first), ranges(&again));
    // A new Mint gives a picker call again.
    let (mut node, sc) = connected(324_700);
    sc.reply(
        refugium_node::core::Method::GetBlockchainInfo,
        c69::tip_reply(324_700, u64::from(support::TIP_TIME)),
    );
    let mut core = sc.clone();
    c69::big(|| {
        m.mint(
            &mut node,
            &mut core,
            &c69::CLOCK,
            &refugium_view::create::RealApi,
        )
    })
    .unwrap();
    assert!(m.minted().is_some());
    m.set_plate_source(Arc::new(FixedPlates(vec![
        format!("@0={FIXTURE}"),
        format!("@1={}", support::PLATE1),
    ])));
    tick_all(&mut m);
    assert!(m.open_step(7));
    assert!(
        picker.calls.load(Ordering::SeqCst) > n,
        "a new Mint picks again"
    );
    // The W2-V-01 warnings of a Build my own card are the same list at step 8 as at step 5.
    let mut b = bmo_minted();
    let warnings = b.plate_warnings();
    tick_all(&mut b);
    assert!(b.open_step(8));
    assert_eq!(b.plate_warnings(), warnings);
}

#[test]
fn c69p_b_step_record_replaced() {
    use refugium_view::saveload::file::KNOWN_KINDS;
    // The kind is one a save replaces (C9-20 item 6, E-C8: a Create-made setup holds one).
    assert!(KNOWN_KINDS.contains(&0x000D), "0x000D is a known kind");
    // The record carries every field; C and D's are at their defaults before steps 8 and 9.
    let mut m = preset_minted();
    let rows = m.engrave_rows();
    let rec: serde_json::Value =
        serde_json::from_slice(&m.step_record().unwrap().to_bytes()).unwrap();
    assert_eq!(
        rec,
        serde_json::json!({
            "v": 1, "engraved": [], "closing": [], "spot": [], "k": 0, "e": null,
            "tip": null, "seats": [], "first_address": false, "live": false
        })
    );
    // Ticks and a spot block show in it, and it reads back to the same record.
    m.set_range_picker(Arc::new(StepPicker::default()));
    tick_all(&mut m);
    assert!(m.open_step(7));
    let want = m.step_record().unwrap();
    let rec: serde_json::Value = serde_json::from_slice(&want.to_bytes()).unwrap();
    assert_eq!(rec["engraved"].as_array().unwrap().len(), rows.len());
    assert_eq!(rec["engraved"][0][0], 0);
    assert_eq!(rec["spot"].as_array().unwrap().len(), rows.len());
    let first = &rec["spot"][0];
    assert!(first["kit"].is_u64() && first["string"].is_string());
    assert_eq!(first["ranges"].as_array().unwrap().len(), 2);
    assert_eq!(first["misses"], serde_json::json!([0, 0]));
    assert_eq!(first["matched"], false);
    assert_eq!(late::StepRecord::from_bytes(&want.to_bytes()), Some(want));
    // Bytes that do not parse are not a record.
    assert_eq!(late::StepRecord::from_bytes(b"{\"v\":2}"), None);
    assert_eq!(late::StepRecord::from_bytes(b"not json"), None);
}
