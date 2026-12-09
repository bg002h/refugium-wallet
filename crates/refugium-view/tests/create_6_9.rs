//! Create steps 6 to 9 (the Create 6-9 spec and plan): the model rows.
//! Each test function carries its TRACE or plan row name. Fixtures are in `support/c69.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/c69.rs"]
mod c69;
#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
#[allow(dead_code)]
mod support;

use c69::{bmo_minted, connected, preset_example, preset_minted};
use refugium_view::create::{CreateModel, RailStatus};

// ---- phase A ------------------------------------------------------------------

#[test]
fn c69_step_record_card_checked_legacy() {
    // A record written before the step 5 card check has no "card_checked" key: engraving had
    // begun (a step 6 tick) reads it as checked, since step 7 repeats the check; none reads it
    // as not checked.
    let mut m = preset_minted();
    m.set_card_checked(true);
    let r = m.step_record().unwrap();
    let mut v: serde_json::Value = serde_json::from_slice(&r.to_bytes()).unwrap();
    assert_eq!(v["card_checked"], serde_json::json!(true));
    v.as_object_mut().unwrap().remove("card_checked");
    let bytes = |v: &serde_json::Value| serde_json::to_vec(v).unwrap();
    assert!(
        !late::StepRecord::from_bytes(&bytes(&v))
            .unwrap()
            .card_checked
    );
    v["engraved"] = serde_json::json!([[0, "ms1x"]]);
    assert!(
        late::StepRecord::from_bytes(&bytes(&v))
            .unwrap()
            .card_checked
    );
    v["engraved"] = serde_json::json!([]);
    v["seeds"] = serde_json::json!([[0, "B"]]);
    assert!(
        late::StepRecord::from_bytes(&bytes(&v))
            .unwrap()
            .card_checked
    );
    // A record that has the key keeps it, and an opened item takes it.
    v["card_checked"] = serde_json::json!(false);
    let b = bytes(&v);
    assert!(!late::StepRecord::from_bytes(&b).unwrap().card_checked);
    m.apply_step_record(Some(&b));
    assert!(!m.step5().unwrap().card_check.unwrap().ticked);
    v["card_checked"] = serde_json::json!(true);
    m.apply_step_record(Some(&bytes(&v)));
    assert!(m.step5().unwrap().card_check.unwrap().ticked);
}

// ---- phase B: seams and helpers -------------------------------------------------

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use refugium_view::create::late::{self, EngraveRow, PlateSource, RangePicker};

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

/// A picker whose every call answers other positions than the one before.
#[derive(Debug, Default)]
struct StepPicker(AtomicUsize);

impl RangePicker for StepPicker {
    fn pick(&self, lo: usize, hi: usize) -> (usize, usize) {
        let n = self.0.fetch_add(1, Ordering::SeqCst);
        (lo + 1 + n, hi - n)
    }
}

