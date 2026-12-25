//! The Kits record's own write, its result, and what other saves keep (plan PR1, spec 9).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::Ordering;

use refugium_view::create::CreateModel;
use refugium_view::kits::KitsModel;
use refugium_view::kits::moves::{Move, Refusal};
use refugium_view::kits::record::{Form, GivenWord, GoneHow, Keep, KitsRecord, Pack};
use refugium_view::kits::states::State;
use refugium_view::saveload::file::{OpenFile, SaveServices};
use refugium_view::saveload::format::{Password, RECORDS_MAX, Record};
use refugium_view::saveload::model::SaveSession;
use refugium_words::kits as words;
use support::kits::*;

fn unknown() -> Record {
    Record {
        kind: 0x7fff,
        tier: 3,
        data: vec![7; 17],
    }
}

/// Every record but the kits record.
fn others(records: &[Record]) -> Vec<Record> {
    records.iter().filter(|r| r.kind != KITS).cloned().collect()
}

fn kits_of(records: &[Record]) -> Vec<&[u8]> {
    records
        .iter()
        .filter(|r| r.kind == KITS)
        .map(|r| r.data.as_slice())
        .collect()
}

#[test]
fn kits_save_keeps_every_record() {
    let dir = scratch("kits_save_keeps_every_record");
    let svc = services(ops());
    let mut records = setup();
    records.push(record(KIT_NOTES, "kit bob (co-signer):"));
    records.push(unknown());
    drop(new_file(&svc, &dir, records.clone()));
    let (mut session, restore) = open_on_restore(&svc, &dir);
    for text in [&b"{\"v\":1}"[..], b"{\"v\":1,\"set\":\"x\"}"] {
        let job = session
            .begin_kits(text.to_vec())
            .expect("a kits save starts");
        session.finish_kits(job.run()).expect("the save answers Ok");
        assert!(
            session
                .begin_save_with(&CreateModel::new(), &restore)
                .is_none(),
            "a kits save makes no other work due"
        );
    }
    session.close();
    let now = on_disk(&svc, &dir).records;
    assert_eq!(others(&now), records);
    assert_eq!(kits_of(&now), [&b"{\"v\":1,\"set\":\"x\"}"[..]]);
}

#[test]
fn kits_record_survives_other_saves() {
    let dir = scratch("kits_record_survives_other_saves");
    let svc = services(ops());
    let kits: &[u8] = b"{\"v\":1}";
    let mut records = setup();
    records.push(record(refugium_view::saveload::format::KIND_KITS, kits));
    let mut f = new_file(&svc, &dir, records);
    let id = item(&f).id;
    // A rewrite with records that hold no kits record.
    f.save(id, &setup()).unwrap();
    assert_eq!(kits_of(&item(&f).records), [kits], "rewrite");
    // Restore's inputs, and the step record's write (both `set_inputs`).
    f.set_inputs(id, &[record(PLATE, plates()[0].clone())])
        .unwrap();
    f.set_inputs(id, &[record(0x000D, "{}")]).unwrap();
    assert_eq!(kits_of(&item(&f).records), [kits], "inputs");
    // A finish.
    f.convert(id, SETUP, &setup()).unwrap();
    assert_eq!(kits_of(&item(&f).records), [kits], "finish");
    f.close();
    assert_eq!(kits_of(&on_disk(&svc, &dir).records), [kits]);
}

#[test]
fn kits_save_leaves_other_work_due() {
    let dir = scratch("kits_save_leaves_other_work_due");
    let svc = services(ops());
    let mut records = setup();
    // The first seven plates only: the holder types the eighth.
    let at = records
        .iter()
        .position(|r| r.data == plates()[7].as_bytes())
        .unwrap();
    records.remove(at);
    drop(new_file(&svc, &dir, records));
    let (mut session, mut restore) = open_on_restore(&svc, &dir);
    let create = CreateModel::new();
    let i = restore.add_plate();
    assert!(!restore.edit_plate(i, &plates()[7]));
    assert!(
        session.is_due_with(&create, &restore),
        "the typed plate is due"
    );
    let job = session.begin_kits(b"{\"v\":1}".to_vec()).unwrap();
    session.finish_kits(job.run()).unwrap();
    assert!(
        session.is_due_with(&create, &restore),
        "still due after the kits save"
    );
    let job = session
        .begin_save_with(&create, &restore)
        .expect("the plate's save");
    session.finish_save(job.run());
    session.close();
    let now = on_disk(&svc, &dir).records;
    assert!(
        now.iter()
            .any(|r| r.kind == PLATE && r.data == plates()[7].as_bytes()),
        "the typed plate is saved"
    );
    assert_eq!(kits_of(&now), [&b"{\"v\":1}"[..]]);
}

