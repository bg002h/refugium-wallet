//! Create steps 6 to 9 (the Create 6-9 spec and plan): the model rows.
//! Each test function carries its TRACE or plan row name. Fixtures are in `support/c69.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/c69.rs"]
mod c69;
#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
#[path = "support/port_compat.rs"]
mod port_compat;
#[allow(dead_code)]
mod support;

use c69::{bmo_minted, connected, preset_example, preset_minted};
use refugium_view::create::walk::{
    CountRecord, DeviceRecord, RcvCondition, Screen, SeedScreen, Walk, WalkInput, WalkPath,
    WalkRecord, WalkRefuge, WalkSeed,
};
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
    assert!(m.open_step(8), "step 8 opens once step 7 is done");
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

// restored imports (RW-1 port)
use refugium_view::create::late::RangeState;
use refugium_view::create::late::WholeState;

// ---- restored from 12e93ea5 (RW-1 port) ----

/// T-CE-40 for `step`.
fn locked(step: &str) -> String {
    format!("Finish {step} first.")
}

/// The wait Receive shows while a hand-out names the late step `first` (7 to 10) as the first
/// one not done: Engrave (7) on the plane names the Backup kits checks (RW-1: the preset entry
/// that said "Finish Engrave first." is gone).
const ENGRAVE_WAIT: &str = "Open Backup kits in the creation workflow to review the sitting’s paper or steel backup checks.";

