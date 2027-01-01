//! Pre-release review of 8979d649, half A: what the wallet knows and does.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mr_codec::paths::Quorum;
use refugium_view::create::walk::{
    RcvCondition, Walk, WalkInput, WalkPath, WalkRecord, WalkRefuge, WalkSeed,
};
use refugium_view::create::walk_ui::WalkUi;
use refugium_view::create::{CreateModel, RealApi};
use refugium_view::restore::RestoreModel;
use refugium_view::restore::scan_record::ConfigEnv;
use refugium_view::saveload::file::{OpenFile, OsRandom, SaveServices, StdOps, SystemClock};
use refugium_view::saveload::format::{
    KIND_BACKUP_STATUS, KIND_CREATE_DRAFT, KIND_WALK_INPUT, KIND_WALK_RECORD, KIND_WALLET_STATE,
    KdfParams, Password, Record,
};
use refugium_view::saveload::items::setup_records;
use refugium_view::saveload::model::{OpenDialog, SaveSession};
use serde_json::{Value, json};
use support::{CARD, PLATE0, PLATE1, SC0, SC1};

#[path = "support/c69.rs"]
mod c69;
#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
#[allow(dead_code)]
mod support;

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("prerelease-a-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn services() -> SaveServices {
    SaveServices {
        clock: Arc::new(SystemClock),
        ops: Arc::new(StdOps),
        kdf: KdfParams::TEST,
        random: Arc::new(OsRandom),
        env: ConfigEnv::default(),
    }
}

/// The restore set of the tests, typed as a holder types it.
fn restore_set() -> RestoreModel {
    let mut m = RestoreModel::new();
    assert!(!m.edit_card(CARD));
    for (seat, p) in [PLATE0, PLATE1].iter().enumerate() {
        let i = m.add_plate();
        assert!(!m.edit_plate(i, &format!("@{seat}={p}")));
    }
    for s in [SC0, SC1] {
        let i = m.add_seat_check();
        assert!(!m.edit_seat_check(i, s));
    }
    m
}

/// The records of a saved wallet whose state a later release wrote: `change` is what that release
/// did differently.
fn saved_with(change: impl FnOnce(&mut Value)) -> (Vec<Record>, Vec<u8>) {
    let mut state = json!({ "schema": 1,
        "birth": { "chain": "signet", "height": 301_234, "date": "2026-12-14",
            "name": "Owner and Heir", "fixed": true },
        "scan_from": 299_090, "missing": "open",
        "seats": [{ "letter": "P", "fp": "5d388376", "fp_at": "2026-12-15",
            "registered_at": "2026-12-15", "address_at": "2026-12-15", "epoch": 0 }] });
    change(&mut state);
    let data = serde_json::to_vec(&state).unwrap();
    let mut draft = restore_set().to_draft();
    draft.retain(|r| r.kind != KIND_WALLET_STATE);
    draft.push(Record {
        kind: KIND_WALLET_STATE,
        tier: 2,
        data: data.clone(),
    });
    (draft, data)
}

/// Open the item of the file at `name`, as the window does, and save it again without a change.
/// The wallet-state record after it, or `None` when the wallet refused to open the item.
fn open_and_save(name: &str, records: &[Record]) -> Option<Option<Vec<u8>>> {
    let path = scratch(name).join("work.refugium");
    let svc = services();
    let mut f = OpenFile::create(&svc, &path, Password::new("pw"), 2, records.to_vec()).unwrap();
    let id = f.body().items[0].id;
    let mut m = RestoreModel::new();
    if !m.from_draft(&f.body().items[0].records) {
        return None;
    }
    f.save(id, &m.to_draft()).unwrap();
    f.close();
    let f = OpenFile::open(&svc, &path, Password::new("pw")).unwrap();
    Some(
        f.body().items[0]
            .records
            .iter()
            .find(|r| r.kind == KIND_WALLET_STATE)
            .map(|r| r.data.clone()),
    )
}