// ----- the moves' writes, other cards and newer records -----

type Step = Box<dyn Fn(&KitsModel) -> Move>;

fn save(session: &mut SaveSession, m: &mut KitsModel, mv: &Move) -> Result<(), String> {
    let pending = m.propose(mv).unwrap_or_else(|e| panic!("{mv:?}: {e:?}"));
    let job = session.begin_kits(pending.bytes()).expect("a save starts");
    let saved = session.finish_kits(job.run());
    m.commit(pending, saved)
}

/// The writes of 5.6, in an order in which each is allowed, on the page's model.
fn script(dir: &Path) -> Vec<(&'static str, Step)> {
    let request: Rc<RefCell<PathBuf>> = Rc::default();
    let req = request.clone();
    let dir = dir.to_path_buf();
    let step = |f: Box<dyn Fn(&KitsModel) -> Move>| f;
    let bob = |f: fn(usize) -> Move| step(Box::new(move |m| f(who(m, "bob"))));
    vec![
        ("keep", step(Box::new(|_| Move::Keep(Keep::Kits)))),
        (
            "request",
            step(Box::new(move |m| {
                let (path, mv) = m.save_request(&dir).unwrap();
                *req.borrow_mut() = path;
                mv
            })),
        ),
        (
            "check file",
            step(Box::new(move |m| {
                let text = check_file(m, &request.borrow(), 'F', 2).to_text();
                let found = m.read_check(text.as_bytes()).unwrap();
                let code = mr_codec::sitting::kit_files::check_code(text.as_bytes());
                m.code_typed(&found, &code).unwrap()
            })),
        ),
        ("in box", bob(|person| Move::InBox { person, seat: 2 })),
        (
            "old bag",
            bob(|person| Move::OldBag {
                person,
                sealed: false,
            }),
        ),
        (
            "form",
            bob(|person| Move::ChangeForm {
                person,
                form: Form::Paper,
            }),
        ),
        ("tick", bob(|person| Move::Tick { person, code: 0 })),
        ("untick", bob(|person| Move::Untick { person, card: 0 })),
        ("page", bob(|person| Move::PageMade { person })),
        ("arranged", bob(|person| Move::Arranged { person })),
        (
            "unlocked seed",
            bob(|person| Move::Gone {
                person,
                how: GoneHow::Destroyed,
            }),
        ),
        ("new kit", bob(|person| Move::NewKit { person })),
        ("brought", bob(|person| Move::Brought { person, seat: 2 })),
        ("moved", step(Box::new(|_| Move::Moved))),
    ]
}

/// The writes of a kit that is packed and given.
fn out_script() -> Vec<(&'static str, Step)> {
    let bob = |f: fn(usize) -> Move| -> Step { Box::new(move |m| f(who(m, "bob"))) };
    let packed = |person| Move::Packed {
        person,
        how: Pack::Bag,
        bag: "A1".into(),
    };
    let given = |person| Move::Given {
        person,
        word: GivenWord::Seal,
    };
    vec![
        ("packed", bob(packed)),
        ("unpack", bob(|person| Move::Unpack { person })),
        ("packed again", bob(packed)),
        ("given", bob(given)),
        ("closed", bob(|person| Move::SealClosed { person })),
        ("handed back", bob(|person| Move::HandedBack { person })),
    ]
}