fn late_wait(first: u8) -> String {
    match first {
        7 => ENGRAVE_WAIT.to_owned(),
        n => locked(["Closing sitting", "Register signers", "First address"][usize::from(n) - 8]),
    }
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
    // Step 5's card check ticked (c69_step5_card_check covers it unticked).
    m.set_card_checked(true);
    assert!(m.open_step(6));
    let bar = m.action_bar(&node);
    let p = bar.primary.expect("a primary");
    assert_eq!(
        (p.label.as_str(), p.opens, p.enabled),
        ("Continue to Engrave", Some(7), true)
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
    let creator = m.people()[0];
    m.set_person_name(creator, "Anne");
    assert!(m.minted().is_none(), "the edit cleared the Minted card");
    assert_eq!(m.current_step(), 5);
    assert!(!m.step_open(7) && !m.step_open(8));
    assert!(m.texts().iter().any(|t| t == "Mint the Refugium first."));
    let p = m.action_bar(&node).primary.expect("a primary");
    assert_eq!(p.label, "Mint");
}

#[test]
fn c69_step5_card_check() {
    // mr's card check says "before engraving": step 5 shows mr's card-check line and role table,
    // with T-CE-53, and its tick (T-CE-55) opens Engrave; step 7 keeps the row as the repeat
    // after engraving.
    use refugium_view::create::{
        CARD_CHECK_FIRST, CARD_CHECK_HEADING, CARD_CHECK_NOTE, CARD_CHECK_TICK,
    };
    let (mut node, sc) = connected(324_700);
    let mut m = preset_minted();
    let row = m
        .closing_checklist()
        .0
        .into_iter()
        .find(|r| late::is_card_check(&r.line))
        .expect("step 7 keeps the card-check row");
    let cc = m
        .step5()
        .unwrap()
        .card_check
        .expect("step 5 shows mr's card check");
    assert_eq!(cc.heading, CARD_CHECK_HEADING);
    assert_eq!(cc.line, row.line);
    assert!(!cc.role_table.is_empty());
    assert_eq!(cc.role_table, row.role_table);
    assert_eq!(cc.note, CARD_CHECK_NOTE);
    assert_eq!(cc.tick_label, CARD_CHECK_TICK);
    assert_eq!(cc.tick_name, format!("{}, {CARD_CHECK_TICK}", cc.line));
    assert!(!cc.ticked);
    assert_eq!(CARD_CHECK_HEADING, "Check the card before engraving");
    assert_eq!(CARD_CHECK_TICK, "I did this check before engraving");
    assert_eq!(
        CARD_CHECK_FIRST,
        "Do the card check above first: engrave nothing until it passes."
    );
    // The tick gates Engrave: step 6 stays locked, its Continue disabled with T-CE-56, and
    // step 6's ticks alone do not make it done.
    assert!(m.open_step(6));
    assert!(!m.step_open(7));
    assert!(!m.open_step(7));
    let bar = m.action_bar(&node);
    let p = bar.primary.expect("a primary");
    assert_eq!(
        (p.label.as_str(), p.enabled),
        ("Continue to Engrave", false)
    );
    assert_eq!(bar.reason.as_deref(), Some(CARD_CHECK_FIRST));
    assert_eq!(m.rail()[6].reason, Some(locked(m.rail()[5].title)));
    for r in m.engrave_rows() {
        m.set_engraved(r.kit, &r.string, true);
    }
    for r in m.seed_rows() {
        m.set_seed_ticked(r.kit, &r.name, true);
    }
    m.set_end_choice(late::EndChoice::Wiped);
    assert_ne!(m.rail()[6].status, RailStatus::Done);
    assert!(!m.step_record().unwrap().done[0]);
    // Ticked: step 6 opens and is done; the record keeps the tick.
    m.set_card_checked(true);
    assert!(m.step5().unwrap().card_check.unwrap().ticked);
    assert!(m.step_open(7));
    let bar = m.action_bar(&node);
    assert!(bar.primary.unwrap().enabled);
    assert_eq!(bar.reason, None);
    assert_eq!(m.rail()[6].status, RailStatus::Done);
    let r = m.step_record().unwrap();
    assert!(r.card_checked && r.done[0]);
    let back = late::StepRecord::from_bytes(&r.to_bytes()).unwrap();
    assert_eq!(back, r);
    // Unticked again: locked again.
    m.set_card_checked(false);
    assert!(!m.step_open(7));
    m.set_card_checked(true);
    // A new Mint clears the tick like the others.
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
    assert!(!m.step5().unwrap().card_check.unwrap().ticked);
    assert!(!m.step_open(7));
}

#[test]
fn c69_step5_card_check_live() {
    // Re-review 2 M1: on a live setup the card check counts as done, its tick shows ticked and
    // read-only with T-CE-25, and unticking is ignored; so a damaged step record, or two of
    // them (items.rs reads that as no bytes), still reaches steps 6 to 9 of a live wallet.
    use refugium_view::create::LIVE_NOTE;
    let fresh = preset_minted();
    let cc = fresh.step5().unwrap().card_check.unwrap();
    assert!(
        cc.enabled && cc.reason.is_none() && !cc.ticked,
        "not live: the tick works"
    );
    for bytes in [b"not a record".as_slice(), b"".as_slice()] {
        let mut m = preset_minted();
        m.apply_step_record(Some(bytes));
        assert!(m.is_live(), "a record that does not parse is read as live");
        let cc = m.step5().unwrap().card_check.unwrap();
        assert!(cc.ticked && !cc.enabled, "{bytes:?}");
        assert_eq!(cc.reason, Some(LIVE_NOTE));
        assert!(m.step_open(7), "steps 6 to 9 are reached");
        m.set_card_checked(false);
        assert!(
            m.step5().unwrap().card_check.unwrap().ticked,
            "unticking is ignored"
        );
        assert!(m.step_open(7));
        assert_eq!(m.continue_step(Some(bytes)), 7);
        // The question's preview, with no card yet, names the same step.
        assert_eq!(preset_example().continue_step(Some(bytes)), 7);
    }
    // A record that parses, live, without the tick: the same.
    let mut m = preset_minted();
    let mut r = m.step_record().unwrap();
    r.live = true;
    r.card_checked = false;
    let b = r.to_bytes();
    m.apply_step_record(Some(&b));
    assert!(m.step5().unwrap().card_check.unwrap().ticked);
    assert!(m.step_open(7));
    assert_eq!(preset_example().continue_step(Some(&b)), 7);
}

#[test]
fn c69p_a_end_note_text_gone() {
    const Q5: &str = "Create ends here in this version";
    const Q6: &str = "Engraving, the closing sitting, signer registration";
    const Q7: &str = "Next, on the offline computer: engrave each plate";
    const T42: &str = "Next, verify each selected backup, check each kit, register your signers and show the first address. Each is a step of its own, in the rail.";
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
    assert_eq!(preset.step5().unwrap().closing_line, Some(T42));
    assert_eq!(bmo.step5().unwrap().closing_line, Some(T42));
    for item in preset.rail().iter().chain(bmo.rail().iter()) {
        let r = item.reason.as_deref().unwrap_or_default();
        assert!(!r.contains(Q6), "no Q-6 reason on step {}", item.number);
    }
}

#[test]
fn c69p_a_numbering() {
    let preset = preset_minted();
    for n in 7u8..=10 {
        assert_eq!(
            preset.kicker(n),
            format!("CREATE A REFUGIUM · STEP {n} OF 10")
        );
        assert_eq!(preset.kicker_spoken(n), format!("Step {n} of 10"));
    }
    let bmo = bmo_minted();
    for n in 7u8..=10 {
        assert_eq!(bmo.kicker(n), format!("CREATE A REFUGIUM · STEP {n} OF 10"));
        assert_eq!(bmo.kicker_spoken(n), format!("Step {n} of 10"));
    }
    let titles: Vec<&str> = preset.rail().iter().skip(6).map(|r| r.title).collect();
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
    // A Minted preset with step 5's card check ticked: step 6 opens, steps 7 to 9 are locked by
    // the first step before not done.
    let mut m = preset_minted();
    m.set_card_checked(true);
    let rail = m.rail();
    assert!(rail[6].open, "step 6 opens with a Minted card");
    assert_eq!(rail[6].reason, None);
    for item in &rail[7..] {
        assert!(!item.open, "step {}", item.number);
        assert_eq!(item.reason.as_deref(), Some(locked("Engrave").as_str()));
    }
    for item in &rail[6..] {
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
    assert!(m.open_step(7));
    for n in 8..=10 {
        assert!(!m.open_step(n));
    }
    // No Minted card: step 6 is locked, naming the first step before it that is not done.
    let m = preset_example();
    let want = locked(first_not_done_before(&m, 6));
    let rail = m.rail();
    assert!(!rail[6].open);
    assert_eq!(rail[6].reason.as_deref(), Some(want.as_str()));
    assert_eq!(want, "Finish Check and mint first.");
    // Build my own: the same rule, one step later.
    let mut m = bmo_minted();
    assert!(
        !m.rail()[6].open,
        "step 7 waits for the card check (C9-3 item 7)"
    );
    m.set_card_checked(true);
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
    m.set_card_checked(true);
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
    let mut m = bmo_minted();
    m.set_card_checked(true);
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

// ---- phase B rows: step 6 ----------------------------------------------------------

#[test]
fn c69_rail_locked_reason() {
    let mut m = preset_minted();
    m.set_card_checked(true);
    let rows = m
        .engrave_list()
        .unwrap()
        .unwrap()
        .into_iter()
        .flat_map(|g| g.rows)
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 4, "four cards: two cards and two keys");
    // Nothing ticked, then all but one: step 7 stays locked with T-CE-40.
    assert!(!m.open_step(8));
    assert_eq!(m.rail()[7].reason.as_deref(), Some("Finish Engrave first."));
    for skip in 0..rows.len() {
        let mut m2 = m.clone();
        for (i, r) in rows.iter().enumerate() {
            if i != skip {
                m2.set_card_engraved(r.kit, &r.string, true);
            }
        }
        let rail = m2.rail();
        assert!(!rail[7].open, "step 7 is open with row {skip} unticked");
        assert_eq!(rail[7].reason.as_deref(), Some("Finish Engrave first."));
        assert!(!m2.open_step(8));
        assert_eq!(rail[6].status, RailStatus::None, "step 6 is not done");
    }
    // Every tick ticked: step 7 opens.
    tick_all(&mut m);
    let rail = m.rail();
    assert!(rail[7].open && rail[7].reason.is_none());
    assert_eq!(rail[6].status, RailStatus::Done);
    assert!(m.open_step(8));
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
        assert!(!m.open_step(8), "one tick unticked: step 6 is not done");
    }
    tick_all(&mut m);
    assert!(m.rail()[6].status == RailStatus::Done);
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
    assert_eq!(m.rail()[6].status, RailStatus::None, "step 6 is not done");
    assert!(!m.rail()[7].open);
}

#[test]
fn c69p_b_heads() {
    use refugium_view::create as c;
    for (m, first) in [(preset_minted(), 7u8), (bmo_minted(), 7)] {
        assert_eq!(m.page_title(first), "Engrave");
        assert_eq!(m.page_intro(first), c::ENGRAVE_INTRO);
        assert_eq!(m.page_title(first + 1), "Closing sitting");
        assert_eq!(m.page_intro(first + 1), c::CLOSING_INTRO);
        assert_eq!(m.rail()[usize::from(first) - 1].title, "Engrave");
    }
    assert_eq!(
        c::ENGRAVE_INTRO,
        "Engrave every plate of every kit on your SeedHammer and tick it here: first each seed plate, by letter, then each kit's public cards from the kit payload, a card once all its plates are cut."
    );
    assert_eq!(c::ENGRAVED, "Engraved");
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
    // Since the mr-codec 9131377b pin (mr #219-#243), mr's card-check line (errata E101) is one
    // of the rows (c69_card_check_row).
    assert_eq!(got.iter().filter(|l| late::is_card_check(l)).count(), 1);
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
    assert!(m.open_step(8));
    match_every_range(&mut m);
    assert!(!m.rail()[7].status.eq(&RailStatus::Done));
    let n = m.closing_checklist().0.len();
    for (i, r) in m.closing_checklist().0.iter().enumerate() {
        assert_eq!(m.rail()[7].status, RailStatus::None, "{i} of {n} ticked");
        m.set_closing_tick(&r.line, true);
    }
    assert_eq!(m.rail()[7].status, RailStatus::Done);
    assert!(m.open_step(9), "step 8 opens once step 7 is done");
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
    assert_eq!(
        m.end_choice(),
        None,
        "the Part 4 choice is cleared with the card's tick"
    );
    assert_eq!(m.rail()[6].status, RailStatus::Attention);
    assert_eq!(m.rail()[7].status, RailStatus::Attention);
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
    // Ticking the card again at Engrave ends the attention (a new Part 4 choice is made).
    m.set_card_engraved(row.kit, FIXTURE, true);
    m.set_end_choice(refugium_view::create::late::EndChoice::Wiped);
    assert_eq!(m.rail()[6].status, RailStatus::Done);
    assert!(
        m.spot_rows()
            .into_iter()
            .find(|v| v.string == FIXTURE)
            .unwrap()
            .misengraved
            .is_none()
    );
    // A card of two strings (Ann's key P): one differing character in one string clears the
    // tick of the card, so both strings, and both blocks start again with empty fields.
    let (mut m, _) = spot_model(Arc::new(StepPicker::default()));
    let key_p = support::PLATE1.split(' ').collect::<Vec<_>>();
    let (first, second) = (key_p[0].to_owned(), key_p[1].to_owned());
    let kit = m
        .engrave_rows()
        .into_iter()
        .find(|r| r.string == first)
        .unwrap()
        .kit;
    let before: Vec<_> = m
        .spot_rows()
        .into_iter()
        .filter(|v| v.string == first || v.string == second)
        .map(|v| {
            v.ranges
                .iter()
                .map(|r| (r.first, r.last))
                .collect::<Vec<_>>()
        })
        .collect();
    m.set_spot_range_text(kit, &first, 0, "aaaa");
    m.set_spot_range_text(kit, &first, 0, "bbbb");
    let mut typed: Vec<char> = first.chars().collect();
    typed[10] = '0';
    m.set_spot_whole_text(kit, &first, &typed.into_iter().collect::<String>());
    assert!(
        !m.engraved(kit, &first) && !m.engraved(kit, &second),
        "the card's tick is cleared"
    );
    assert_eq!(m.end_choice(), None);
    let after: Vec<_> = m
        .spot_rows()
        .into_iter()
        .filter(|v| v.string == first || v.string == second)
        .collect();
    assert_eq!(after.len(), 2);
    for (v, old) in after.iter().zip(&before) {
        assert!(
            v.ranges
                .iter()
                .all(|r| r.typed.is_empty() && r.state == RangeState::Open)
        );
        assert_ne!(
            &v.ranges
                .iter()
                .map(|r| (r.first, r.last))
                .collect::<Vec<_>>(),
            old
        );
        assert!(!v.matched);
    }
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
    assert_eq!(m.rail()[6].status, RailStatus::Done);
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
fn c69p_b_spot_ranges() {
    let picker = SeqPicker::new(&[(5, 17)]);
    let (mut m, _row) = spot_model(picker.clone());
    let n = picker.calls.load(Ordering::SeqCst);
    assert!(n > 0, "the ranges were picked when step 7 opened");
    let first = m.spot_rows();
    // Reopening step 7 gives the same ranges and no pick.
    assert!(m.open_step(7));
    assert!(m.open_step(8));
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
    assert!(m.open_step(8));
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
            "tip": null, "seats": [], "first_address": false, "live": false,
            "done": [false, false, false, false], "misengraved": [],
            "seeds": [], "md1": false, "end": null, "card_checked": false
        })
    );
    // Ticks and a spot block show in it, and it reads back to the same record.
    m.set_range_picker(Arc::new(StepPicker::default()));
    tick_all(&mut m);
    assert!(m.open_step(8));
    let want = m.step_record().unwrap();
    let rec: serde_json::Value = serde_json::from_slice(&want.to_bytes()).unwrap();
    assert_eq!(rec["engraved"].as_array().unwrap().len(), rows.len());
    assert_eq!(rec["engraved"][0][0], 0);
    assert_eq!(
        rec["seeds"].as_array().unwrap().len(),
        2,
        "Part 1's two ticks"
    );
    assert_eq!(rec["md1"], false);
    assert_eq!(rec["end"], "wiped");
    assert_eq!(rec["card_checked"], true, "step 5's card check");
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

#[test]
fn c69p_c_heads() {
    let (mut m, fake) = preset_step8(vec![FirstEpoch::Epoch(1)]);
    assert_eq!(m.page_title(9), "Register signers");
    assert_eq!(m.page_intro(9), cr::REGISTER_INTRO);
    let v = m.register_view().expect("step 8's view");
    let name = name_of(&m, 0, 1);
    let wallet = refugium_view::dashboard::format::epoch_title(1);
    assert_eq!(
        v.wallet_line,
        format!("Wallet: Owner and heir, {wallet}. Its name on each signer: {name}.")
    );
    assert_eq!(v.name, name);
    assert_eq!(v.file_name, format!("{name}.json"));
    assert_eq!(v.file_label, "Save the registration file…");
    assert!(v.file_enabled && v.file_reason.is_none());
    assert_eq!(v.saved_line, None);
    m.registration_saved("/x/y.json");
    assert_eq!(
        m.register_view().unwrap().saved_line.as_deref(),
        Some(
            "Saved to /x/y.json. From this computer, copy it to each signer's microSD card and import it on the signer."
        )
    );
    // T-CE-51 shows under the rows once every seat is Registered, not before.
    assert_eq!(v.twice_note, None);
    for s in 0..v.seats.len() {
        m.set_seat_registration(s, Some(cr::Registration::Registered));
    }
    assert_eq!(m.register_view().unwrap().twice_note, Some(cr::SAVE_TWICE));
    assert!(cr::SAVE_TWICE.starts_with("Save this work twice: one copy for the online computer"));
    assert_eq!(fake.calls().len(), 1, "one request while step 8 is used");
}