/// A wallet state this release cannot read is refused with its item, or stays in the file. It is
/// never dropped by the next save: birth, scan start and the devices of the wallet stand there.
#[test]
fn a_wallet_state_of_a_later_release_is_never_dropped() {
    let schema: fn(&mut Value) = |v| v["schema"] = json!(2);
    let word: fn(&mut Value) = |v| v["missing"] = json!("later");
    let mut lost = Vec::new();
    let member: fn(&mut Value) = |v| v["later"] = json!(1);
    for (what, change) in [
        ("schema 2", schema),
        ("a new word", word),
        ("a new member", member),
    ] {
        let (records, data) = saved_with(change);
        if let Some(after) = open_and_save(what, &records)
            && after.as_deref() != Some(&data[..])
        {
            lost.push((what, after.map(|d| String::from_utf8(d).unwrap())));
        }
    }
    assert!(
        lost.is_empty(),
        "opened without a word and lost at the save: {lost:?}"
    );
}

/// Open the one item of the file at `path` as the window does and press Continue: the wallet in
/// Create, or `None` when the wallet does not offer Continue.
fn continued(svc: &SaveServices, path: &std::path::Path) -> Option<CreateModel> {
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let mut d = OpenDialog::new(svc);
    d.set_path(path.to_str().unwrap());
    d.set_password("pw");
    let job = d.press_open(svc).expect("the checks pass");
    assert!(
        d.finish_with(job.run(), &mut create, &mut restore, &mut session),
        "{:?}",
        d.message()
    );
    let job = session.press_continue()?;
    let done = c69::big(|| job.run(&RealApi));
    session.finish_continue(done, &mut create);
    create.minted().is_some().then_some(create)
}

