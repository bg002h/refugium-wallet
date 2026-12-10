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

// ---- rw#170 s1 I-1/I-2 rows: the chained "done" rule (architect-rw170-done-rule R-1 to R-4) ----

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

// ---- fold rw181: the waiting line names only buttons that are on the page --------------------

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

// ---- rw#241 review fold (s2 I6): rw#240's step-9 checks on a combined preset set ---------------

// ---- rw#241 s1 I1 ruling (architect-rw241-i1-1204, option B): one checked wallet per card ------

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

// ---- phase B rows: step 7 ----------------------------------------------------------

/// Miss range 0 of the fixture row twice, so the whole-plate field shows.
fn miss_twice(m: &mut CreateModel, row: &EngraveRow) {
    m.set_spot_range_text(row.kit, FIXTURE, 0, "aaaa");
    m.set_spot_range_text(row.kit, FIXTURE, 0, "bbbb");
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

// ---- rw#241 s1 I1 ruling (architect-rw241-i1-1204, option B): one checked wallet per card ------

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

/// R52 (DS-16): on testnet4 the plan's network line is `testnet`; OP-LOAD-ROOT and the 2575
/// note print `--network testnet`, never `testnet4`, and the printed flag is one mr-sitting takes.
#[test]
fn rv_printed_sitting_commands_use_plan_network() {
    let mut root_seed = wseed('A', "Ann");
    root_seed.root = Some(1);
    let r = wrefuge("Savings", "A", vec![wpath(&[&[0]], false)]);
    let mut input = winput(vec![root_seed], vec![r]);
    input.network = "testnet".to_owned();
    let w = Walk::new(input);
    let t = w.seed_text(SeedScreen::Load('A'));
    assert!(
        t.contains("mr-sitting child --network testnet --letters A,"),
        "{t}"
    );
    assert!(!t.contains("testnet4"), "{t}");
    let note = refugium_view::create::CreateModel::compare_note("testnet4");
    assert!(
        note.contains("mr-sitting restore-sheet --network testnet --photo"),
        "{note}"
    );
    assert!(!note.contains("testnet4"), "{note}");
    let bin = std::env::var("MR_SITTING_BIN").unwrap_or_else(|_| "mr-sitting".to_owned());
    let status = std::process::Command::new(bin)
        .args(["child", "--network", "testnet", "--help"])
        .stdout(std::process::Stdio::null())
        .status()
        .expect("mr-sitting runs");
    assert!(
        status.success(),
        "mr-sitting child --network testnet --help"
    );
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