#[test]
fn c69_register_refused() {
    let (mut m, _) = preset_step8(vec![FirstEpoch::Epoch(1)]);
    m.set_seat_registration(0, Some(cr::Registration::Refused));
    let v = m.register_view().unwrap();
    assert!(v.seats[0].refused);
    for row in &v.seats {
        let _ = row;
    }
    assert_eq!(
        v.seats[0].refused_text.as_deref(),
        Some(cr::REGISTER_REFUSED)
    );
    assert_eq!(v.seats[1].refused_text, None);
    assert_eq!(m.rail()[8].status, RailStatus::Attention);
    assert!(cr::REGISTER_REFUSED.ends_with("Make no deposit until every seat is registered."));
    m.set_seat_registration(0, Some(cr::Registration::Registered));
    assert_ne!(m.rail()[8].status, RailStatus::Attention);
}

#[test]
fn c69_register_makes_live() {
    let (mut m, _) = preset_step8(vec![FirstEpoch::Epoch(1)]);
    let (node, _sc) = connected(324_700);
    assert!(!m.is_live());
    assert!(m.inputs_gate(&node).enabled);
    assert_eq!(m.live_note(4), None);
    m.set_seat_registration(0, Some(cr::Registration::Registered));
    assert!(m.is_live());
    let g = m.inputs_gate(&node);
    assert!(!g.enabled);
    assert_eq!(g.reason.as_deref(), Some(cr::LIVE_NOTE));
    let g = m.mint_gate(&node);
    assert!(!g.enabled);
    assert_eq!(g.reason.as_deref(), Some(cr::LIVE_NOTE));
    for step in 1..=5u8 {
        assert_eq!(m.live_note(step), Some(cr::LIVE_NOTE), "step {step}");
    }
    assert_eq!(m.live_note(7), None);
    // Live, once set, stays: the radio set back to none does not end it.
    m.set_seat_registration(0, None);
    assert!(m.is_live());
    assert!(!m.inputs_gate(&node).enabled);
    assert!(!m.mint_gate(&node).enabled);
    assert_eq!(
        cr::LIVE_NOTE,
        "This setup is live: a signer has registered it, so it can no longer change. To change it, make a new setup and move to it."
    );
}

#[test]
fn c69p_c_typed_tip_step8() {
    let (mut m, fake) = preset_step8(vec![FirstEpoch::Epoch(1), FirstEpoch::Epoch(2)]);
    let tip = m.mint_replay().unwrap().tip;
    m.set_seat_registration(0, Some(cr::Registration::Registered));
    // The fields take digits only.
    m.set_tip_text("32x4,800", "17a9");
    let v = m.register_view().unwrap();
    assert!(v.tip_fields);
    assert_eq!(
        (v.tip_height.as_str(), v.tip_time.as_str()),
        ("324800", "179")
    );
    assert_eq!(
        (v.tip_height_label, v.tip_time_label, v.tip_button),
        (
            "Height from First address",
            "Median time from First address",
            "Use this tip"
        )
    );
    // A tip below the kept one: T-CE-49, e kept, no request.
    m.set_tip_text(&(tip.blocks - 1).to_string(), &tip.mediantime.to_string());
    m.use_typed_tip();
    let v = m.register_view().unwrap();
    assert_eq!(v.tip_refused, Some(cr::TIP_OLDER));
    assert_eq!(fake.calls().len(), 1);
    assert_eq!(m.step_record().unwrap().e, Some(1));
    // A later tip at which the seam answers e + 1: new wallet, every radio cleared, live stays.
    m.set_tip_text(
        &(tip.blocks + 100).to_string(),
        &(tip.mediantime + 5000).to_string(),
    );
    m.use_typed_tip();
    let v = m.register_view().unwrap();
    assert_eq!(v.tip_refused, None);
    assert_eq!(v.name, name_of(&m, 0, 2));
    assert!(v.seats.iter().all(|r| !r.registered && !r.refused));
    assert!(m.is_live());
    assert_ne!(m.rail()[8].status, RailStatus::Done);
    let last = fake.calls().pop().unwrap();
    assert_eq!(
        last,
        (
            None,
            180,
            (tip.blocks + 100) as u32,
            (tip.mediantime + 5000) as u32
        )
    );
    assert_eq!(
        m.step_record().unwrap().tip,
        Some((tip.blocks + 100, tip.mediantime + 5000))
    );
    // The seam refusing a TYPED tip: e, the kept tip and the rows stay; mr's answer shows under
    // the fields.
    let fake2 = EpochFake::new(vec![
        FirstEpoch::Epoch(1),
        FirstEpoch::Refused("mr: no".to_owned()),
    ]);
    let mut m = preset_minted();
    open_step8(&mut m, &fake2);
    m.set_seat_registration(0, Some(cr::Registration::Registered));
    m.set_tip_text(
        &(tip.blocks + 1).to_string(),
        &(tip.mediantime + 1).to_string(),
    );
    m.use_typed_tip();
    let v = m.register_view().unwrap();
    assert_eq!(v.typed_answer.as_deref(), Some("mr: no"));
    assert_eq!(m.step_record().unwrap().e, Some(1));
    assert!(v.seats[0].registered);
    assert_eq!(v.answer, None, "the step's own answer is untouched");
}

#[test]
fn c69p_c_continue_first_undone() {
    let mut m = preset_minted();
    // Step 5's card check not ticked: Continue opens step 5, where it is (C9-3 item 7).
    assert_eq!(m.continue_step(None), 6);
    m.set_card_checked(true);
    assert_eq!(m.continue_step(None), 7);
    // A record with nothing of steps 6 to 9 done: the same.
    let rec = m.step_record().unwrap().to_bytes();
    assert_eq!(m.continue_step(Some(&rec)), 7);
    // Steps 6 and 7 done: Register signers.
    let fake = EpochFake::new(vec![FirstEpoch::Epoch(1)]);
    open_step8(&mut m, &fake);
    let rec = m.step_record().unwrap().to_bytes();
    assert_eq!(m.continue_step(Some(&rec)), 9);
    // Build my own numbers its steps one higher; its title list says "Step 7: Engrave".
    let mut b = bmo_minted();
    assert_eq!(
        b.continue_step(None),
        6,
        "Backup kits, until the card check"
    );
    b.set_card_checked(true);
    assert_eq!(b.continue_step(None), 7);
    assert_eq!(b.rail()[6].title, "Engrave");
}

#[test]
fn c69p_d_head() {
    let (m, node, _sc) = preset_step9();
    assert_eq!(m.page_title(10), "First address");
    assert_eq!(m.page_intro(10), cr::FIRST_ADDRESS_INTRO);
    assert!(
        cr::FIRST_ADDRESS_INTRO.contains("registered signer"),
        "F-3: the intro names the registered signer"
    );
    assert_eq!(
        cr::FIRST_ADDRESS_INTRO,
        "The first deposit address of this Refugium, shown on a registered signer and ticked against this screen."
    );
    let v = m.first_address_view(&node).unwrap();
    assert_eq!(v.button_label, "Show the first address");
    assert_eq!(v.tick_label, "My signer shows this same address");
    assert!(v.button_enabled && v.address.is_none() && !v.tick_shown);
    assert_eq!(
        cr::FIRST_ADDRESS_COPY_WAITS,
        "Copy waits until your signer shows this same address."
    );
    // A Build my own card with two refuges: step 10 is the same page and has no refuge picker
    // (the field does not exist: the choice is step 9's, Register signers).
    let b = c69::bmo_two_refuges_minted();
    assert_eq!(b.page_title(10), "First address");
    assert_eq!(b.first_address_step(), 10);
}

#[test]
fn c69p_d_statuses_only_two() {
    let (mut m, _node, _sc) = preset_step9();
    // Steps 6 to 8 are done; step 9 is not until its tick; only Done or no status shows.
    for n in 7..=9usize {
        assert_eq!(m.rail()[n - 1].status, RailStatus::Done, "step {n}");
    }
    assert_eq!(m.rail()[9].status, RailStatus::None);
    // Needs attention only for a misengraving (steps 6 and 7) or a Refused seat (step 8).
    m.set_seat_registration(0, Some(cr::Registration::Refused));
    assert_eq!(m.rail()[8].status, RailStatus::Attention);
    assert_eq!(m.rail()[6].status, RailStatus::Done);
    assert_eq!(m.rail()[9].status, RailStatus::None);
    for n in 7..=10usize {
        assert!(matches!(
            m.rail()[n - 1].status,
            RailStatus::Done | RailStatus::Attention | RailStatus::None
        ));
    }
}

// ---- rw#170 s1 I-1/I-2 rows: the chained "done" rule (architect-rw170-done-rule R-1 to R-4) ----

