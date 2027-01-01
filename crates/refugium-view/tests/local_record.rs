//! SPEC_no_trace 4.7: how the save file holds what was read from the chain.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use refugium_view::create::CreateModel;
use refugium_view::saveload::file::{Clock, CreateError, OpenFile, SaveError};
use refugium_view::saveload::format::{
    KIND_BACKUP_STATUS, KIND_CHAIN_READ, KIND_GRID_SETTINGS, KIND_KITS, Password, RECORDS_MAX,
    Record,
};
use support::kits::*;

/// The data of the item's records of `kind`.
fn data(records: &[Record], kind: u16) -> Vec<Vec<u8>> {
    (records.iter())
        .filter(|r| r.kind == kind)
        .map(|r| r.data.clone())
        .collect()
}

#[test]
fn nt_own_records_stay() {
    let dir = scratch("own");
    let svc = services(ops());
    let mut records = setup();
    records.push(record(KIND_KITS, "{}"));
    drop(new_file(&svc, &dir, records.clone()));
    let (mut session, restore) = open_on_restore(&svc, &dir);
    for (kind, text) in [
        (KIND_CHAIN_READ, "one"),
        (KIND_GRID_SETTINGS, "two"),
        (KIND_CHAIN_READ, "three"),
    ] {
        let job = session.begin_record(kind, text.into()).unwrap();
        assert!(session.begin_record(kind, text.into()).is_none());
        session.finish_kits(job.run()).unwrap();
        assert_eq!(session.held_record(kind), Some(text.into()));
        // No work of the holder's becomes due.
        let create = CreateModel::new();
        assert!(session.begin_save_with(&create, &restore).is_none());
    }
    session.close();
    assert_eq!(session.held_record(KIND_CHAIN_READ), None);
    assert_eq!(session.item_key(), None);
    let now = on_disk(&svc, &dir);
    assert_eq!(now.records[..records.len()], records[..]);
    let own: Vec<_> = (now.records[records.len()..].iter())
        .map(|r| (r.kind, r.tier, r.data.as_slice()))
        .collect();
    let want = [
        (KIND_CHAIN_READ, 1, &b"three"[..]),
        (KIND_GRID_SETTINGS, 1, b"two"),
    ];
    assert_eq!(own, want);

    // Every other save keeps them; a record of the same kind replaces only its own kind.
    let mut f = OpenFile::open(&svc, &dir.join("w.dat"), Password::new("pw")).unwrap();
    let id = item(&f).id;
    f.save(id, &setup()).unwrap();
    f.convert(id, SETUP, &setup()).unwrap();
    f.set_inputs(id, &[record(PLATE, plates()[0].clone())])
        .unwrap();
    let all = |f: &OpenFile| {
        [KIND_KITS, KIND_CHAIN_READ, KIND_GRID_SETTINGS].map(|kind| data(&item(f).records, kind))
    };
    let one = |text: &str| vec![text.as_bytes().to_vec()];
    assert_eq!(all(&f), [one("{}"), one("three"), one("two")]);
    let mut with_new = setup();
    with_new.push(record(KIND_CHAIN_READ, "four"));
    f.save(id, &with_new).unwrap();
    assert_eq!(all(&f), [one("{}"), one("four"), one("two")]);
}

/// A clock that is one second later at each look.
struct Tick(AtomicU64);

impl Clock for Tick {
    fn now_secs(&self) -> u64 {
        self.0.fetch_add(1, Ordering::SeqCst)
    }
}

/// "Last saved" counts the holder's work: the kits, but not what the app writes by itself.
#[test]
fn nt_own_saves_leave_the_time() {
    let dir = scratch("time");
    let mut svc = services(ops());
    svc.clock = Arc::new(Tick(AtomicU64::new(1_000)));
    let mut f = new_file(&svc, &dir, setup());
    let (id, first) = (item(&f).id, item(&f).saved_at);
    for kind in [KIND_CHAIN_READ, KIND_GRID_SETTINGS] {
        f.set_kits(id, record(kind, "x")).unwrap();
        assert_eq!(item(&f).saved_at, first);
    }
    f.set_kits(id, record(KIND_KITS, "{}")).unwrap();
    assert!(item(&f).saved_at > first);
}

/// While a save holds the file, Receive's gate and limits stay as they were.
#[test]
fn nt_gate_holds_while_saving() {
    let dir = scratch("gate");
    let svc = services(ops());
    let mut records = setup();
    // A backup status that does not read holds Receive off.
    records.push(record(KIND_BACKUP_STATUS, "x"));
    records.push(record(KIND_CHAIN_READ, "old"));
    drop(new_file(&svc, &dir, records));
    let (mut session, _) = open_on_restore(&svc, &dir);
    let card = card();
    let seen = |s: &refugium_view::saveload::model::SaveSession| {
        (
            s.receive_gate(&card),
            s.receive_limit(&card, 0, 0),
            s.receive_warnings(&card),
            s.item_key(),
            s.held_record(KIND_CHAIN_READ),
        )
    };
    let before = seen(&session);
    assert!(before.0.as_ref().is_some_and(|(off, _)| *off));
    assert!(before.3.is_some());
    let job = session.begin_record(KIND_CHAIN_READ, "new".into()).unwrap();
    assert_eq!(seen(&session), before);
    session.finish_kits(job.run()).unwrap();
    let after = seen(&session);
    assert_eq!(after.4, Some(b"new".to_vec()));
    assert_eq!((after.0, after.3), (before.0, before.3));
}

/// A body that is too large gives up what was read from the chain, except in that record's own
/// save.
#[test]
fn nt_full_file() {
    let dir = scratch("full");
    let svc = services(ops());
    let chain = || record(KIND_CHAIN_READ, vec![b'x'; 1_000]);
    // The item's header is 32 bytes, a record's 7.
    let room = RECORDS_MAX - 32 - 2 * 7 - 1_000;
    let exact = record(KIT_NOTES, vec![b'y'; room]);
    let mut f = new_file(&svc, &dir, vec![exact.clone(), chain()]);
    let id = item(&f).id;
    assert_eq!(item(&f).records.len(), 2);
    let more = record(KIT_NOTES, vec![b'y'; room + 1]);
    f.save(id, std::slice::from_ref(&more)).unwrap();
    assert_eq!(item(&f).records, std::slice::from_ref(&more));
    // Its own save changes nothing then.
    assert!(matches!(f.set_kits(id, chain()), Err(SaveError::Full)));
    assert_eq!(item(&f).records, std::slice::from_ref(&more));
    f.save(id, &[exact]).unwrap();
    f.set_kits(id, chain()).unwrap();
    // The grid's settings are saved in its place.
    f.set_kits(id, record(KIND_GRID_SETTINGS, "z")).unwrap();
    assert!(data(&item(&f).records, KIND_CHAIN_READ).is_empty());
    assert_eq!(data(&item(&f).records, KIND_GRID_SETTINGS).len(), 1);
    // "Save as...": the new file too.
    let made = |name: &str, records| {
        OpenFile::create(&svc, &dir.join(name), Password::new("pw"), SETUP, records)
    };
    let f = made("as.dat", vec![more.clone(), chain()]).unwrap();
    assert_eq!(item(&f).records, [more]);
    let much = record(KIT_NOTES, vec![b'y'; RECORDS_MAX]);
    let none = made("none.dat", vec![much, chain()]);
    assert!(matches!(none, Err(CreateError::Full)));
}