#[test]
fn kits_failed_save_changes_nothing() {
    let dir = scratch("kits_failed_save_changes_nothing");
    let stick = scratch("kits_failed_save_changes_nothing_stick");
    let ops = ops();
    let svc = services(ops.clone());
    drop(new_file(&svc, &dir, family_setup()));
    let (mut session, _restore) = open_on_restore(&svc, &dir);
    let mut m = family_model();
    let path = dir.join("w.dat");

    // While another save runs, no change starts.
    let running = session.begin_kits(b"{}".to_vec()).unwrap();
    assert!(session.begin_kits(b"{}".to_vec()).is_none());
    session.finish_kits(running.run()).unwrap();

    let mut count = 0;
    let mut steps = script(&stick);
    // The packed writes follow the page's: bob's kit is made ready in between.
    let at = steps.iter().position(|s| s.0 == "unlocked seed").unwrap();
    let rest = steps.split_off(at);
    steps.push(("ready", Box::new(|_| Move::Keep(Keep::Kits))));
    steps.extend(out_script());
    steps.extend(rest);
    for (name, make) in steps {
        if name == "ready" {
            let bob = who(&m, "bob");
            tick_all(&mut m, bob);
            do_move(&mut m, Move::PageMade { person: bob });
            assert_eq!(m.state(bob), Some(State::ReadyToPack));
            continue;
        }
        let mv = make(&m);
        let record = m.record().clone();
        let states: Vec<_> = (0..8).map(|i| m.state(i)).collect();
        let unchanged = |m: &KitsModel, what: &str| {
            assert_eq!(*m.record(), record, "{name}: {what}: record");
            let now: Vec<_> = (0..8).map(|i| m.state(i)).collect();
            assert_eq!(now, states, "{name}: {what}: states");
        };

        // A full disk.
        let file = fs::read(&path).unwrap();
        ops.full.store(true, Ordering::SeqCst);
        let text = save(&mut session, &mut m, &mv).expect_err(name);
        ops.full.store(false, Ordering::SeqCst);
        assert!(text.contains("could not write"), "{name}: T17: {text}");
        unchanged(&m, "full disk");
        assert_eq!(fs::read(&path).unwrap(), file, "{name}: file");

        // A full body.
        let pending = m.propose(&mv).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let job = session.begin_kits(vec![b' '; RECORDS_MAX]).unwrap();
        let saved = session.finish_kits(job.run());
        let text = m.commit(pending, saved).expect_err(name);
        assert!(text.contains("too large"), "{name}: T21: {text}");
        unchanged(&m, "full body");
        assert_eq!(fs::read(&path).unwrap(), file, "{name}: file");

        // Changed by another window.
        let mut other = file.clone();
        other.push(0);
        fs::write(&path, &other).unwrap();
        let text = save(&mut session, &mut m, &mv).expect_err(name);
        assert!(text.contains("changed or moved"), "{name}: T20: {text}");
        unchanged(&m, "changed file");
        assert_eq!(fs::read(&path).unwrap(), other, "{name}: file");
        fs::write(&path, &file).unwrap();
        (session, _) = open_on_restore(&svc, &dir);

        save(&mut session, &mut m, &mv).unwrap_or_else(|e| panic!("{name}: {e}"));
        count += 1;
    }
    assert_eq!(count, 20);
    session.close();
}

#[test]
fn kits_other_card_record() {
    let dir = scratch("kits_other_card_record");
    let svc = services(ops());
    let old = {
        let mut r = KitsRecord::new("0000000000000000", "1111111111111111");
        r.keep = Some(Keep::Later);
        r.to_bytes()
    };
    let mut records = family_setup();
    records.push(record(KITS, old.clone()));
    drop(new_file(&svc, &dir, records.clone()));
    let mut m = model_of(&records);
    assert!(m.other_card());
    assert_eq!(m.notice(), Some(words::KP_06));
    assert_eq!(m.record().keep, None, "the page starts empty");
    assert!(m.record().requests.is_empty());
    assert_eq!(
        m.propose(&Move::Keep(Keep::Kits)).unwrap_err(),
        Refusal::NewListFirst
    );
    let (mut session, _restore) = open_on_restore(&svc, &dir);
    assert_eq!(kits_of(&on_disk_live(&svc, &dir, &mut session)), [&old[..]]);
    let (mut session, _restore) = open_on_restore(&svc, &dir);
    save(&mut session, &mut m, &Move::NewList).unwrap();
    session.close();
    assert!(!m.other_card());
    assert_eq!(
        kits_of(&on_disk(&svc, &dir).records),
        [&m.record().to_bytes()[..]]
    );
}