/// Steps 6 to 9 done on the preset example and the run at Watching: the ready note shows.
fn chain_step9_done() -> (CreateModel, Node) {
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
    m.set_run_watching(true);
    assert!(
        m.ready_note().is_some(),
        "the ready note shows before the change"
    );
    (m, node)
}

/// Every hold of C9-8 for "step 9 not done", with `first` the first step not done (6 to 9).
fn assert_step9_not_done(m: &CreateModel, node: &Node, first: u8) {
    let rail = m.rail();
    for n in first..=10u8 {
        assert_ne!(
            rail[usize::from(n) - 1].status,
            RailStatus::Done,
            "step {n} is not done"
        );
    }
    for n in (first + 1)..=10u8 {
        assert!(!rail[usize::from(n) - 1].open, "step {n} is locked");
    }
    assert_eq!(
        m.ready_note(),
        None,
        "C9-8 item 3: the ready note needs every step 1 to 9 done"
    );
    let bar = m.action_bar(node).primary.unwrap();
    assert!(
        bar.label != "Open your Refugium" || !bar.enabled,
        "C9-8 item 4: T-EN-01 off"
    );
    assert!(
        !m.finish_due(node),
        "C9-8 item 2: the run does not start while step 9 is not done"
    );
    let card = m.finish_source().unwrap().card;
    assert_eq!(
        m.receive_wait_for(&card).as_deref(),
        Some(late_wait(first).as_str()),
        "C9-8 item 6 (E6-9): every hand-out waits, naming the first step not done"
    );
    let rec = m.step_record().unwrap().to_bytes();
    assert!(
        !cr::late::StepRecord::from_bytes(&rec).unwrap().step9_done(),
        "the saved record does not end the file's receive wait"
    );
    assert_eq!(
        m.continue_step(Some(&rec)),
        first,
        "Continue opens the first step not done"
    );
}

#[test]
fn c69_done_chain_untick_engrave() {
    let (mut m, node) = chain_step9_done();
    let r = m.engrave_rows().into_iter().find(|r| !r.label).unwrap();
    assert!(m.open_step(7));
    m.set_card_engraved(r.kit, &r.string, false);
    assert_step9_not_done(&m, &node, 7);
    // Ticked again: its spot-check block starts again (R-3), so step 7 is not done until it matches.
    m.set_card_engraved(r.kit, &r.string, true);
    assert_eq!(
        m.end_choice(),
        None,
        "ticking a counted row clears the Part 4 choice"
    );
    assert_step9_not_done(&m, &node, 7);
    m.set_end_choice(refugium_view::create::late::EndChoice::Wiped);
    assert_step9_not_done(&m, &node, 8);
    assert!(m.open_step(8));
    match_every_range(&mut m);
    assert!(
        m.ready_note().is_some(),
        "every step done again: the ready note shows again"
    );
    assert!(m.action_bar(&node).primary.unwrap().enabled || !m.finish_gate(&node).enabled);
    let card = m.finish_source().unwrap().card;
    assert_eq!(
        m.receive_wait_for(&card),
        None,
        "the receive wait ends again"
    );
}

#[test]
fn c69_done_chain_untick_closing() {
    let (mut m, node) = chain_step9_done();
    let line = m.closing_checklist().0[0].line.clone();
    assert!(m.open_step(8));
    m.set_closing_tick(&line, false);
    assert_step9_not_done(&m, &node, 8);
    m.set_closing_tick(&line, true);
    assert!(
        m.ready_note().is_some(),
        "ticked again: the ready note shows again"
    );
}

#[test]
fn c69_done_chain_seat_refused() {
    let (mut m, node) = chain_step9_done();
    assert!(m.open_step(9));
    m.set_seat_registration(0, Some(cr::Registration::Refused));
    assert_eq!(
        m.rail()[8].status,
        RailStatus::Attention,
        "a Refused seat: step 8 needs attention"
    );
    assert_step9_not_done(&m, &node, 9);
    // Saved and opened again: still not done, and the run does not start by itself.
    let rec = m.step_record().unwrap().to_bytes();
    m.apply_step_record(Some(&rec));
    assert_step9_not_done(&m, &node, 9);
    assert!(
        m.open_step(m.continue_step(Some(&rec))),
        "the reopen opens Register signers (saveload model.rs:1701)"
    );
    // Registered again: step 9's tick is kept, so step 9 is done again and the run may start.
    m.set_seat_registration(0, Some(cr::Registration::Registered));
    assert!(m.first_address_ticked());
    assert_eq!(m.rail()[9].status, RailStatus::Done);
    assert_eq!(m.finish_due(&node), m.finish_gate(&node).enabled);
}

#[test]
fn c69_done_chain_step9_bar_locked() {
    let (mut m, node) = chain_step9_done();
    let line = m.closing_checklist().0[0].line.clone();
    assert!(m.open_step(10));
    m.set_closing_tick(&line, false);
    let bar = m.action_bar(&node);
    let p = bar.primary.unwrap();
    assert_eq!(p.label, "Open your Refugium");
    assert!(!p.enabled, "T-EN-01 off while step 7 is not done");
    assert_eq!(
        bar.reason.as_deref(),
        Some(locked("First address").as_str())
    );
}

#[test]
fn c69_misengraved_saved_reopen() {
    let (mut m, row) = spot_model(Arc::new(StepPicker::default()));
    miss_twice(&mut m, &row);
    let mut typed: Vec<char> = FIXTURE.chars().collect();
    typed[10] = '0';
    let typed: String = typed.into_iter().collect();
    m.set_spot_whole_text(row.kit, FIXTURE, &typed);
    assert_eq!(m.rail()[6].status, RailStatus::Attention);
    assert_eq!(
        m.end_choice(),
        None,
        "the mismatch clears the Part 4 choice too"
    );
    let rec = m.step_record().unwrap().to_bytes();
    assert_eq!(
        m.continue_step(Some(&rec)),
        7,
        "Continue opens Engrave, the step not done"
    );
    m.apply_step_record(Some(&rec));
    assert!(
        m.open_step(m.continue_step(Some(&rec))),
        "the reopen opens Engrave (saveload model.rs:1701)"
    );
    assert_eq!(
        m.rail()[6].status,
        RailStatus::Attention,
        "the misengraving survives a reopen"
    );
    assert_eq!(m.rail()[7].status, RailStatus::Attention);
    let v = m
        .spot_rows()
        .into_iter()
        .find(|v| v.string == FIXTURE)
        .unwrap();
    assert!(v.misengraved.is_some(), "T-CE-15 shows again");
}

#[test]
fn c6e_old_record_resave() {
    // E6-9 (amended): an item saved before the engrave build reads Part 1, md1 and the Part 4
    // choice as empty; saving it again clears its done flags. Continue opens step 6 and
    // Receive's wait names Engrave.
    let (mut m, _node) = chain_step9_done();
    let rec = m.step_record().unwrap();
    assert!(rec.live && rec.done == [true; 4], "fixture: live, all done");
    let mut v: serde_json::Value = serde_json::from_slice(&rec.to_bytes()).unwrap();
    for k in ["seeds", "md1", "end"] {
        v.as_object_mut().unwrap().remove(k);
    }
    let old = serde_json::to_vec(&v).unwrap();
    assert!(
        cr::late::StepRecord::from_bytes(&old).unwrap().step9_done(),
        "the old file ends Receive's wait"
    );
    m.apply_step_record(Some(&old));
    assert!(m.is_live(), "still live");
    let card = m.finish_source().unwrap().card;
    let cs = m.continue_step(Some(&old));
    assert_eq!(cs, 7, "Continue opens Engrave");
    assert!(m.open_step(cs), "step 6 opens");
    let resaved = m.step_record().unwrap();
    assert!(resaved.live);
    assert_eq!(resaved.done, [false; 4], "saving again clears the flags");
    assert!(
        !cr::late::StepRecord::from_bytes(&resaved.to_bytes())
            .unwrap()
            .step9_done()
    );
    assert_eq!(m.receive_wait_for(&card).as_deref(), Some(ENGRAVE_WAIT));
    let cs = m.continue_step(Some(&resaved.to_bytes()));
    assert_eq!(cs, 7);
    assert!(m.open_step(cs));
    // The Continue question's preview runs on a model with no card: the file alone decides, and
    // an old record opens step 6 (its flags all say done).
    assert_eq!(cr::CreateModel::new().continue_step(Some(&old)), 7);
}

#[test]
fn c6e_wait_file_engrave() {
    // E6-9: a saved file not open names the first step not done: a re-saved old record
    // (flags all false) reads Engrave.
    let m = preset_minted();
    assert_eq!(file_wait(&m, [false; 4]).as_deref(), Some(ENGRAVE_WAIT));
}

// ---- rw#241 review fold (s2 I6): rw#240's step-9 checks on a combined preset set ---------------

/// `owner-heir` with `2of3-heir` (five seats, two refuges of 2 and 4 seats), Minted through
/// mr's real `create` over a scripted Core.
fn combined_minted() -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(c69::NOW);
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    assert!(m.start_toggle_preset("2of3-heir").is_ok());
    c69::ready(&mut m);
    c69::mint_now(&mut m);
    assert!(m.minted().is_some(), "the combined set mints");
    m
}