/// Tick every counted row of Parts 1 and 3 of step 6 (and the label plate's) and choose T-KE-27.
fn tick_all(m: &mut CreateModel) {
    // Step 5's card check comes before any engraving (c69_step5_card_check).
    m.set_card_checked(true);
    for r in m.engrave_rows() {
        m.set_engraved(r.kit, &r.string, true);
    }
    for r in m.seed_rows() {
        m.set_seed_ticked(r.kit, &r.name, true);
    }
    m.set_end_choice(refugium_view::create::late::EndChoice::Wiped);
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
fn c69_engrave_label_optional() {
    use refugium_view::create::late::{LABEL_STRING, engrave_groups};
    // Build my own's real card, listed with root 1's label plate (the root fixture is the W2
    // sitting's; the list rule is the pure function's): the row is last in the Creator's
    // group, and step 6 is done with it unticked.
    let m = bmo_minted();
    let src = m.finish_source().expect("a card");
    let cards = m.step5().unwrap().cards;
    let plates = refugium_view::create::late::MrPlates;
    let groups = engrave_groups(&src, &cards, &plates, &[1], false).unwrap();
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
        .flat_map(|r| r.strings.iter().map(|s| (r.kit, s.clone())))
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

// ---- phase B rows: step 7 ----------------------------------------------------------

#[test]
fn c69_card_check_row() {
    // mr's card-check line (errata E101) is a Part 2 row like any other; mr's role table, from
    // its `role table (` line through its `from now on, in the stored numbering` line, shows
    // beside it, verbatim, and T-CE-53 says the check runs on the offline computer
    // (FOLLOWUP rw-mrgui-card-check-row).
    use mr_codec::guard::CARD_CHECK_HEAD;
    let stdout: Vec<String> = preset_minted()
        .minted()
        .unwrap()
        .panel
        .lines()
        .iter()
        .map(|l| l.text.clone())
        .collect();
    let first = stdout
        .iter()
        .position(|l| l.starts_with("role table ("))
        .expect("mr prints a role table");
    let last = first
        + stdout[first..]
            .iter()
            .position(|l| l.starts_with("from now on, in the stored numbering"))
            .expect("the role table ends with the stored --keys line");
    let table = &stdout[first..=last];
    let m = preset_minted();
    let (rows, _) = m.closing_checklist();
    let checks: Vec<_> = rows
        .iter()
        .filter(|r| r.line.starts_with(CARD_CHECK_HEAD))
        .collect();
    assert_eq!(checks.len(), 1, "one card-check row: {rows:?}");
    let row = checks[0];
    assert!(
        row.line
            .contains("`mr verify MR1_CARD --network signet --digest KIT_DIGEST`"),
        "{}",
        row.line
    );
    assert_eq!(row.role_table, table);
    assert_eq!(row.note, refugium_view::create::CARD_CHECK_NOTE);
    assert_eq!(
        refugium_view::create::CARD_CHECK_NOTE,
        "Do this check on the offline computer before you engrave any plate, and again at the closing step once every plate is engraved: if you made this card again because one was lost, run the `mr verify` command above there, with MR1_CARD this Mint's card (now, as this screen or the saved file shows it; at the closing step, from the steel) and KIT_DIGEST from the kit sheet of the lost card, made before this Mint, never the digest this Mint printed; otherwise, read mr's role table above against your plan."
    );
    for r in rows.iter().filter(|r| !r.line.starts_with(CARD_CHECK_HEAD)) {
        assert!(r.role_table.is_empty() && r.note.is_empty(), "{}", r.line);
    }
    // The rule, on fixtures: the table is cut from its first line through the `--keys` line;
    // with no such end line, nothing is shown.
    let fixture = |end: bool| {
        let mut v = vec![
            "before".to_owned(),
            "role table (@i, letter, fingerprint, pubkey, path, spending paths at (0, 0)):"
                .to_owned(),
            "  @0: letter B, …".to_owned(),
        ];
        if end {
            v.push(
                "from now on, in the stored numbering, for `mr verify` …: --keys \"@0=…\"".into(),
            );
        }
        v.push("after".to_owned());
        v
    };
    assert_eq!(late::role_table(&fixture(true)), fixture(true)[1..4]);
    assert!(late::role_table(&fixture(false)).is_empty());
    assert!(late::role_table(&["after".to_owned()]).is_empty());
    // A `--root` run is never a re-mint: its card-check line has no `mr verify` command, and the
    // row takes no T-CE-53 (the role table still shows beside it).
    let root = format!("{CARD_CHECK_HEAD}, {}", mr_codec::guard::CARD_CHECK_PLAN);
    assert_eq!(late::card_check_note(&root), "");
    assert_eq!(
        late::card_check_note(&row.line),
        refugium_view::create::CARD_CHECK_NOTE
    );
    assert_eq!(late::card_check_note("first"), "");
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

// ---- phase C rows: step 8 Register signers -------------------------------------------

use refugium_view::balance::{AddressApi, FirstEpoch, RealAddressApi};
use refugium_view::create as cr;
use std::sync::Mutex;

/// One recorded request of the epoch seam: shape, min_lead, tip height and time.
type EpochCall = (Option<usize>, u32, u32, u32);

/// An epoch seam that answers from a script (the last answer again once it is used up) and
/// records each request.
#[derive(Debug)]
struct EpochFake {
    answers: Mutex<Vec<FirstEpoch>>,
    log: Mutex<Vec<EpochCall>>,
}

impl EpochFake {
    fn new(answers: Vec<FirstEpoch>) -> Arc<EpochFake> {
        Arc::new(EpochFake {
            answers: Mutex::new(answers),
            log: Mutex::new(Vec::new()),
        })
    }
    fn calls(&self) -> Vec<EpochCall> {
        self.log.lock().unwrap().clone()
    }
}

impl AddressApi for EpochFake {
    fn address(
        &self,
        req: mr_codec::api::AddressRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Option<String>> {
        RealAddressApi.address(req, network, io)
    }

    fn first_receivable_epoch(
        &self,
        req: mr_codec::api::FirstReceivableEpochRequest,
        _network: mr_codec::api::Network,
        _io: &mut dyn mr_codec::api::Io,
    ) -> FirstEpoch {
        self.log
            .lock()
            .unwrap()
            .push((req.shape, req.min_lead, req.tip.height, req.tip.time));
        let mut a = self.answers.lock().unwrap();
        if a.len() > 1 {
            a.remove(0)
        } else {
            a[0].clone()
        }
    }
}

/// Steps 6 and 7 done on `m`, step 8 open.
fn open_step8(m: &mut CreateModel, fake: &Arc<EpochFake>) {
    m.set_epoch_api(fake.clone());
    m.set_range_picker(Arc::new(StepPicker::default()));
    tick_all(m);
    assert!(m.open_step(m.first_late_step() + 1));
    match_every_range(m);
    tick_closing(m);
    assert!(m.open_step(m.first_late_step() + 2), "step 8 opens");
}

fn preset_step8(answers: Vec<FirstEpoch>) -> (CreateModel, Arc<EpochFake>) {
    let fake = EpochFake::new(answers);
    let mut m = preset_minted();
    open_step8(&mut m, &fake);
    (m, fake)
}

fn name_of(m: &CreateModel, k: usize, e: u64) -> String {
    let set_id = m.finish_source().unwrap().set_id;
    format!("{}-r{k}e{e}s0", &set_id[..8])
}

#[test]
fn c69_register_rows() {
    let (m, _) = preset_step8(vec![FirstEpoch::Epoch(1)]);
    let v = m.register_view().unwrap();
    assert_eq!(v.seats.len(), m.seat_count());
    let names = m.seat_names();
    for (i, row) in v.seats.iter().enumerate() {
        assert_eq!(row.name, names[i], "in seat order");
        assert!(!row.held_by.is_empty(), "Held by");
        assert!(!row.registered && !row.refused, "none chosen at first");
        assert_eq!(row.registered_label, "Registered");
        assert_eq!(row.refused_label, "Refused");
    }
}

#[test]
fn c69_register_every_seat_line() {
    let (mut m, _) = preset_step8(vec![FirstEpoch::Epoch(1)]);
    let n = m.seat_count();
    assert!(n >= 2);
    for s in 0..n {
        assert_eq!(
            m.register_view().unwrap().seats_line,
            Some(cr::REGISTER_SEATS_LINE),
            "seats 0..{s} registered: the line stays"
        );
        m.set_seat_registration(s, Some(cr::Registration::Registered));
    }
    assert_eq!(m.register_view().unwrap().seats_line, None);
    assert_eq!(m.rail()[7].status, RailStatus::Done);
}

#[test]
fn c69_register_epoch_refused_at_mint_tip() {
    let (m, fake) = preset_step8(vec![FirstEpoch::Refused("mr: the tip is stale".to_owned())]);
    let v = m.register_view().unwrap();
    assert_eq!(v.answer.as_deref(), Some("mr: the tip is stale"));
    assert!(!v.file_enabled);
    assert_eq!(v.file_reason.as_deref(), Some("mr: the tip is stale"));
    let tip = m.mint_replay().unwrap().tip;
    assert_eq!(
        fake.calls(),
        vec![(None, 180, tip.blocks as u32, tip.mediantime as u32)]
    );
    // No epoch receivable: mr's answer is T-SD-10's text, and the button is off with it.
    let (m, _) = preset_step8(vec![FirstEpoch::None]);
    let v = m.register_view().unwrap();
    assert!(
        v.answer
            .as_deref()
            .is_some_and(|a| a.contains("takes deposits"))
    );
    assert!(!v.file_enabled);
}

#[test]
fn c69p_c_epoch_kept() {
    let (mut m, fake) = preset_step8(vec![FirstEpoch::Epoch(2)]);
    assert_eq!(fake.calls().len(), 1);
    // Leaving and reopening step 8 asks nothing more; e is kept.
    assert!(m.open_step(7));
    assert!(m.open_step(8));
    assert!(m.open_step(8));
    assert_eq!(fake.calls().len(), 1);
    assert_eq!(m.step_record().unwrap().e, Some(2));
    let tip = m.mint_replay().unwrap().tip;
    assert_eq!(
        m.step_record().unwrap().tip,
        Some((tip.blocks, tip.mediantime))
    );
}

#[test]
fn c69_register_refuge_choice_bmo() {
    let fake = EpochFake::new(vec![FirstEpoch::Epoch(1)]);
    let mut m = c69::bmo_two_refuges_minted();
    open_step8(&mut m, &fake);
    let v = m.register_view().unwrap();
    assert_eq!(v.refuges.len(), 2);
    assert!(v.refuges[0].chosen && !v.refuges[1].chosen);
    assert!(v.refuges.iter().all(|r| r.enabled));
    assert_eq!(v.name, name_of(&m, 0, 1));
    assert_eq!(fake.calls()[0].0, None, "shape 0 is asked as None");
    // Choosing refuge 1: its wallet line, rows cleared, its own epoch request at the kept tip.
    assert!(m.choose_refuge(1));
    let v = m.register_view().unwrap();
    assert!(!v.refuges[0].chosen && v.refuges[1].chosen);
    assert_eq!(v.name, name_of(&m, 1, 1));
    assert!(v.seats.iter().all(|r| !r.registered && !r.refused));
    assert_eq!(fake.calls()[1].0, Some(1));
    assert_eq!(fake.calls()[1].1, 180);
    // Once a seat is Registered the refuge radios are disabled.
    m.set_seat_registration(0, Some(cr::Registration::Registered));
    let v = m.register_view().unwrap();
    assert!(v.refuges.iter().all(|r| !r.enabled));
    assert!(!m.choose_refuge(0));
    // A one-refuge card and a preset show no refuge radios.
    let (m, _) = preset_step8(vec![FirstEpoch::Epoch(1)]);
    assert!(m.register_view().unwrap().refuges.is_empty());
}

#[test]
fn c69_register_offline_copy_tick() {
    let (mut m, _) = preset_step8(vec![FirstEpoch::Epoch(1)]);
    // Minted in this session: no tick, the file button enabled.
    let v = m.register_view().unwrap();
    assert_eq!(v.offline_tick, None);
    assert!(v.file_enabled);
    // The same card as an item opened from a save: unticked, T-CE-19 disabled with T-CE-50.
    let rec = m.step_record().unwrap().to_bytes();
    m.apply_step_record(Some(&rec));
    let v = m.register_view().unwrap();
    assert_eq!(v.offline_tick.as_ref().map(|t| t.ticked), Some(false));
    assert_eq!(
        v.offline_tick.as_ref().map(|t| t.label),
        Some("I opened the copy that never left this offline computer")
    );
    assert!(!v.file_enabled);
    assert_eq!(v.file_reason.as_deref(), Some(cr::OFFLINE_COPY_REASON));
    assert!(!v.tip_fields, "the tip fields wait for the tick too");
    m.set_offline_copy(true);
    let v = m.register_view().unwrap();
    assert!(v.file_enabled && v.tip_fields);
    // The tick is not saved: the record's bytes are the same either way.
    assert_eq!(m.step_record().unwrap().to_bytes(), rec);
    // The record applied again shows the tick unticked.
    m.apply_step_record(Some(&rec));
    assert_eq!(
        m.register_view().unwrap().offline_tick.map(|t| t.ticked),
        Some(false)
    );
    assert_eq!(
        cr::OFFLINE_COPY_REASON,
        "Tick that this is the copy that never left this computer."
    );
}

#[test]
fn c69_step_record_unparsable() {
    let mut m = preset_minted();
    m.set_epoch_api(EpochFake::new(vec![FirstEpoch::Epoch(1)]));
    m.apply_step_record(Some(b"not json"));
    assert!(m.is_live(), "a record that does not parse is read as live");
    for n in 6..=9u8 {
        assert_ne!(m.rail()[usize::from(n) - 1].status, RailStatus::Done);
    }
    // No record at all: nothing done and not live.
    m.apply_step_record(None);
    assert!(!m.is_live());
}

// ---- phase D rows: step 9 First address ------------------------------------------------

use refugium_node::node::Node;

/// Step 8 done on the preset example with the real epoch seam, and its node.
fn preset_step9() -> (CreateModel, Node, refugium_node::fake::ScriptedCore) {
    step9_of(preset_minted())
}

/// Register signers done on `m`, a Minted card, with the real epoch seam, and its node.
fn step9_of(mut m: CreateModel) -> (CreateModel, Node, refugium_node::fake::ScriptedCore) {
    tick_all(&mut m);
    assert!(m.open_step(m.first_late_step() + 1));
    match_every_range(&mut m);
    tick_closing(&mut m);
    assert!(m.open_step(m.first_late_step() + 2));
    for s in 0..m.seat_count() {
        m.set_seat_registration(s, Some(cr::Registration::Registered));
    }
    let step = m.first_address_step();
    assert!(
        m.open_step(step),
        "step {step} opens once Register signers is done"
    );
    let (node, sc) = connected(324_700);
    (m, node, sc)
}

#[test]
fn c69_register_typed_tip() {
    // Step 9 done before the tip is typed: a change of e clears T-CE-27 and step 9.
    let fake = EpochFake::new(vec![FirstEpoch::Epoch(0)]);
    let mut m = preset_minted();
    open_step8(&mut m, &fake);
    for s in 0..m.seat_count() {
        m.set_seat_registration(s, Some(cr::Registration::Registered));
    }
    assert!(m.open_step(9));
    // Step 9 is done by its tick, which needs an address shown: scripted Core, real mr.
    let (mut node, sc) = connected(324_700);
    let tip = m.mint_replay().unwrap().tip;
    // The job asks the epoch seam too: it answers 0 (e is still the first receivable epoch).
    // mr's address for wallet (0, 0) is what the scripted Core derives.
    let address = c69::expected_address(&m);
    c69::run_first_address(
        &mut m,
        &mut node,
        &sc,
        &address,
        (tip.blocks, tip.mediantime),
    );
    assert!(m.first_address_view(&node).unwrap().address.is_some());
    m.set_first_address_tick(true);
    assert!(m.first_address_ticked());
    assert_eq!(m.rail()[8].status, RailStatus::Done);
    // A later tip at which the seam answers e + 1: T-CE-27 is cleared, step 9 is not done, the
    // address is gone and a save writes "first_address":false.
    m.set_epoch_api(EpochFake::new(vec![FirstEpoch::Epoch(1)]));
    m.set_tip_text(
        &(tip.blocks + 100).to_string(),
        &(tip.mediantime + 5000).to_string(),
    );
    m.use_typed_tip();
    assert!(!m.first_address_ticked());
    assert_ne!(m.rail()[8].status, RailStatus::Done);
    assert_eq!(m.first_address_view(&node).unwrap().address, None);
    let rec: serde_json::Value =
        serde_json::from_slice(&m.step_record().unwrap().to_bytes()).unwrap();
    assert_eq!(rec["first_address"], false);
    assert_eq!(rec["e"], 1);
    // On an item opened from a save the tip fields show only once T-CE-47 is ticked.
    let bytes = m.step_record().unwrap().to_bytes();
    m.apply_step_record(Some(&bytes));
    assert!(!m.register_view().unwrap().tip_fields);
    m.set_offline_copy(true);
    assert!(m.register_view().unwrap().tip_fields);
}

/// Bug hunt 2026-11-25 wallet#1: a first-address job that ends after its model was replaced
/// (Close, open another setup, Continue) is dropped: another card's step 9 never shows the
/// address, and its tick is not accepted, even when the chosen wallet (k, e) is the same.
#[test]
fn c69p_d_first_address_of_another_card_dropped() {
    let (mut a, mut node, sc) = preset_step9();
    // Setup B: another card (the Build my own fixture), at its First address step with the
    // same wallet (0, 0).
    let (mut b, _node_b, _sc_b) = step9_of(bmo_minted());
    let (sa, sb) = (a.finish_source().unwrap(), b.finish_source().unwrap());
    assert_ne!(sa.digest, sb.digest, "two cards");
    assert_eq!(
        (a.step_record().unwrap().e, b.step_record().unwrap().e),
        (Some(0), Some(0)),
        "both at wallet e = 0"
    );
    let tip = a.mint_replay().unwrap().tip;
    let address = c69::expected_address(&a);
    let done = c69::first_address_done(
        &mut a,
        &mut node,
        &sc,
        &address,
        (tip.blocks, tip.mediantime),
    );
    // A's model is replaced by B's while the job runs; A's result lands on B.
    b.finish_first_address(&mut node, done);
    assert_eq!(node.running(), None, "the node's lock is given back");
    let v = b.first_address_view(&node).unwrap();
    assert_eq!(v.address, None, "A's address is not shown on B");
    assert!(!v.tick_shown);
    b.set_first_address_tick(true);
    assert!(
        !b.first_address_ticked(),
        "no tick for an address B never got"
    );
    // B's own job still lands on B.
    let tip_b = b.mint_replay().unwrap().tip;
    let address_b = c69::expected_address(&b);
    assert_ne!(address_b, address);
    c69::run_first_address(
        &mut b,
        &mut node,
        &sc,
        &address_b,
        (tip_b.blocks, tip_b.mediantime),
    );
    assert_eq!(
        b.first_address_view(&node).unwrap().address.as_deref(),
        Some(address_b.as_str())
    );
}

/// wallet#1: a result for a model of another generation is dropped, as `finish_mint` drops
/// one, even when that model holds the same card (here: the same setup typed again with one
/// more edit, so the same card at a later generation: names are not on the card).
#[test]
fn c69p_d_first_address_stale_generation_dropped() {
    let (mut a, mut node, sc) = preset_step9();
    let mut again = preset_example();
    let ann = again.participants()[0];
    again.set_name(ann, "Anna");
    again.set_name(ann, "Ann");
    c69::mint_now(&mut again);
    let (mut again, _node2, _sc2) = step9_of(again);
    assert_eq!(
        a.finish_source().unwrap().digest,
        again.finish_source().unwrap().digest,
        "the same card"
    );
    let tip = a.mint_replay().unwrap().tip;
    let address = c69::expected_address(&a);
    let done = c69::first_address_done(
        &mut a,
        &mut node,
        &sc,
        &address,
        (tip.blocks, tip.mediantime),
    );
    again.finish_first_address(&mut node, done);
    assert_eq!(node.running(), None, "the node's lock is given back");
    assert_eq!(again.first_address_view(&node).unwrap().address, None);
}

/// Bug hunt 2026-11-25 X3: at the mr-codec pin `api::record_plates` refuses a record whose
/// fingerprint no seat at its path declares (mnemonic-refugium 7ec17c9); the finish shows that
/// refusal with mr's failure prefix, as every other mr refusal (FOLLOWUPS
/// rw146-s1-m1-record-plates-prefix).
#[test]
fn c69p_d_held_inputs_refuse_foreign_record() {
    let m = preset_minted();
    let mut src = m.finish_source().unwrap();
    assert!(src.keys[0].contains("9a6a2580"), "{:?}", src.keys);
    src.keys[0] = src.keys[0].replace("9a6a2580", "deadbeef");
    let err = refugium_view::create::finish::held_inputs(&src).unwrap_err();
    assert!(err.starts_with("mr: record 1: "), "{err}");
    assert!(err.contains("deadbeef"), "{err}");
    // The Mint's own keys still give their plates.
    let src = m.finish_source().unwrap();
    assert!(refugium_view::create::finish::held_inputs(&src).is_ok());
}

#[test]
fn c69p_d_new_mint_clears_ticks() {
    // Steps 6 and 7 ticked, setup not live: a change that clears the Minted card and a new
    // Mint start steps 6 to 9 empty.
    let mut m = preset_minted();
    tick_all(&mut m);
    assert!(m.open_step(7));
    match_every_range(&mut m);
    tick_closing(&mut m);
    assert!(!m.step_record().unwrap().engraved.is_empty());
    let ann = m.participants()[0];
    m.set_name(ann, "Anna");
    assert!(m.minted().is_none(), "the change clears the card");
    m.set_name(ann, "Ann");
    c69::mint_now(&mut m);
    let r = m.step_record().unwrap();
    assert!(r.engraved.is_empty() && r.closing.is_empty() && r.spot.is_empty());
    assert!(r.seats.is_empty() && r.e.is_none() && !r.first_address && !r.live);
    // Once step 8 makes the setup live, Mint is disabled, so the case cannot arise.
    let (m3, node3, _sc3) = preset_step9();
    assert!(m3.is_live());
    assert!(!m3.mint_gate(&node3).enabled);
}

#[test]
fn c69_end_note_gone() {
    let (node, _sc) = connected(324_700);
    for mut m in [preset_minted(), bmo_minted()] {
        let step = m.after_mint_step();
        assert!(m.open_step(step));
        let bar = m.action_bar(&node);
        assert_eq!(bar.primary.as_ref().unwrap().label, "Continue to Engrave");
        let labels: Vec<_> = [
            &bar.back,
            &bar.primary,
            &bar.mint_secondary,
            &bar.save_secondary,
        ]
        .into_iter()
        .flatten()
        .map(|b| b.label.clone())
        .collect();
        assert!(
            !labels.iter().any(|l| l == "Open your Refugium"),
            "{labels:?}"
        );
        assert!(
            m.texts()
                .iter()
                .all(|t| !t.contains("Open your Refugium") && !t.contains("Closing Refugium")),
            "no T-EN-01 and no end note on step {step}"
        );
    }
}

#[test]
fn c69p_d_finish_bar() {
    // Step 9's bar: "Back to Register signers" and T-EN-01, which is disabled with T-CE-40
    // until step 9 is done, then until the run stands at Watching, and enabled while the ready
    // note shows (C9-8 items 3 and 4).
    let (mut m, node, sc) = preset_step9();
    let bar = m.action_bar(&node);
    assert_eq!(bar.back.as_ref().unwrap().label, "Back to Register signers");
    let open = bar.primary.as_ref().unwrap();
    assert_eq!(open.label, "Open your Refugium");
    assert!(!open.enabled);
    assert_eq!(bar.reason.as_deref(), Some("Finish First address first."));
    assert_eq!(m.ready_note(), None);
    // Step 9 done by an address and its tick: the run is due; the note waits for Watching.
    let tip = m.mint_replay().unwrap().tip;
    let address = c69::expected_address(&m);
    let mut node = node;
    c69::run_first_address(
        &mut m,
        &mut node,
        &sc,
        &address,
        (tip.blocks, tip.mediantime),
    );
    m.set_first_address_tick(true);
    assert!(m.finish_due(&node));
    assert!(
        !m.action_bar(&node).primary.unwrap().enabled,
        "not at Watching yet"
    );
    assert_eq!(m.ready_note(), None);
    m.set_run_watching(true);
    assert_eq!(
        m.ready_note(),
        Some((
            "Your Refugium is ready",
            "Every step is done. The dashboard shows where your bitcoin rests and what needs you next."
        ))
    );
    assert!(m.action_bar(&node).primary.unwrap().enabled);
    // Unticked: T-EN-01 off with T-CE-40 again, no note.
    m.set_first_address_tick(false);
    assert!(!m.action_bar(&node).primary.unwrap().enabled);
    assert_eq!(m.ready_note(), None);
}

// ---- rw#170 s1 I-1/I-2 rows: the chained "done" rule (architect-rw170-done-rule R-1 to R-4) ----

#[test]
fn c69_untick_engraved_resets_spot() {
    let (mut m, row) = spot_model(Arc::new(StepPicker::default()));
    match_every_range(&mut m);
    let before: Vec<_> = m
        .spot_rows()
        .into_iter()
        .map(|v| (v.string.clone(), v.matched))
        .collect();
    assert!(before.iter().all(|(_, matched)| *matched));
    m.set_card_engraved(row.kit, FIXTURE, false);
    m.set_card_engraved(row.kit, FIXTURE, true);
    for v in m.spot_rows() {
        if v.string == FIXTURE {
            assert!(!v.matched, "an unticked plate's spot-check starts again");
            assert!(
                v.ranges.iter().all(|r| r.typed.is_empty()),
                "with empty fields"
            );
        } else {
            assert!(v.matched, "the other plates keep their checks");
        }
    }
}

/// Receive's wait for the saved file (the item is not open) holding `m`'s card, its draft and a
/// step record with `done` as the flags.
fn file_wait(m: &CreateModel, done: [bool; 4]) -> Option<String> {
    use refugium_view::saveload::format::{
        Body, Item, KIND_CARD_TEXT, KIND_CREATE_DRAFT, KIND_STEP_RECORD, Record,
    };
    let card = m.finish_source().unwrap().card;
    let mut rec = m.step_record().unwrap();
    rec.done = done;
    let record = |kind, data: Vec<u8>| Record {
        kind,
        tier: 2,
        data,
    };
    let body = Body {
        items: vec![Item {
            id: [7; 16],
            kind: 3,
            saved_at: 0,
            records: vec![
                record(KIND_CARD_TEXT, card.join("\n").into_bytes()),
                record(KIND_CREATE_DRAFT, m.to_draft()),
                record(KIND_STEP_RECORD, rec.to_bytes()),
            ],
        }],
    };
    refugium_view::balance::receive_wait(&body, &card)
}

#[test]
fn c6e_wait_file_register() {
    // E6-9: steps 6 and 7 done, step 8 not: the file's wait reads Register signers.
    let m = preset_minted();
    assert_eq!(
        file_wait(&m, [true, true, false, false]).as_deref(),
        Some("Finish Register signers first.")
    );
}

#[test]
fn c6e_wait_file_bmo() {
    // E6-9, Build my own (steps 7 to 10): the titles come from its own list; step 7 done,
    // step 8 not reads Closing sitting.
    let m = bmo_minted();
    assert_eq!(
        file_wait(&m, [true, false, false, false]).as_deref(),
        Some("Finish Closing sitting first.")
    );
}

// ---- fold rw181: the waiting line names only buttons that are on the page --------------------

/// Fold rw181 I-1 (review-walk-create-1122): a Restore-origin run waits at item 3 while Create's
/// step 9 shows; Create's finish block holds no inputs then, so no wallet-file buttons are
/// below, and the finish and first-address reasons keep the node's own line ("open Restore,
/// step 6").
#[test]
fn fold_rw181_i1_step9_reasons_name_restore_when_nothing_below() {
    let (m, mut node, _sc) = preset_step9();
    let _t = node.begin_job(refugium_node::job::JobKind::Run).unwrap();
    node.set_run_waits(true);
    let line = refugium_node::job::RUN_WAITS_LINE;
    assert_eq!(m.first_address_gate(&node).reason.as_deref(), Some(line));
    assert_eq!(m.finish_gate(&node).reason.as_deref(), Some(line));
}

/// Fold rw181 I-1, the other half: while Restore holds the finish's inputs the buttons are below
/// (Create's finish block), and the reasons say so.
#[test]
fn fold_rw181_i1_step9_reasons_say_below_when_buttons_below() {
    let (mut m, mut node, _sc) = preset_step9();
    let _t = node.begin_job(refugium_node::job::JobKind::Run).unwrap();
    node.set_run_waits(true);
    m.set_finish_holds(true);
    let line = Some(cr::RUN_WAITS_LINE_CREATE);
    assert_eq!(m.first_address_gate(&node).reason.as_deref(), line);
    assert_eq!(m.finish_gate(&node).reason.as_deref(), line);
}

#[test]
fn create_finish_preserves_seat_checks_on_extra_plate_labels() {
    use refugium_view::create::finish::held_inputs;
    use refugium_view::restore::{RealApi, RestoreModel, Step5State};

    let model = c69::extras_minted();
    let source = model.finish_source().expect("a Minted Alice-only Vault");
    let held = held_inputs(&source).expect("the Mint's public plates");
    let mut manual = RestoreModel::new();
    for line in source
        .stdout
        .iter()
        .filter(|l| l.starts_with("extra plate, set "))
    {
        let entry = manual.add_seat_check();
        assert!(!manual.edit_seat_check(entry, line));
        assert!(manual.seat_check_refusal(entry).is_none());
    }
    assert_eq!(manual.seat_check_values().len(), 2);
    assert_eq!(held.seat_checks.len(), 2);

    let mut restore = RestoreModel::new();
    restore.hold(held);

    let (mut node, mut core) = c69::connected(324_700);
    core.reply(
        refugium_node::core::Method::GetBlockchainInfo,
        c69::tip_reply(324_700, u64::from(support::TIP_TIME)),
    );
    c69::big(|| restore.check(&mut node, &mut core, &c69::CLOCK, &RealApi)).unwrap();
    assert_eq!(
        restore.step5(&node).state,
        Step5State::Checked,
        "the Mint printed one complete extra-plate seat check for each seat"
    );
}

#[test]
fn codex_rw_change_unverified_step9_refuses_a_differing_change_address() {
    // Core's receive address at index 0 equals mr's; Core's change address at index 0 is
    // another (here the receive address): step 9 ends on the existing mismatch outcome
    // (T-RH-05), shows no address and cannot be ticked. No other text, no step-record change.
    let (mut m, mut node, sc) = preset_step9();
    let tip = m.mint_replay().unwrap().tip;
    let tip = (tip.blocks, tip.mediantime);
    let address = c69::expected_address(&m);
    let record = m.step_record().unwrap().to_bytes();
    let done = c69::first_addresses_done(&mut m, &mut node, &sc, &address, &address, tip);
    m.finish_first_address(&mut node, done);
    assert_eq!(node.running(), None, "the node's lock is given back");
    let v = m.first_address_view(&node).unwrap();
    assert_eq!(v.address, None);
    assert!(!v.tick_shown && !v.copy_enabled);
    assert!(
        v.lines
            .iter()
            .any(|l| l.contains("derived different addresses")),
        "{:?}",
        v.lines
    );
    assert!(
        !v.panel.iter().any(|l| l.contains("change")),
        "Q4: the change call's panel stays off the screen: {:?}",
        v.panel
    );
    m.set_first_address_tick(true);
    assert!(
        !m.first_address_ticked(),
        "no tick for a pair Core disputes"
    );
    assert_eq!(m.step_record().unwrap().to_bytes(), record);
}

#[test]
fn codex_rw_change_unverified_step9_asks_core_for_both_branches() {
    // The agreeing pair: the job makes two `deriveaddresses` calls, receive then change, and
    // the screen is the unchanged receive-address screen.
    let (mut m, mut node, sc) = preset_step9();
    let tip = m.mint_replay().unwrap().tip;
    let tip = (tip.blocks, tip.mediantime);
    let address = c69::expected_address(&m);
    let before = sc.calls().len();
    c69::run_first_address(&mut m, &mut node, &sc, &address, tip);
    let calls = sc.calls()[before..].to_vec();
    assert_eq!(
        calls
            .iter()
            .filter(|c| **c == refugium_node::core::Method::DeriveAddresses)
            .count(),
        2,
        "{calls:?}"
    );
    let v = m.first_address_view(&node).unwrap();
    assert_eq!(v.address.as_deref(), Some(address.as_str()));
    assert!(v.tick_shown);
}

#[test]
fn codex_rw_change_unverified_reopened_tick_needs_a_change_check_in_memory() {
    // A draft saved after a good run and a tick, then opened again: the saved tick alone
    // hands out and copies nothing; a run whose change address Core disputes un-ticks step 9
    // and still shows nothing; a run whose two branches agree shows the address with the
    // saved tick standing (the change check has run in memory for this descriptor).
    let (mut m, mut node, sc) = preset_step9();
    let tip = m.mint_replay().unwrap().tip;
    let tip = (tip.blocks, tip.mediantime);
    let address = c69::expected_address(&m);
    c69::run_first_address(&mut m, &mut node, &sc, &address, tip);
    m.set_first_address_tick(true);
    assert!(m.first_address_ticked());
    let rec = m.step_record().unwrap().to_bytes();

    // Opened again: the tick is kept, but nothing is shown or copyable.
    m.apply_step_record(Some(&rec));
    assert!(m.first_address_ticked());
    let v = m.first_address_view(&node).unwrap();
    assert_eq!(v.address, None);
    assert!(!v.copy_enabled, "the saved tick alone enables no copy");

    // The run: receive matches, change differs.
    let done = c69::first_addresses_done(&mut m, &mut node, &sc, &address, &address, tip);
    m.finish_first_address(&mut node, done);
    let v = m.first_address_view(&node).unwrap();
    assert_eq!(v.address, None);
    assert!(!v.tick_shown && !v.copy_enabled);
    assert!(
        v.lines
            .iter()
            .any(|l| l.contains("derived different addresses")),
        "{:?}",
        v.lines
    );
    assert!(
        !m.first_address_ticked(),
        "a refused change check un-ticks step 9"
    );
    assert!(!m.step_record().unwrap().first_address);

    // Opened again once more, and the run agrees on both branches: the address shows.
    m.apply_step_record(Some(&rec));
    c69::run_first_address(&mut m, &mut node, &sc, &address, tip);
    let v = m.first_address_view(&node).unwrap();
    assert_eq!(v.address.as_deref(), Some(address.as_str()));
    assert!(m.first_address_ticked() && v.copy_enabled);
}

#[test]
fn codex_rw_change_unverified_reopened_tick_holds_receive_until_change_check() {
    // Astra Q10: a reopened draft's saved step-9 tick alone cannot unlock the Receive
    // hand-outs on the card; a successful change check for the current descriptor must have
    // run in memory. Before the run, after a run that ended (no reply) and after a run whose
    // change address Core disputes, the wait reason stands; after a run whose branches agree
    // it is gone.
    let (mut m, mut node, sc) = preset_step9();
    let tip = m.mint_replay().unwrap().tip;
    let tip = (tip.blocks, tip.mediantime);
    let address = c69::expected_address(&m);
    let card = m.finish_source().unwrap().card;
    c69::run_first_address(&mut m, &mut node, &sc, &address, tip);
    m.set_first_address_tick(true);
    assert!(m.first_address_ticked());
    assert_eq!(
        m.receive_wait_for(&card),
        None,
        "the same session, checked and ticked: nothing waits"
    );
    let rec = m.step_record().unwrap().to_bytes();
    let wait = Some("Finish First address first.".to_owned());

    // Opened again: the tick is kept, no change check has run in memory.
    m.apply_step_record(Some(&rec));
    assert!(m.first_address_ticked());
    assert_eq!(m.receive_wait_for(&card), wait, "saved tick alone");

    // A run that ends: the change call gets no reply.
    sc.reply(
        refugium_node::core::Method::GetBlockchainInfo,
        c69::tip_reply(tip.0, tip.1),
    );
    sc.reply(
        refugium_node::core::Method::DeriveAddresses,
        serde_json::json!([address]),
    );
    let call = m.begin_first_address(&mut node).expect("the job starts");
    let api = m.epoch_api();
    let mut core = sc.clone();
    let done = c69::big(|| {
        refugium_view::create::first_address::run_first_address(
            call,
            &mut core,
            &c69::CLOCK,
            &*api,
            &refugium_view::restore::check::RealApi,
        )
    });
    m.finish_first_address(&mut node, done);
    assert_eq!(m.receive_wait_for(&card), wait, "after a run that ended");

    // A run whose change address Core disputes (a new connection: the ended run dropped the
    // old one).
    let (mut node, sc) = c69::connected(324_700);
    m.apply_step_record(Some(&rec));
    let done = c69::first_addresses_done(&mut m, &mut node, &sc, &address, &address, tip);
    m.finish_first_address(&mut node, done);
    assert_eq!(
        m.receive_wait_for(&card),
        wait,
        "after a failed change check"
    );

    // A run whose two branches agree, with the saved tick standing.
    m.apply_step_record(Some(&rec));
    c69::run_first_address(&mut m, &mut node, &sc, &address, tip);
    assert!(m.first_address_ticked());
    assert_eq!(m.receive_wait_for(&card), None, "after a good change check");
}

#[test]
fn s2_reopened_tick_is_unticked_by_an_unreadable_change_reply() {
    let (mut m, mut node, sc) = preset_step9();
    let tip = m.mint_replay().unwrap().tip;
    let tip = (tip.blocks, tip.mediantime);
    let address = c69::expected_address(&m);
    c69::run_first_address(&mut m, &mut node, &sc, &address, tip);
    m.set_first_address_tick(true);
    let rec = m.step_record().unwrap().to_bytes();
    m.apply_step_record(Some(&rec));
    assert!(m.first_address_ticked());
    sc.reply(
        refugium_node::core::Method::GetBlockchainInfo,
        c69::tip_reply(tip.0, tip.1),
    );
    sc.reply(
        refugium_node::core::Method::DeriveAddresses,
        serde_json::json!([address]),
    );
    sc.reply(
        refugium_node::core::Method::DeriveAddresses,
        serde_json::json!(null),
    );
    let call = m.begin_first_address(&mut node).expect("the job starts");
    let api = m.epoch_api();
    let mut core = sc.clone();
    let done = c69::big(|| {
        refugium_view::create::first_address::run_first_address(
            call,
            &mut core,
            &c69::CLOCK,
            &*api,
            &refugium_view::restore::check::RealApi,
        )
    });
    m.finish_first_address(&mut node, done);
    assert!(
        !m.first_address_ticked(),
        "an unreadable change reply un-ticks step 9"
    );
    assert!(!m.step_record().unwrap().first_address);
}

/// mr refuses every change-branch `address` call (exit code 2) and answers the rest as the
/// real mr does.
struct RefusesChange;

impl AddressApi for RefusesChange {
    fn address(
        &self,
        req: mr_codec::api::AddressRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Option<String>> {
        if !req.change {
            return RealAddressApi.address(req, network, io);
        }
        mr_codec::api::Outcome {
            report: mr_codec::api::Report::default(),
            result: Err(mr_codec::api::Failure {
                code: 2,
                message: "no change address".to_owned(),
                keep: None,
            }),
        }
    }
    fn first_receivable_epoch(
        &self,
        req: mr_codec::api::FirstReceivableEpochRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> FirstEpoch {
        RealAddressApi.first_receivable_epoch(req, network, io)
    }
}

/// `api::export` as the real mr answers it, minus the change descriptors.
struct ExportsNoChange;

impl refugium_view::restore::check::RestoreApi for ExportsNoChange {
    fn verify(
        &self,
        req: mr_codec::api::VerifyRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<()> {
        refugium_view::restore::check::RealApi.verify(req, network, io)
    }
    fn export(
        &self,
        req: mr_codec::api::ExportRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Vec<mr_codec::api::WatchDescriptor>> {
        let mut o = refugium_view::restore::check::RealApi.export(req, network, io);
        if let Ok((_, d)) = o.result.as_mut() {
            d.retain(|w| !w.change);
        }
        o
    }
}

/// A reopened draft with step 9 ticked, then one run of step 9 against `api` and `export`
/// with Core agreeing on both branches' addresses: step 9 ends un-ticked, in memory and in
/// the step record, and the Receive hand-outs wait.
fn reopened_tick_then_run(
    api: &dyn AddressApi,
    export: &dyn refugium_view::restore::check::RestoreApi,
) {
    let (mut m, mut node, sc) = preset_step9();
    let tip = m.mint_replay().unwrap().tip;
    let tip = (tip.blocks, tip.mediantime);
    let address = c69::expected_address(&m);
    let card = m.finish_source().unwrap().card;
    c69::run_first_address(&mut m, &mut node, &sc, &address, tip);
    m.set_first_address_tick(true);
    let rec = m.step_record().unwrap().to_bytes();
    m.apply_step_record(Some(&rec));
    assert!(m.first_address_ticked());
    sc.reply(
        refugium_node::core::Method::GetBlockchainInfo,
        c69::tip_reply(tip.0, tip.1),
    );
    sc.reply(
        refugium_node::core::Method::DeriveAddresses,
        serde_json::json!([address]),
    );
    sc.reply(
        refugium_node::core::Method::DeriveAddresses,
        serde_json::json!([address]),
    );
    let call = m.begin_first_address(&mut node).expect("the job starts");
    let mut core = sc.clone();
    let done = c69::big(|| {
        refugium_view::create::first_address::run_first_address(
            call,
            &mut core,
            &c69::CLOCK,
            api,
            export,
        )
    });
    m.finish_first_address(&mut node, done);
    assert!(
        !m.first_address_ticked(),
        "a run that did not agree un-ticks"
    );
    assert!(!m.step_record().unwrap().first_address);
    let v = m.first_address_view(&node).unwrap();
    assert_eq!(v.address, None);
    assert!(!v.copy_enabled);
    assert_eq!(
        m.receive_wait_for(&card),
        Some("Finish First address first.".to_owned())
    );
}

#[test]
fn s2_reopened_tick_is_unticked_by_a_refused_change_address() {
    reopened_tick_then_run(&RefusesChange, &refugium_view::restore::check::RealApi);
}

#[test]
fn s2_reopened_tick_is_unticked_by_a_missing_change_descriptor() {
    reopened_tick_then_run(&RealAddressApi, &ExportsNoChange);
}

#[test]
fn codex_rw_change_unverified_unreadable_change_reply_refuses() {
    // Core's change derivation answers something that is not an address list: step 9 ends
    // on the existing unreadable outcome, shows no address and cannot be ticked.
    let (mut m, mut node, sc) = preset_step9();
    let tip = m.mint_replay().unwrap().tip;
    let tip = (tip.blocks, tip.mediantime);
    let address = c69::expected_address(&m);
    sc.reply(
        refugium_node::core::Method::GetBlockchainInfo,
        c69::tip_reply(tip.0, tip.1),
    );
    sc.reply(
        refugium_node::core::Method::DeriveAddresses,
        serde_json::json!([address]),
    );
    sc.reply(
        refugium_node::core::Method::DeriveAddresses,
        serde_json::json!(null),
    );
    let call = m.begin_first_address(&mut node).expect("the job starts");
    let api = m.epoch_api();
    let mut core = sc.clone();
    let done = c69::big(|| {
        refugium_view::create::first_address::run_first_address(
            call,
            &mut core,
            &c69::CLOCK,
            &*api,
            &refugium_view::restore::check::RealApi,
        )
    });
    m.finish_first_address(&mut node, done);
    let v = m.first_address_view(&node).unwrap();
    assert_eq!(v.address, None);
    assert!(!v.tick_shown);
    m.set_first_address_tick(true);
    assert!(!m.first_address_ticked());
}

// ---- rw#241 review fold (s2 I6): rw#240's step-9 checks on a combined preset set ---------------

// ---- rw#241 s1 I1 ruling (architect-rw241-i1-1204, option B): one checked wallet per card ------

/// cx1205 rwb-1: after a shown, ticked first address, a retry whose RPC fails must not leave
/// the old address copyable.
#[test]
fn cx1205_rwb1_failed_retry_disables_copy() {
    let (mut m, mut node, sc) = preset_step9();
    let tip = m.mint_replay().unwrap().tip;
    let address = c69::expected_address(&m);
    c69::run_first_address(
        &mut m,
        &mut node,
        &sc,
        &address,
        (tip.blocks, tip.mediantime),
    );
    m.set_first_address_tick(true);
    let v = m.first_address_view(&node).unwrap();
    assert!(
        v.copy_enabled && v.address.is_some(),
        "setup: copy is enabled"
    );
    // Retry: the node answers nothing (an RPC failure).
    let call = m.begin_first_address(&mut node).expect("the retry starts");
    let api = m.epoch_api();
    let mut core = sc.clone();
    let done = c69::big(|| {
        refugium_view::create::first_address::run_first_address(
            call,
            &mut core,
            &c69::CLOCK,
            &*api,
            &refugium_view::restore::check::RealApi,
        )
    });
    m.finish_first_address(&mut node, done);
    let v = m.first_address_view(&node).unwrap();
    assert!(
        !v.copy_enabled,
        "after a failed retry Copy must be off; address still shown: {:?}",
        v.address
    );
    assert_eq!(v.address, None, "after a failed retry no address shows");
    assert!(!v.tick_shown, "after a failed retry the tick is not shown");
    assert!(m.first_address_ticked(), "a failed retry keeps the tick");
    let card = m.finish_source().unwrap().card;
    assert_eq!(
        m.receive_wait_for(&card),
        Some("Finish First address first.".to_owned()),
        "after a failed retry the Receive hand-outs wait again"
    );
}