/// The walk (which devices are registered) and the kit status of a made wallet in a form that this
/// release does not know: Continue is not offered, or they stay. A wallet that is continued
/// without them loses them at its next save, and both limits on Receive with them.
#[test]
fn a_later_walk_or_kit_status_is_not_lost_when_the_wallet_is_continued() {
    let mut m = c69::preset_minted();
    let mut w = two_seed_walk();
    assert!(w.answer_fp('A', true).is_none());
    assert!(w.answer_addr('A', 0, true).is_some());
    assert!(m.resume_walk(&w.input().to_bytes(), &w.record().to_bytes()));
    let kits = br#"{"schema":1,"backups":[],"kits":[]}"#.to_vec();
    m.resume_a8_records(Some(kits), None);
    assert!(m.e18_holds(), "no kit is checked yet");
    let (_, records) = setup_records(&m).expect("a made wallet");
    let svc = services();
    let mut wrong = Vec::new();
    for (what, kind, member) in [
        ("as it is", 0, ""),
        ("walk input", KIND_WALK_INPUT, "v"),
        ("walk record", KIND_WALK_RECORD, "v"),
        ("kit status", KIND_BACKUP_STATUS, "schema"),
        ("walk input with a new member", KIND_WALK_INPUT, "later"),
        ("walk record with a new member", KIND_WALK_RECORD, "later"),
        ("kit status with a new member", KIND_BACKUP_STATUS, "later"),
    ] {
        let mut records = records.clone();
        for r in records.iter_mut().filter(|r| r.kind == kind) {
            let mut v: Value = serde_json::from_slice(&r.data).unwrap();
            if member != "later" {
                assert_eq!(v[member], 1, "{what}");
            }
            v[member] = json!(2);
            r.data = serde_json::to_vec(&v).unwrap();
        }
        let path = scratch(what).join("made.refugium");
        OpenFile::create(&svc, &path, Password::new("pw"), 3, records.clone())
            .unwrap()
            .close();
        let Some(create) = continued(&svc, &path) else {
            assert_ne!(kind, 0, "a wallet of this release is continued");
            continue;
        };
        let after = setup_records(&create).unwrap().1;
        // The draft keeps the step it stands on, so its bytes change.
        for old in records.iter().filter(|r| r.kind != KIND_CREATE_DRAFT) {
            if !after
                .iter()
                .any(|r| r.kind == old.kind && r.data == old.data)
            {
                wrong.push(format!("{what}: record {:#06x} is gone", old.kind));
            }
        }
        if !create.e18_holds() {
            wrong.push(format!("{what}: Receive is open though no kit is checked"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A made wallet's walk: two devices are needed to spend from its one refuge.
fn two_seed_walk() -> Walk {
    let seed = |letter: char, fp: &str| WalkSeed {
        letter,
        person: "Ann".to_owned(),
        label: format!("Seed {letter}"),
        fp: fp.to_owned(),
        root: None,
        brought: false,
        passphrase: false,
        device: String::new(),
    };
    Walk::new(WalkInput {
        seeds: vec![seed('A', "0123abcd"), seed('B', "4567abcd")],
        refuges: vec![WalkRefuge {
            name: "Savings".to_owned(),
            epoch: 0,
            seat_letters: vec!['A', 'B'],
            first_address: "tb1qexample".to_owned(),
            paths: vec![WalkPath {
                quorum: Quorum::Sets(vec![[0u8, 1].into()]),
                keys: [0u8, 1].into(),
                locked: false,
            }],
        }],
        hot: None,
        phone_label: None,
        connected: true,
        skip: false,
        network: "signet".to_owned(),
        words_qr: false,
        unchecked_warn: false,
    })
}

/// A member that a later release put inside a seed or a device is not read over either; one that an
/// earlier release did not write yet is no reason to refuse.
#[test]
fn a_walk_is_read_whole_or_not_at_all() {
    let mut w = two_seed_walk();
    assert!(w.answer_fp('A', true).is_none());
    assert!(w.answer_addr('A', 0, true).is_some());
    let input: Value = serde_json::from_slice(&w.input().to_bytes()).unwrap();
    let record: Value = serde_json::from_slice(&w.record().to_bytes()).unwrap();
    let reads = |i: &Value, r: &Value| {
        (
            WalkInput::from_bytes(&serde_json::to_vec(i).unwrap()).is_some(),
            WalkRecord::from_bytes(&serde_json::to_vec(r).unwrap()).is_some(),
        )
    };
    assert_eq!(reads(&input, &record), (true, true));
    let (mut i, mut r) = (input.clone(), record.clone());
    i["seeds"][0]["later"] = json!("x");
    r["devices"][0]["counts"][0]["later"] = json!("x");
    assert_eq!(reads(&i, &r), (false, false));
    let mut early = input.clone();
    for k in ["words_qr", "unchecked_warn"] {
        assert!(early.as_object_mut().unwrap().remove(k).is_some());
    }
    assert!(
        early["seeds"][0]
            .as_object_mut()
            .unwrap()
            .remove("device")
            .is_some()
    );
    assert!(reads(&early, &record).0, "a file of an earlier release");
}

/// The walk as the saved file gives it back.
fn reopened(w: &Walk) -> Walk {
    Walk::resume(
        WalkInput::from_bytes(&w.input().to_bytes()).unwrap(),
        WalkRecord::from_bytes(&w.record().to_bytes()).unwrap(),
    )
}

/// Press the page's button `label`, as the window does.
fn press(ui: &mut WalkUi, w: &mut Walk, label: &str) {
    let v = ui.view(w, &[]);
    let i = v
        .buttons
        .iter()
        .position(|b| b == label)
        .unwrap_or_else(|| panic!("no {label} on {}: {:?}", v.title, v.buttons));
    ui.press(w, &[], None, i);
}

/// Every page that up to `depth` presses of any button lead to.
fn pages(ui: &WalkUi, w: &Walk, depth: usize, out: &mut Vec<(String, usize)>) {
    let v = ui.view(w, &[]);
    out.push((v.title.clone(), v.rows.len()));
    if depth == 0 {
        return;
    }
    let mut all: Vec<(Option<usize>, usize)> = (0..v.buttons.len()).map(|b| (None, b)).collect();
    for (r, row) in v.rows.iter().enumerate() {
        all.extend((0..row.buttons.len()).map(|b| (Some(r), b)));
    }
    for (row, button) in all {
        let (mut ui, mut w) = (ui.clone(), w.clone());
        ui.press(&mut w, &[], row, button);
        pages(&ui, &w, depth - 1, out);
    }
}

/// "Do it now or at your leisure", says Signing devices, and Receive says "Register them under
/// Signing devices": a holder who pressed Skip there must be able to come back to that page, at
/// once and after the file was closed. If not, Receive shows one single address for ever.
#[test]
fn signing_devices_can_be_reached_again_after_skip() {
    let mut w = two_seed_walk();
    let mut ui = WalkUi::new();
    assert_eq!(ui.view(&w, &[]).title, "Signing devices");
    press(&mut ui, &mut w, "Skip");
    press(&mut ui, &mut w, "Skip");
    assert_eq!(ui.view(&w, &[]).title, "Finish");
    let note = w.limit_note(0, 0).expect("no device is registered");
    assert!(note.text.ends_with("Register them under Signing devices."));
    for (what, w) in [("at once", w.clone()), ("reopened", reopened(&w))] {
        let mut seen = Vec::new();
        pages(&WalkUi::new(), &w, 3, &mut seen);
        assert!(
            seen.iter()
                .any(|(t, rows)| t == "Signing devices" && *rows == 2),
            "{what}: no press leads to Signing devices, only to {seen:?}"
        );
    }
}

/// Receive asks about another wallet without moving the walk from its registered epoch.
#[test]
fn the_limit_names_the_move_to_the_next_epoch() {
    let mut w = two_seed_walk();
    for l in ['A', 'B'] {
        assert!(w.answer_fp(l, true).is_none());
        assert!(w.answer_addr(l, 0, true).is_some());
    }
    assert!(w.limit_note(0, 0).is_none(), "lifted in its own epoch");
    let note = w.limit_note(0, 1).expect("not registered for epoch 1 yet");
    assert_eq!(note.condition, RcvCondition::OtherWallet, "{}", note.text);
    assert!(
        note.text.contains(&format!(
            "Origin of {}, not with Epoch I",
            w.input().refuges[0].name
        )),
        "{}",
        note.text
    );
    assert_eq!(w.input().refuges[0].epoch, 0, "asking moves nothing");
}

/// The same for a finished setup, which `from_setup` opens.
#[test]
fn a_finished_wallet_with_a_later_state_is_not_opened_as_if_it_had_none() {
    let (records, _) = saved_with(|v| v["schema"] = json!(2));
    let mut m = RestoreModel::new();
    let opened = m.from_setup(&records);
    assert!(
        !opened || m.wallet_state().is_some(),
        "opened, and the wallet knows no birth, no scan start and no device"
    );
}

/// Every object of `v` that holds members of the draft's own, by its JSON pointer.
fn objects(v: &Value, at: &str, out: &mut Vec<String>) {
    match v {
        Value::Object(o) => {
            out.push(at.to_owned());
            for (k, x) in o.iter().filter(|(k, _)| *k != "plates") {
                objects(x, &format!("{at}/{k}"), out);
            }
        }
        Value::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                objects(x, &format!("{at}/{i}"), out);
            }
        }
        _ => {}
    }
}

/// A draft with a member that this release does not know, at any depth, is not read: its next save
/// would drop the member, and a wallet could be made without it.
#[test]
fn a_draft_with_a_member_of_a_later_release_is_refused_whole() {
    let mut m = CreateModel::new();
    m.start_toggle_preset("owner-heir").unwrap();
    let draft = m.to_draft();
    let v: Value = serde_json::from_slice(&draft).unwrap();
    assert!(CreateModel::new().from_draft(&draft), "as it is");
    let mut places = Vec::new();
    objects(&v, "", &mut places);
    assert!(places.len() >= 20, "{places:?}");
    let mut read = Vec::new();
    for p in &places {
        let mut later = v.clone();
        later.pointer_mut(p).unwrap()["later"] = json!(1);
        if CreateModel::new().from_draft(&serde_json::to_vec(&later).unwrap()) {
            read.push(p);
        }
    }
    assert!(read.is_empty(), "read without the new member: {read:?}");
}

/// The receipt of the backups' check: the forms this release reads come back at the next save, and
/// a form it does not read refuses the draft.
#[test]
fn a_backup_receipt_of_a_later_form_refuses_the_draft() {
    let mut m = CreateModel::new();
    m.start_toggle_preset("owner-heir").unwrap();
    let v: Value = serde_json::from_slice(&m.to_draft()).unwrap();
    let with = |x: Value| {
        let mut v = v.clone();
        v["sitting"]["hot"]["backups"] = x;
        let mut m = CreateModel::new();
        m.from_draft(&serde_json::to_vec(&v).unwrap()).then(|| {
            let out: Value = serde_json::from_slice(&m.to_draft()).unwrap();
            out["sitting"]["hot"]["backups"].clone()
        })
    };
    let now = json!(["id", "paper", [[true, false]], true, [false]]);
    assert_eq!(with(now.clone()), Some(now.clone()));
    assert_eq!(
        with(json!(["id", "paper", [[true, false]], true])),
        Some(now)
    );
    assert_eq!(
        with(json!(["id", "paper", [[true, false]], true, [false], 1])),
        None
    );
}

/// Every member that a writer of the wallet state's seat entries has ever written.
const SEAT_MEMBERS: [&str; 6] = [
    "letter",
    "fp",
    "fp_at",
    "registered_at",
    "address_at",
    "epoch",
];

/// A seat entry with a member that this version does not know is refused as the other objects
/// are, as a draft and as a finished setup. Every member that the writers use still reads, and is
/// kept by the next save.
#[test]
fn a_seat_entry_with_a_member_of_a_later_release_is_refused() {
    let (records, data) = saved_with(|_| {});
    let plain: Value = serde_json::from_slice(&data).unwrap();
    let mut held: Vec<&str> = plain["seats"][0]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    held.sort_unstable();
    let mut want = SEAT_MEMBERS.to_vec();
    want.sort_unstable();
    assert_eq!(held, want, "the entry holds every member");
    assert_eq!(
        open_and_save("seat-all", &records),
        Some(Some(data.clone()))
    );
    // Each member alone, and an entry written before "epoch" was.
    for m in SEAT_MEMBERS {
        let value = plain["seats"][0][m].clone();
        let (records, data) = saved_with(|v| v["seats"] = json!([{ m: value }]));
        assert_eq!(open_and_save(m, &records), Some(Some(data)), "{m}");
    }
    assert!(RestoreModel::new().from_setup(&records), "as a setup");
    for change in [
        (|v: &mut Value| v["seats"][0]["later"] = json!(1)) as fn(&mut Value),
        |v| v["seats"][0]["later"] = json!(null),
        |v| v["seats"] = json!([v["seats"][0].clone(), { "later": 1 }]),
    ] {
        let (records, _) = saved_with(change);
        assert!(!RestoreModel::new().from_draft(&records), "as a draft");
        assert!(!RestoreModel::new().from_setup(&records), "as a setup");
    }
}

/// The one record of a Restore draft with objects of its own is the wallet state. A member that a
/// later release wrote at any of them is never dropped: the draft is refused, or the next save
/// keeps the member.
#[test]
fn a_restore_draft_with_a_member_of_a_later_release_never_loses_it() {
    let mut places = Vec::new();
    let (_, plain) = saved_with(|_| {});
    objects(&serde_json::from_slice(&plain).unwrap(), "", &mut places);
    assert_eq!(places, ["", "/birth", "/seats/0"]);
    let mut lost = Vec::new();
    for p in &places {
        let (records, _) = saved_with(|v| v.pointer_mut(p).unwrap()["later"] = json!(1));
        if let Some(after) = open_and_save("restore-later", &records) {
            let kept = after
                .and_then(|d| serde_json::from_slice::<Value>(&d).ok())
                .is_some_and(|v| v.pointer(p).is_some_and(|o| o["later"] == 1));
            if !kept {
                lost.push(p);
            }
        }
    }
    assert!(lost.is_empty(), "read and lost at the save: {lost:?}");
}