/// What mr hands out as address 0 of refuge `k`'s wallet of `m`'s Minted card at its kept tip
/// and epoch, on the receive or the change branch.
fn refuge_address(m: &CreateModel, k: usize, change: bool) -> String {
    use mr_codec::api::{AddressRequest, GuardRequest, KeyRequest, SeatCheckRequest, TipRequest};
    let r = m.step_record().unwrap();
    let (e, tip) = (r.e.unwrap(), r.tip.unwrap());
    let held = refugium_view::create::finish::held_inputs(&m.finish_source().unwrap()).unwrap();
    c69::big(move || {
        let req = AddressRequest {
            card: held.card.clone(),
            epoch: e,
            slot: 0,
            shape: (k > 0).then_some(k),
            index: 0,
            change,
            keys: KeyRequest {
                keys: held.plates.clone(),
                ..KeyRequest::default()
            },
            tip: TipRequest {
                height: tip.0 as u32,
                time: tip.1 as u32,
                accept_tip: false,
            },
            guards: GuardRequest {
                min_lead: 180,
                ..GuardRequest::default()
            },
            seat_checks: SeatCheckRequest {
                seat_check: held
                    .seat_checks
                    .iter()
                    .map(|s| mr_codec::seatcheck::parse(s).unwrap())
                    .collect(),
            },
            ..AddressRequest::default()
        };
        let mut io = mr_codec::api::ScriptedIo::new("");
        mr_codec::api::address(req, mr_codec::api::Network::Signet, &mut io)
            .result
            .unwrap()
            .1
            .unwrap()
    })
}

/// The combined card with refuge `k` chosen, its signers registered and step 9 open.
fn combined_step9(k: usize) -> (CreateModel, Node, refugium_node::fake::ScriptedCore) {
    let mut m = combined_minted();
    tick_all(&mut m);
    assert!(m.open_step(m.first_late_step() + 1));
    match_every_range(&mut m);
    tick_closing(&mut m);
    assert!(m.open_step(m.first_late_step() + 2));
    assert!(k == 0 || m.choose_refuge(k), "refuge {k} is chosen");
    let seats = m.register_view().unwrap().seats.len();
    assert_eq!(seats, [2, 4][k], "refuge {k}'s own seats");
    for s in 0..seats {
        m.set_seat_registration(s, Some(cr::Registration::Registered));
    }
    let step = m.first_address_step();
    assert!(m.open_step(step), "step {step} opens");
    let (node, sc) = connected(324_700);
    (m, node, sc)
}

/// The handoff's walk (line 119) on one refuge of a combined set: step 9 compares both
/// address branches of THAT refuge's wallet, a change address Core disputes refuses and keeps
/// the Receive hand-outs waiting, and a reopened tick alone releases nothing.
fn combined_step9_walk(k: usize) {
    let wait = Some("Finish First address first.".to_owned());
    let (mut m, mut node, sc) = combined_step9(k);
    let tip = m.mint_replay().unwrap().tip;
    let tip = (tip.blocks, tip.mediantime);
    let card = m.finish_source().unwrap().card;
    let (receive, change) = (refuge_address(&m, k, false), refuge_address(&m, k, true));
    assert_ne!(receive, change, "the two branches differ");
    assert_eq!(m.receive_wait_for(&card), wait, "before any check");

    // Core's change address is another (the receive address): refused, no tick, still waits.
    let done = c69::first_addresses_done(&mut m, &mut node, &sc, &receive, &receive, tip);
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
    m.set_first_address_tick(true);
    assert!(
        !m.first_address_ticked(),
        "no tick for a pair Core disputes"
    );
    assert_eq!(
        m.receive_wait_for(&card),
        wait,
        "after a failed change check"
    );

    // Both branches agree: Core is asked for both, this refuge's address shows.
    let before = sc.calls().len();
    let done = c69::first_addresses_done(&mut m, &mut node, &sc, &receive, &change, tip);
    m.finish_first_address(&mut node, done);
    let asked = sc.calls()[before..]
        .iter()
        .filter(|c| **c == refugium_node::core::Method::DeriveAddresses)
        .count();
    assert_eq!(asked, 2);
    let v = m.first_address_view(&node).unwrap();
    assert_eq!(v.address.as_deref(), Some(receive.as_str()));
    assert!(v.tick_shown);
    m.set_first_address_tick(true);
    assert!(m.first_address_ticked());
    assert_eq!(m.receive_wait_for(&card), None, "checked and ticked");

    // Opened again: the saved tick alone holds the hand-outs until a change check runs again.
    let rec = m.step_record().unwrap().to_bytes();
    m.apply_step_record(Some(&rec));
    assert!(m.first_address_ticked());
    assert_eq!(m.receive_wait_for(&card), wait, "saved tick alone");
    let done = c69::first_addresses_done(&mut m, &mut node, &sc, &receive, &change, tip);
    m.finish_first_address(&mut node, done);
    assert_eq!(m.receive_wait_for(&card), None, "after a good change check");
}

#[test]
fn rw241_s2_i6_combined_step9_checks_both_branches_of_refuge_0() {
    combined_step9_walk(0);
}

#[test]
fn rw241_s2_i6_combined_step9_checks_both_branches_of_refuge_1() {
    combined_step9_walk(1);
}

// ---- rw#241 s1 I1 ruling (architect-rw241-i1-1204, option B): one checked wallet per card ------

/// Steps 8 and 9 serve one wallet of the card (STOP-4; C9-7 item 2). Once that wallet's
/// change check ran in memory and its tick is ticked, every hand-out on the card is released,
/// the card's other refuges included: they were neither registered at step 8 nor checked at
/// step 9, and each of their hand-outs runs Receive's own Core-against-mr comparison.
#[test]
fn rw241_i1_one_checked_wallet_releases_the_whole_card() {
    let wait = Some("Finish First address first.".to_owned());
    let (mut m, mut node, sc) = combined_step9(1);
    let tip = m.mint_replay().unwrap().tip;
    let tip = (tip.blocks, tip.mediantime);
    let card = m.finish_source().unwrap().card;
    // Refuge 1 is the wallet steps 8 and 9 serve; refuge 0 can no longer be chosen.
    assert_eq!(m.step_record().unwrap().k, 1);
    assert!(!m.choose_refuge(0), "live: the refuge radios are disabled");
    assert_eq!(m.receive_wait_for(&card), wait, "before step 9");
    let (receive, change) = (refuge_address(&m, 1, false), refuge_address(&m, 1, true));
    assert_ne!(
        receive,
        refuge_address(&m, 0, false),
        "refuge 0 is another wallet"
    );
    let done = c69::first_addresses_done(&mut m, &mut node, &sc, &receive, &change, tip);
    m.finish_first_address(&mut node, done);
    m.set_first_address_tick(true);
    assert!(m.first_address_ticked());
    assert_eq!(
        m.receive_wait_for(&card),
        None,
        "refuge 1's check releases every hand-out on the card, refuge 0's included"
    );
}

// ---- RW-2 group C: the Open walk (spec 3.3.2 to 3.3.7, counting rule 3.3.4) -----------

fn wseed(letter: char, person: &str) -> WalkSeed {
    WalkSeed {
        letter,
        person: person.to_owned(),
        label: format!("SEED {letter}"),
        fp: "0a1b2c3d".to_owned(),
        root: None,
        brought: false,
        passphrase: false,
    }
}

fn wsets(v: &[&[u8]]) -> mr_codec::paths::Quorum {
    mr_codec::paths::Quorum::Sets(v.iter().map(|s| s.iter().copied().collect()).collect())
}

fn wpath(v: &[&[u8]], locked: bool) -> WalkPath {
    WalkPath {
        quorum: wsets(v),
        keys: v.iter().flat_map(|s| s.iter().copied()).collect(),
        locked,
    }
}

fn wrefuge(name: &str, letters: &str, paths: Vec<WalkPath>) -> WalkRefuge {
    WalkRefuge {
        name: name.to_owned(),
        epoch: 0,
        first_address: format!("tb1q{}0", name.to_lowercase()),
        seat_letters: letters.chars().collect(),
        paths,
    }
}

fn winput(seeds: Vec<WalkSeed>, refuges: Vec<WalkRefuge>) -> WalkInput {
    WalkInput {
        seeds,
        refuges,
        hot: None,
        phone_label: None,
        connected: false,
        skip: false,
        network: "signet".to_owned(),
    }
}

fn abc() -> Vec<WalkSeed> {
    vec![wseed('A', "Ann"), wseed('B', "Bo"), wseed('C', "Cy")]
}

/// Answers OP-FP and OP-ADDR "matches" for seed `l` at refuge `k`.
fn wcount(w: &mut Walk, l: char, k: usize) {
    assert!(w.answer_fp(l, true).is_none());
    assert!(w.answer_addr(l, k, true).is_some());
}

#[test]
fn rv_locked_heir_alone_lifts_owner_heir() {
    let r = wrefuge(
        "Family",
        "AB",
        vec![wpath(&[&[0]], false), wpath(&[&[1]], true)],
    );
    let mut w = Walk::new(winput(abc(), vec![r]));
    assert!(!w.limit_lifted(0));
    wcount(&mut w, 'B', 0);
    assert!(
        w.limit_lifted(0),
        "the heir's locked path counts alone (D20, DS-11)"
    );
}

#[test]
fn rv_fp_mismatch_not_counted() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut w = Walk::new(winput(abc(), vec![r]));
    assert_eq!(
        w.answer_fp('A', false).as_deref(),
        Some(
            "This device does not hold seed A with its passphrase, so it is not counted. Check the words against the backup SEED A and the passphrase, then load it again."
        )
    );
    assert!(w.answer_addr('A', 0, true).is_none());
    assert!(!w.is_counted('A', 0));
    assert!(!w.limit_lifted(0), "the address match alone counts nothing");
}