/// The file's records once the session is closed.
fn on_disk_live(svc: &SaveServices, dir: &Path, session: &mut SaveSession) -> Vec<Record> {
    session.close();
    on_disk(svc, dir).records
}

#[test]
fn kits_record_unknown() {
    let good = {
        let m = family_model();
        String::from_utf8(m.record().to_bytes()).unwrap()
    };
    assert!(KitsRecord::read(good.as_bytes()).is_some());
    for bad in [
        good.replace("\"v\":1", "\"v\":2"),
        good.replacen('{', "{\"new\":0,", 1),
        good.replace("\"moved\":null", "\"moved\":1"),
    ] {
        assert_ne!(bad, good);
        let dir = scratch("kits_record_unknown");
        let svc = services(ops());
        let mut records = family_setup();
        records.push(record(KITS, bad.clone()));
        drop(new_file(&svc, &dir, records.clone()));
        let m = model_of(&records);
        assert_eq!(m.notice(), Some(words::KP_07), "{bad}");
        assert_eq!(
            m.propose(&Move::Keep(Keep::Kits)).unwrap_err(),
            Refusal::ReadOnly
        );
        // Another save of the file keeps the bytes.
        let (mut session, mut restore) = open_on_restore(&svc, &dir);
        let i = restore.add_plate();
        restore.edit_plate(i, &plates()[0]);
        if let Some(job) = session.begin_save_with(&CreateModel::new(), &restore) {
            session.finish_save(job.run());
        }
        session.close();
        let mut f = OpenFile::open(&svc, &dir.join("w.dat"), Password::new("pw")).unwrap();
        let id = item(&f).id;
        f.save(id, &family_setup()).unwrap();
        f.close();
        assert_eq!(kits_of(&on_disk(&svc, &dir).records), [bad.as_bytes()]);
    }
}

#[test]
fn kits_record_spec_example() {
    let example = concat!(
        r#"{"v":1,"set":"7158f72c1db9fe83","card":"55b66637ab9baa9d","#,
        r#""requests":[{"id":"3f9c0a7de1b24c5886d2f0417b9e6a35","sha256":"130cb0dca23269a7cdc9a99f928ba3852dc4663c23068576d6db09c069057da3","saved":"2026-12-21","used":[{"seat":2,"day":"2026-12-21"}]}],"#,
        r#""keep":"kits","moved":null,"#,
        r#""people":[{"name":"bob","role":"co-signer","seats":[2],"where":{"2":"box"},"oldbag":null,"#,
        r#""seeds":[{"letter":"F","seat":2,"copy":"steel","from":"plate","passphrase":false,"seedhammer":"erased","code":"D7E4-1C00","read":"2026-12-21","request":"3f9c0a7de1b24c5886d2f0417b9e6a35"}],"#,
        r#""form":"steel","list":"c36b517a9273f5f4","ticks":"111100000000000000000","#,
        r#""page":null,"arranged":null,"packed":null,"given":null,"gone":null,"seals":[]}]}"#,
    );
    for invalid in [
        r#""2":"box","2":"box""#,
        r#""02":"box""#,
        r#""x":"box""#,
        r#""3":"shelf""#,
    ] {
        let bad = example.replace(r#""2":"box""#, invalid);
        assert_ne!(bad, example);
        assert!(KitsRecord::read(bad.as_bytes()).is_none(), "{invalid}");
    }
    let read = KitsRecord::read(example.as_bytes()).expect("the spec's example reads");
    // An answer of a seat the person no longer has, as earlier versions left it, is left out.
    let left = example.replace(r#""2":"box""#, r#""2":"box","3":"box""#);
    assert_eq!(KitsRecord::read(left.as_bytes()).as_ref(), Some(&read));
    let json = |b: &[u8]| serde_json::from_slice::<serde_json::Value>(b).unwrap();
    assert_eq!(json(&read.to_bytes()), json(example.as_bytes()));
}

#[test]
fn kits_same_set_other_card_record() {
    let mut r = KitsRecord::new(&family_model().record().set, "1111111111111111");
    r.keep = Some(Keep::Later);
    let mut records = family_setup();
    records.push(record(KITS, r.to_bytes()));
    let m = model_of(&records);
    assert!(m.other_card());
    assert_eq!(m.record().keep, None, "the page starts empty");
}
