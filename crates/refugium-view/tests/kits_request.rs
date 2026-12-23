//! The kit request file (plan PR1; spec 3.1).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

use std::fs;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use refugium_view::kits::KitsModel;
use refugium_view::kits::check::CheckRefusal;
use refugium_view::kits::moves::Move;
use refugium_view::kits::record::GoneHow;
use refugium_view::kits::request::{WriteError, file_name};
use refugium_view::saveload::file::Random;
use refugium_view::saveload::model::SaveSession;
use support::kits::*;

/// Spec 3.1's example, byte for byte.
const REQUEST: &str = concat!(
    "refugium-kit-request 1\n",
    "request 3f9c0a7de1b24c5886d2f0417b9e6a35\n",
    "network signet\n",
    "set 7158f72c1db9fe83\n",
    "card 55b66637ab9baa9d\n",
    "seeds 2\n",
    "seed E fay\n",
    "key @1 c54303d1 m/270028'/1'/1' tpubDDMjX4f7Neaw4J4wGiuPrpQVXKnYFYcLtMbomxRZt2fkLueHMgrN66jDpJbzbJYkEk2U8uMe3RcLQr7FDr24rWdnuHB6nVE4mUvk114ehiC\n",
    "seed F bob\n",
    "key @2 0d9dbf98 m/270028'/1'/2' tpubDCytpUXawMApMn6CTyFkqrfhgR24YfgzRrChqX4LDAq99PpEEand4c7PMgtWMQVJHLgA48bjBd7qzqAH37SYCKaJXCgXzrChCdmwM7CwZkE\n",
    "end\n",
);

struct Fixed;

impl Random for Fixed {
    fn fill(&self, out: &mut [u8]) {
        let id = [
            0x3f, 0x9c, 0x0a, 0x7d, 0xe1, 0xb2, 0x4c, 0x58, 0x86, 0xd2, 0xf0, 0x41, 0x7b, 0x9e,
            0x6a, 0x35,
        ];
        out.copy_from_slice(&id);
    }
}

/// Only fay's and bob's seeds stay: the others have theirs, but hal's kit is gone.
fn two_left(seams: refugium_view::kits::Seams) -> KitsModel {
    let mut m = KitsModel::open(&family_setup(), seams, None, false).unwrap();
    for (name, seat) in [
        ("alice", 0),
        ("cara", 3),
        ("dan", 4),
        ("eve", 5),
        ("gus", 6),
    ] {
        let person = who(&m, name);
        do_move(&mut m, Move::Brought { person, seat });
    }
    let person = who(&m, "hal");
    do_move(
        &mut m,
        Move::Gone {
            person,
            how: GoneHow::Lost,
        },
    );
    m
}

#[test]
fn kits_request_contents() {
    let dir = scratch("kits_request_contents");
    let mut s = seams();
    s.random = Arc::new(Fixed);
    let m = two_left(s);
    let (path, mv) = m.save_request(&dir).expect("written");
    assert_eq!(path, dir.join("refugium-kit-request-7158f72c.txt"));
    assert_eq!(fs::read_to_string(&path).unwrap(), REQUEST);
    let Move::RequestSaved { id, sha256 } = mv else {
        panic!("{mv:?}")
    };
    assert_eq!(id, "3f9c0a7de1b24c5886d2f0417b9e6a35");
    assert_eq!(
        sha256,
        mr_codec::sitting::kit_files::request_sha256(REQUEST.as_bytes())
    );
}

#[test]
fn kits_request_not_overwritten() {
    let dir = scratch("kits_request_not_overwritten");
    let mut m = family_model();
    let path = dir.join(file_name(&m.record().set));
    for other in [
        "refugium-kit-request 1\nset 0000000000000000\n",
        "notes of mine\nset 7158f72c1db9fe83\n",
    ] {
        fs::write(&path, other).unwrap();
        match m.save_request(&dir) {
            Err(Some(WriteError::Exists(at))) => assert_eq!(at, path),
            r => panic!("{:?}", r.map(|r| r.0)),
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), other, "bytes unchanged");
    }
    fs::remove_file(&path).unwrap();
    save_request(&mut m, &dir);
    let first = fs::read_to_string(&path).unwrap();
    save_request(&mut m, &dir);
    let second = fs::read_to_string(&path).unwrap();
    assert_ne!(first, second, "the same set's request is replaced");
    assert_eq!(m.record().requests.len(), 2);
}

/// The record's save of one move, as the window runs it.
fn save(session: &mut SaveSession, m: &mut KitsModel, mv: &Move) -> Result<(), String> {
    let pending = m.propose(mv).expect("a move of 5.6");
    let job = session.begin_kits(pending.bytes()).expect("a save starts");
    let saved = session.finish_kits(job.run());
    m.commit(pending, saved)
}

#[test]
fn kits_request_saved_record_failed() {
    let dir = scratch("kits_request_saved_record_failed");
    let out = scratch("kits_request_saved_record_failed_stick");
    let ops = ops();
    let svc = services(ops.clone());
    drop(new_file(&svc, &dir, family_setup()));
    let (mut session, _restore) = open_on_restore(&svc, &dir);
    let mut m = family_model();

    let (_, older) = m.save_request(&out).unwrap();
    save(&mut session, &mut m, &older).unwrap();
    let kept = m.record().to_bytes();

    ops.full.store(true, Ordering::SeqCst);
    let (path, mv) = m.save_request(&out).unwrap();
    let text = save(&mut session, &mut m, &mv).unwrap_err();
    assert!(text.contains("could not write"), "T17: {text}");
    assert_eq!(m.record().to_bytes(), kept, "the number is not kept");
    let check = check_file(&m, &path, 'F', 2).to_text();
    assert_eq!(
        m.read_check(check.as_bytes()).unwrap_err(),
        CheckRefusal::UnknownRequest
    );

    ops.full.store(false, Ordering::SeqCst);
    let (path, mv) = m
        .save_request(&out)
        .expect("the same set's file is replaced");
    save(&mut session, &mut m, &mv).unwrap();
    assert_eq!(m.record().requests.len(), 2);
    let check = check_file(&m, &path, 'F', 2).to_text();
    assert!(m.read_check(check.as_bytes()).is_ok());
    session.close();
}