#[test]
fn rv_open_address_differs_not_counted() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut w = Walk::new(winput(abc(), vec![r]));
    w.answer_fp('A', true);
    assert_eq!(
        w.answer_addr('A', 0, false).as_deref(),
        Some(
            "This device's address for Savings differs, so it does not count toward spending. Its fingerprint matched, so its seed is right: on the device, pick the registration of Savings made just now (not an older one, and on signet), show its first address again and compare; if it still differs, register again. Until the registered devices can spend, send only to the first address Receive shows."
        )
    );
    assert!(
        !w.is_counted('A', 0),
        "\"No, it is different\" counts nothing"
    );
    assert!(!w.limit_lifted(0));
    // A brought seed adds its sentence.
    let mut seeds = abc();
    seeds[0].brought = true;
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut w = Walk::new(winput(seeds, vec![r]));
    w.answer_fp('A', true);
    let t = w.answer_addr('A', 0, false).unwrap();
    assert!(t.ends_with(
        " If this device held this seed before the sitting, the words typed in the sitting may differ from it: load the device from the sitting's backup."
    ));
}

#[test]
fn rv_open_address_match_counts() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut w = Walk::new(winput(abc(), vec![r]));
    w.answer_fp('A', true);
    assert!(!w.is_counted('A', 0), "not before the address answer");
    assert!(w.answer_addr('A', 0, true).is_some());
    assert!(w.is_counted('A', 0), "counted on Yes");
    assert!(w.limit_lifted(0));
}

#[test]
fn rv_open_load_texts_after_skip() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut input = winput(abc(), vec![r]);
    let plain = Walk::new(input.clone());
    let t = plain.seed_text(SeedScreen::Load('A'));
    assert!(t.contains("from its backup SEED A."), "{t}");
    input.skip = true;
    let w = Walk::new(input);
    assert_eq!(
        w.seed_text(SeedScreen::Load('A')),
        "Load seed A into Ann's signing device from the words written down at the sitting (shown once there, never checked). If seed A has a passphrase, set it on the device too. Type the words only on the device."
    );
    assert!(!w.seed_text(SeedScreen::Load('A')).contains("backup"));
    assert!(w.devices_intro().starts_with(
        "Backups were skipped in the sitting (test network): load each seed from the words written down there."
    ));
}

#[test]
fn rv_needed_never_names_phone_seed() {
    let mut seeds = abc();
    seeds.push(wseed('D', "Di"));
    let hot_only = wrefuge("Hot", "AD", vec![wpath(&[&[0, 1]], false)]);
    let mixed = wrefuge(
        "Mixed",
        "ADB",
        vec![wpath(&[&[0, 1]], false), wpath(&[&[0, 2]], false)],
    );
    let mut input = winput(seeds, vec![hot_only, mixed]);
    input.hot = Some('D');
    let mut w = Walk::new(input);
    wcount(&mut w, 'A', 0);
    assert!(!w.limit_lifted(0));
    assert_eq!(
        w.answer_addr('A', 0, true).as_deref(),
        Some(
            "Seed A's device is registered for Hot. Every way to spend from Hot also needs the phone wallet's key, which Refugium Wallet cannot check as a signing device: send only to the first address Receive shows."
        )
    );
    assert_eq!(
        w.receive_hot_text(0).as_deref(),
        Some(
            "Only the first address is shown: every way to spend from Hot needs the phone wallet's key, and Refugium Wallet cannot check a phone wallet as a signing device for Hot. Send only to this first address."
        )
    );
    assert!(w.needed(0, false).is_empty());
    // The second refuge has a path without the hot seat: its needed set is the other seed.
    assert_eq!(w.needed(1, false), vec!['A', 'B']);
    assert_eq!(
        w.answer_addr('A', 1, true).as_deref(),
        Some(
            "Seed A's device is registered for Mixed. Not enough to spend from Mixed yet: also register seed B (Bo)."
        )
    );
    assert!(w.receive_hot_text(1).is_none());
}

#[test]
fn rv_counted_text_names_lock_when_only_locked_path_counts() {
    let r = wrefuge(
        "Vault",
        "ABC",
        vec![wpath(&[&[0, 1]], false), wpath(&[&[2]], true)],
    );
    let mut w = Walk::new(winput(abc(), vec![r]));
    w.answer_fp('C', true);
    assert_eq!(
        w.answer_addr('C', 0, true).as_deref(),
        Some(
            "Seed C's device is registered for Vault. The registered devices can spend from Vault only after its time lock: Receive shows new addresses. To spend sooner, also register seed A (Ann) and seed B (Bo)."
        )
    );
    // Nothing unlocked is left to name: the last sentence is dropped.
    let r = wrefuge("Vault", "C", vec![wpath(&[&[0]], true)]);
    let mut w = Walk::new(winput(abc(), vec![r]));
    w.answer_fp('C', true);
    assert_eq!(
        w.answer_addr('C', 0, true).as_deref(),
        Some(
            "Seed C's device is registered for Vault. The registered devices can spend from Vault only after its time lock: Receive shows new addresses."
        )
    );
}

#[test]
fn rv_multisig_8_of_16_counts_by_groups() {
    let letters: Vec<char> = ('A'..='P').collect();
    let seeds: Vec<WalkSeed> = letters.iter().map(|c| wseed(*c, "Pat")).collect();
    let q = mr_codec::paths::Quorum::Groups {
        mand: Default::default(),
        groups: vec![(8, (0u8..16).collect())],
    };
    let r = WalkRefuge {
        name: "Council".to_owned(),
        epoch: 0,
        seat_letters: letters.clone(),
        first_address: "tb1qcouncil0".to_owned(),
        paths: vec![WalkPath {
            keys: (0u8..16).collect(),
            quorum: q,
            locked: false,
        }],
    };
    let mut w = Walk::new(winput(seeds, vec![r]));
    for l in &letters[..7] {
        wcount(&mut w, *l, 0);
    }
    assert!(!w.limit_lifted(0), "7 counted seeds keep the limit");
    wcount(&mut w, letters[7], 0);
    assert!(w.limit_lifted(0), "8 lift it");
}

#[test]
fn rv_open_node_screen_hidden_when_connected() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut input = winput(abc(), vec![r]);
    let w = Walk::new(input.clone());
    assert_eq!(w.screens()[0], Screen::Node);
    assert_eq!(
        w.node_screen(),
        Some((
            "Connect your node".to_owned(),
            vec!["Connect".to_owned(), "Skip".to_owned()]
        ))
    );
    input.connected = true;
    let w = Walk::new(input);
    assert!(!w.screens().contains(&Screen::Node));
    assert_eq!(w.screens()[0], Screen::Devices);
    assert_eq!(w.screen(), Screen::Devices);
    assert!(w.node_screen().is_none());
}

#[test]
fn rv_open_signing_devices_rows_three_states() {
    let mut seeds = abc();
    seeds[1].brought = true;
    seeds.push(wseed('D', "Di"));
    seeds.push(WalkSeed {
        root: Some(1),
        ..wseed('E', "Ed")
    });
    let r = wrefuge("Savings", "ABCE", vec![wpath(&[&[0, 1], &[2, 3]], false)]);
    let mut input = winput(seeds, vec![r]);
    input.hot = Some('D');
    let mut w = Walk::new(input);
    wcount(&mut w, 'C', 0);
    let rows = w.device_rows();
    let letters: Vec<char> = rows.iter().map(|r| r.letter).collect();
    assert_eq!(
        letters,
        vec!['A', 'B', 'C', 'E'],
        "no phone wallet, no root rows"
    );
    assert_eq!(rows[0].text, "Seed A, Ann: not on a device yet");
    assert_eq!(rows[0].buttons, vec!["Load and register"]);
    assert_eq!(
        rows[1].text,
        "Seed B, Bo: typed in at the sitting. If its own device still holds it, choose Register."
    );
    assert_eq!(rows[1].buttons, vec!["Register", "Load and register"]);
    assert_eq!(
        rows[2].text,
        "Seed C, Cy: on a device, registered for Savings"
    );
    assert_eq!(
        rows[2].buttons,
        vec![
            "Register another refuge",
            "This device no longer holds seed C"
        ]
    );
}

#[test]
fn rv_open_load_and_register_texts() {
    let mut seeds = abc();
    seeds[2].root = Some(2);
    seeds[2].passphrase = true;
    let r0 = wrefuge("Savings", "AB", vec![wpath(&[&[0, 1]], false)]);
    let r1 = wrefuge("Spare", "AC", vec![wpath(&[&[0]], false)]);
    let w = Walk::new(winput(seeds, vec![r0, r1]));
    assert_eq!(
        w.seed_text(SeedScreen::Load('A')),
        "Load seed A into Ann's signing device from its backup SEED A. Restoring replaces the seed the device holds now: use a new device, or one whose own seed is backed up and holds no funds you need it for. On the device, choose to restore an existing seed and type the words from the backup, in order, never its ms1 string; if the backup holds only its ms1 string, decode it to words on the offline computer first, as its kit note says. If seed A has a passphrase, set it on the device too. Type the words only on the device, never on this computer or a phone. This also tests the backup."
    );
    assert_eq!(
        w.seed_text(SeedScreen::Load('C')),
        "Seed C grows from root 2, and root 2's plate is never loaded on a device. On the offline computer, run mr-sitting child --network signet --letters C, type root 2's plate when it asks, and root 2's passphrase if it has one, and type the words it prints for seed C into the device, with seed C's passphrase if it has one."
    );
    assert_eq!(
        w.seed_text(SeedScreen::Reg('A', 1)),
        "Register Spare on the device: save the registration file to its card, or show it as a QR code, and accept it on the device. Register it with the Coldcard's Skip Checks setting off."
    );
    assert_eq!(
        w.seed_text(SeedScreen::Addr('A', 0)),
        "On the device, show the first address of Savings (index 0). Does it show this one? tb1qsavings0"
    );
    // OP-REG once per refuge that has a seat of the seed, not once per seed.
    assert_eq!(
        w.seed_screens('A', false),
        vec![
            SeedScreen::Load('A'),
            SeedScreen::Fp('A'),
            SeedScreen::Reg('A', 0),
            SeedScreen::Addr('A', 0),
            SeedScreen::Counted('A', 0),
            SeedScreen::Reg('A', 1),
            SeedScreen::Addr('A', 1),
            SeedScreen::Counted('A', 1),
        ]
    );
    assert_eq!(
        w.seed_screens('B', true),
        vec![
            SeedScreen::Fp('B'),
            SeedScreen::Reg('B', 0),
            SeedScreen::Addr('B', 0),
            SeedScreen::Counted('B', 0),
        ]
    );
    let mut w = w;
    w.answer_fp('A', true);
    let t = w.reg_refused_text('A', 1);
    assert!(t.starts_with("The signer refused it."), "{t}");
    assert!(t.ends_with(
        " This device's fingerprint matched, so its seed is right. If it says the policy is too large or not supported, this device type cannot hold Spare: register Spare on another type of device."
    ));
}

#[test]
fn rv_open_counted_text_forms_one_and_three() {
    let r = wrefuge(
        "Savings",
        "ABC",
        vec![wpath(&[&[0, 1], &[0, 2], &[1, 2]], false)],
    );
    let mut w = Walk::new(winput(abc(), vec![r]));
    w.answer_fp('A', true);
    assert_eq!(
        w.answer_addr('A', 0, true).as_deref(),
        Some(
            "Seed A's device is registered for Savings. Not enough to spend from Savings yet: also register seed B (Bo)."
        ),
        "form three"
    );
    w.answer_fp('B', true);
    assert_eq!(
        w.answer_addr('B', 0, true).as_deref(),
        Some(
            "Seed B's device is registered for Savings. The registered devices can now spend from Savings: Receive shows new addresses."
        ),
        "form one"
    );
}

#[test]
fn rv_needed_names_first_path_first_set_by_seat_order() {
    // Two paths tie at two seeds: the first path wins.
    let r = wrefuge(
        "Tie",
        "ABCD",
        vec![wpath(&[&[0, 1]], false), wpath(&[&[2, 3]], false)],
    );
    let mut seeds = abc();
    seeds.push(wseed('D', "Di"));
    let w = Walk::new(winput(seeds.clone(), vec![r]));
    assert_eq!(w.needed(0, false), vec!['A', 'B']);
    assert_eq!(w.needed_text(&['A', 'B']), "seed A (Ann) and seed B (Bo)");
    assert_eq!(
        w.needed_text(&['A', 'B', 'C']),
        "seed A (Ann), seed B (Bo) and seed C (Cy)"
    );
    assert_eq!(w.needed_text(&['A']), "seed A (Ann)");
    // Within one path the first minimal set by seat order wins; a shorter set of a later path
    // beats a longer set of an earlier one.
    let r = wrefuge(
        "Order",
        "ABCD",
        vec![wpath(&[&[0, 2], &[1, 2]], false), wpath(&[&[3]], false)],
    );
    let w = Walk::new(winput(seeds.clone(), vec![r]));
    assert_eq!(w.needed(0, false), vec!['D']);
    let r = wrefuge("Order", "ABCD", vec![wpath(&[&[0, 2], &[1, 2]], false)]);
    let w = Walk::new(winput(seeds, vec![r]));
    assert_eq!(w.needed(0, false), vec!['A', 'C']);
}

#[test]
fn rv_device_no_longer_holds_clears_counts() {
    let r0 = wrefuge("One", "A", vec![wpath(&[&[0]], false)]);
    let r1 = wrefuge("Two", "A", vec![wpath(&[&[0]], false)]);
    let mut w = Walk::new(winput(abc(), vec![r0, r1]));
    w.answer_fp('A', true);
    w.answer_addr('A', 0, true);
    w.answer_addr('A', 1, true);
    assert!(w.limit_lifted(0) && w.limit_lifted(1));
    w.clear_device('A');
    assert!(!w.is_counted('A', 0) && !w.is_counted('A', 1));
    assert!(
        !w.limit_lifted(0) && !w.limit_lifted(1),
        "every refuge, not one"
    );
    assert!(
        w.record()
            .devices
            .iter()
            .all(|d| d.letter != 'A' || d.counts.is_empty())
    );
}

#[test]
fn rv_phone_step_text_and_rows() {
    let mut input = winput(abc(), vec![]);
    assert!(Walk::new(input.clone()).phone_screen(&[]).is_none());
    input.hot = Some('D');
    input.phone_label = Some("HOT SEED L".to_owned());
    let rows: Vec<String> = [86, 84, 49, 44]
        .iter()
        .map(|a| format!("BIP {a}: tb1qexample{a}"))
        .collect();
    let mut w = Walk::new(input.clone());
    let p = w.phone_screen(&rows).unwrap();
    assert_eq!(p.title, "Phone wallet");
    assert_eq!(
        p.text,
        "Type the words from the backup titled HOT SEED L into your phone wallet app, as a restored wallet. Which of these does the app show as its first receive address?"
    );
    assert_eq!(p.rows, rows);
    assert_eq!(p.none_label, "None of these");
    assert_eq!(p.buttons, vec!["Skip"]);
    assert!(!p.text.contains("Where do they go?"), "W2_W_01 removed");
    assert!(!p.text.contains("waits for"), "the T_EN_03 gate is removed");
    assert_eq!(
        w.answer_phone(None),
        "Then the app uses another account or address type: set it to one of the four above, or type the words again."
    );
    assert_eq!(
        w.answer_phone(Some(86)),
        "Watching the phone wallet: its first address matches BIP 86."
    );
    assert_eq!(w.record().phone, "matched BIP 86");
    input.skip = true;
    let p = Walk::new(input).phone_screen(&rows).unwrap();
    assert_eq!(
        p.text,
        "Type the phone wallet's words written down at the sitting into your phone wallet app, as a restored wallet. Which of these does the app show as its first receive address?"
    );
}

#[test]
fn rv_test_receive_spend_three_states() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut input = winput(abc(), vec![r]);
    let mut w = Walk::new(input.clone());
    let t = w.test_screen();
    assert_eq!(t.title, "Test receive and spend");
    assert_eq!(
        t.text,
        "Available once the registered devices can spend from a refuge. Register them first."
    );
    assert_eq!(t.buttons, vec!["Skip"]);
    wcount(&mut w, 'A', 0);
    let t = w.test_screen();
    assert_eq!(t.text, "Connect a node first.");
    assert_eq!(t.buttons, vec!["Connect your node", "Skip"]);
    input.connected = true;
    let mut w = Walk::new(input.clone());
    wcount(&mut w, 'A', 0);
    let t = w.test_screen();
    assert_eq!(
        t.text,
        "Send a small amount to Savings's first address from another wallet, then spend it back with your signing devices: that checks the whole way before a real deposit. On signet, get test coins from a faucet."
    );
    assert_eq!(t.buttons, vec!["Open Receive", "Open Send", "Done", "Skip"]);
    input.network = "main".to_owned();
    let mut w = Walk::new(input);
    wcount(&mut w, 'A', 0);
    assert!(!w.test_screen().text.contains("faucet"));
}

#[test]
fn rv_finish_button_and_ready_note() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let w = Walk::new(winput(abc(), vec![r]));
    // Nothing of the walk is done: the finish gate is the import alone.
    let f = w.finish_screen(true);
    assert_eq!(f.button, "Open your Refugium");
    assert_eq!(f.ready_note, "Your Refugium is ready");
    assert!(f.enabled);
    assert!(!w.finish_screen(false).enabled);
}

#[test]
fn open_walk_screens_have_skip_and_back_model() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let w = Walk::new(winput(abc(), vec![r]));
    for s in w.seed_screens('A', false) {
        let b = w.seed_buttons(s);
        assert!(b.contains(&"Skip".to_owned()), "{s:?}: {b:?}");
        assert!(b.contains(&"Back".to_owned()), "{s:?}: {b:?}");
    }
    assert_eq!(
        w.seed_buttons(SeedScreen::Fp('A')),
        vec!["It matches", "It does not match", "Skip", "Back"]
    );
    assert_eq!(
        w.seed_buttons(SeedScreen::Addr('A', 0)),
        vec!["Yes, it matches", "No, it is different", "Skip", "Back"]
    );
}

#[test]
fn walk_resumes_at_first_screen_not_done_or_skipped() {
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut seeds = abc();
    seeds.push(wseed('D', "Di"));
    let mut input = winput(seeds, vec![r]);
    input.hot = Some('D');
    input.phone_label = Some("HOT SEED L".to_owned());
    let mut w = Walk::new(input.clone());
    assert_eq!(
        w.screens(),
        vec![
            Screen::Node,
            Screen::Devices,
            Screen::Phone,
            Screen::Test,
            Screen::Finish
        ]
    );
    w.skip();
    w.done();
    assert_eq!(w.screen(), Screen::Phone);
    assert_eq!(w.record().node, "skipped");
    let kept = WalkRecord::from_bytes(&w.record().to_bytes()).unwrap();
    let w2 = Walk::resume(input, kept);
    assert_eq!(
        w2.screen(),
        Screen::Phone,
        "not screen 1, and no skipped screen again"
    );
}

// Keeps the record types used by the save-file row in scope for this file.
#[allow(dead_code)]
fn _walk_types(_: CountRecord, _: DeviceRecord) {}

// ---- RW-2 group D: Receive per (k, e) (spec 3.3.8) ---------------------------------------

fn two_of_three(name: &str) -> WalkRefuge {
    wrefuge(
        name,
        "ABC",
        vec![wpath(&[&[0, 1], &[0, 2], &[1, 2]], false)],
    )
}

#[test]
fn rv_receive_first_only_until_path_counts() {
    let mut w = Walk::new(winput(abc(), vec![two_of_three("Savings")]));
    assert_eq!(w.receive_limit(0), Some(1), "index 0 only");
    let n = w.receive_note(0).unwrap();
    assert_eq!(n.condition, RcvCondition::None);
    assert_eq!(
        n.text,
        "Only the first address is shown: no signing device is registered for Savings yet, and spending from it needs registered devices that can complete one of its spending paths. Register them under Signing devices."
    );
    wcount(&mut w, 'A', 0);
    let n = w.receive_note(0).unwrap();
    assert_eq!(n.condition, RcvCondition::Part);
    assert_eq!(
        n.text,
        "Only the first address is shown: the devices registered for Savings so far (seed A (Ann)) cannot spend from it on their own. Also register seed B (Bo)."
    );
    assert_eq!(
        w.receive_limit(0),
        Some(1),
        "one of a 2-of-3 does not lift it"
    );
    wcount(&mut w, 'B', 0);
    assert!(w.receive_note(0).is_none());
    assert_eq!(w.receive_limit(0), None, "lifted after two");
}

#[test]
fn rv_epoch_change_reapplies_limit() {
    let mut w = Walk::new(winput(abc(), vec![two_of_three("Savings")]));
    wcount(&mut w, 'A', 0);
    wcount(&mut w, 'B', 0);
    assert_eq!(w.receive_limit(0), None);
    w.set_epoch(0, 1);
    assert_eq!(
        w.receive_limit(0),
        Some(1),
        "the limit applies again at e+1"
    );
    let n = w.receive_note(0).unwrap();
    assert_eq!(n.condition, RcvCondition::Epoch);
    assert_eq!(
        n.text,
        "Savings moved to new addresses (a new lock period). Register its new spending rules on your devices and match its new first address; until then only its new first address is shown."
    );
    assert!(!w.is_counted('A', 0), "counts are keyed by epoch");
    // Counted again at e+1: the limit lifts.
    wcount(&mut w, 'A', 0);
    wcount(&mut w, 'B', 0);
    assert_eq!(w.receive_limit(0), None);
}

#[test]
fn rv_receive_condition_precedence() {
    let mut seeds = abc();
    seeds.push(wseed('D', "Di"));
    let hot = wrefuge("Hot", "AD", vec![wpath(&[&[0, 1]], false)]);
    let moved = two_of_three("Moved");
    let none = two_of_three("None");
    let part = two_of_three("Part");
    let mut input = winput(seeds, vec![hot, moved, none, part]);
    input.hot = Some('D');
    let mut w = Walk::new(input);
    wcount(&mut w, 'A', 0);
    wcount(&mut w, 'A', 1);
    wcount(&mut w, 'A', 3);
    w.set_epoch(0, 1);
    w.set_epoch(1, 1);
    let cond = |k: usize| w.receive_note(k).unwrap().condition;
    assert_eq!(
        cond(0),
        RcvCondition::Hot,
        "HOT before EPOCH, NONE and PART"
    );
    assert_eq!(cond(1), RcvCondition::Epoch, "EPOCH before NONE");
    assert_eq!(cond(2), RcvCondition::None, "NONE before PART");
    assert_eq!(cond(3), RcvCondition::Part);
    for k in 0..4 {
        assert_eq!(w.receive_limit(k), Some(1), "index 0 only, refuge {k}");
    }
    assert!(w.receive_note(0).unwrap().text.starts_with(
        "Only the first address is shown: every way to spend from Hot needs the phone wallet's key"
    ));
}

#[test]
fn rv_receive_skip_sentence_added() {
    let mut input = winput(abc(), vec![two_of_three("Savings")]);
    let w = Walk::new(input.clone());
    assert_eq!(w.receive_note(0).unwrap().skip_note, None);
    input.skip = true;
    let w = Walk::new(input);
    let n = w.receive_note(0).unwrap();
    assert_eq!(
        n.skip_note.as_deref(),
        Some("Backups were skipped in the sitting (test network).")
    );
    assert_eq!(
        n.condition,
        RcvCondition::None,
        "under the condition, not instead of it"
    );
}

/// Ruling 12-09 on builder choice 4 (provisional, parked for Brian): a path with an empty key
/// set is never counted and never lifts the limit, whatever is registered.
#[test]
fn rv_keyless_path_never_counts_and_never_lifts_the_limit() {
    let keyless = wpath(&[&[]], false);
    let alone = wrefuge("Alone", "A", vec![keyless.clone()]);
    let mut w = Walk::new(winput(abc(), vec![alone]));
    assert!(!w.limit_lifted(0), "nothing registered, nothing lifted");
    w.answer_fp('A', true);
    w.answer_addr('A', 0, true);
    assert!(!w.limit_lifted(0), "a keyless path is not a way to spend");
    assert!(w.needed(0, false).is_empty(), "and it names nobody needed");
    // With a real path beside it, only the real path lifts the limit.
    let both = wrefuge("Both", "AB", vec![keyless, wpath(&[&[1]], false)]);
    let mut w = Walk::new(winput(abc(), vec![both]));
    w.answer_fp('A', true);
    w.answer_addr('A', 0, true);
    assert!(
        !w.limit_lifted(0),
        "seat 0 alone opens only the keyless path"
    );
    w.answer_fp('B', true);
    w.answer_addr('B', 0, true);
    assert!(w.limit_lifted(0), "the real path is covered");
}

/// The walk's page and its buttons (`WalkUi`): answers go to the walk, Back and Skip move inside
/// one seed's screens, a refused match leaves them with the walk's own sentence.
#[test]
fn rv_walk_ui_buttons_answer_the_walk() {
    use refugium_view::create::walk_ui::WalkUi;
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut w = Walk::new(winput(abc(), vec![r]));
    let mut ui = WalkUi::new();
    let at = |ui: &WalkUi, w: &Walk| ui.view(w, &[]);
    assert_eq!(at(&ui, &w).title, "Connect your node");
    let skip = at(&ui, &w)
        .buttons
        .iter()
        .position(|b| b == "Skip")
        .unwrap();
    ui.press(&mut w, &[], None, skip);
    assert_eq!(w.record().node, "skipped");
    assert_eq!(at(&ui, &w).title, "Signing devices");
    let load = at(&ui, &w).rows[0]
        .buttons
        .iter()
        .position(|b| b == "Load and register")
        .unwrap();
    ui.press(&mut w, &[], Some(0), load);
    // OP-LOAD, then OP-FP: "It matches" answers the walk and moves on.
    assert!(at(&ui, &w).buttons.contains(&"Back".to_owned()));
    ui.press(&mut w, &[], None, 0);
    assert_eq!(at(&ui, &w).buttons[0], "It matches");
    ui.press(&mut w, &[], None, 0);
    assert!(
        w.record()
            .devices
            .iter()
            .any(|d| d.letter == 'A' && d.fp_matched)
    );
    // Back returns one screen, and Back from the first leaves the seed's screens.
    let back = at(&ui, &w)
        .buttons
        .iter()
        .position(|b| b == "Back")
        .unwrap();
    ui.press(&mut w, &[], None, back);
    assert_eq!(at(&ui, &w).buttons[0], "It matches");
    // "It does not match" leaves with the walk's own sentence and clears the count.
    ui.press(&mut w, &[], None, 1);
    assert!(
        at(&ui, &w)
            .text
            .starts_with("This device does not hold seed A")
    );
    assert!(!w.record().devices.iter().any(|d| d.fp_matched));
}

/// 3.3.9 (DS-1, D1, D4, D6, D13, D14, D18): the pages dropped after the hand-back are not
/// reachable. The rail has six steps; steps 7 to 10 do not open, even on a Minted card; no
/// rail or page title names a dropped page.
#[test]
fn rv_dropped_pages_absent() {
    let dropped = [
        "Check and mint",
        "Backup kits",
        "Plate plan",
        "Engrave",
        "Closing sitting",
        "Backup status",
        "Register signers",
        "First address",
    ];
    for mut m in [bmo_minted(), preset_minted()] {
        assert_eq!(m.rail().len(), 6, "six steps");
        for n in 7..=10u8 {
            assert!(!m.open_step(n), "step {n} opens");
        }
        for item in m.rail() {
            assert!(!dropped.contains(&item.title), "rail: {}", item.title);
        }
        for n in 1..=6u8 {
            assert!(
                !dropped.contains(&m.page_title(n)),
                "page {n}: {}",
                m.page_title(n)
            );
        }
    }
}
