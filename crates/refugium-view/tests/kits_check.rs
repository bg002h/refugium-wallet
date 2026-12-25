//! Reading a check file (plan PR1; spec 3.3 and 6.4).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

use mr_codec::sitting::kit_files::{CheckFile, check_code};
use refugium_view::kits::KitsModel;
use refugium_view::kits::check::{self, CheckRefusal};
use support::kits::*;

/// The page with a saved request, and seed F's (bob, seat 2) good check file.
fn asked(dir: &str) -> (KitsModel, std::path::PathBuf, CheckFile) {
    let dir = scratch(dir);
    let mut m = family_model();
    let request = save_request(&mut m, &dir);
    let file = check_file(&m, &request, 'F', 2);
    (m, request, file)
}

fn refusal(m: &KitsModel, f: &CheckFile) -> CheckRefusal {
    m.read_check(f.to_text().as_bytes()).unwrap_err()
}

#[test]
fn kits_check_file_refusals() {
    let (mut m, request, good) = asked("kits_check_file_refusals");
    let before = m.record().to_bytes();
    let other_set = CheckFile {
        set: "0000000000000000".into(),
        ..good.clone()
    };
    assert_eq!(refusal(&m, &other_set), CheckRefusal::NotThisRefugium);
    let other_card = CheckFile {
        card: "0000000000000000".into(),
        ..good.clone()
    };
    assert_eq!(refusal(&m, &other_card), CheckRefusal::NotThisRefugium);
    let unknown = CheckFile {
        request: "0".repeat(32),
        ..good.clone()
    };
    assert_eq!(refusal(&m, &unknown), CheckRefusal::UnknownRequest);
    let changed = CheckFile {
        request_sha256: "0".repeat(64),
        ..good.clone()
    };
    assert_eq!(refusal(&m, &changed), CheckRefusal::UnknownRequest);
    let mut lines = good.to_text().replace("end\n", "extra 1\nend\n");
    if !lines.contains("extra 1") {
        lines.push_str("extra 1\n");
    }
    let got = m.read_check(lines.as_bytes()).unwrap_err();
    assert!(matches!(got, CheckRefusal::Reader { .. }), "{got:?}");
    let version = good.to_text().replacen(" 1\n", " 2\n", 1);
    let got = m.read_check(version.as_bytes()).unwrap_err();
    assert_eq!(
        got,
        CheckRefusal::Reader {
            line: 1,
            reason: "it was written for a different version".into()
        }
    );
    assert_eq!(m.record().to_bytes(), before, "nothing is marked");

    // A file of seed C, read whatever page is open, marks cara.
    check_seed(&mut m, &request, 'C', 3);
    let marked: Vec<&str> = m
        .record()
        .people
        .iter()
        .filter(|p| !p.seeds.is_empty())
        .map(|p| p.name.as_str())
        .collect();
    assert_eq!(marked, ["cara"]);
    let again = check_file(&m, &request, 'C', 3);
    let got = refusal(&m, &again);
    assert!(
        matches!(got, CheckRefusal::Used { letter: 'C', .. }),
        "{got:?}"
    );
    assert!(got.text().contains("C"), "{}", got.text());

    // A second seed with the same letter at another seat is accepted. The family's card gives
    // every seed its own letter, so the people here are made by hand.
    let mut people = m.people().to_vec();
    let cara = who(&m, "cara");
    people[cara].seeds[0].letter = 'F';
    let dir = scratch("kits_check_file_refusals_letter");
    let request = save_request(&mut m, &dir);
    check_seed(&mut m, &request, 'F', 2);
    let second = CheckFile {
        letter: 'F',
        seat: 3,
        ..check_file(&m, &request, 'C', 3)
    };
    let (set, card) = (m.record().set.clone(), m.record().card.clone());
    let text = second.to_text();
    let states: Vec<_> = (0..people.len()).filter_map(|i| m.state(i)).collect();
    let found = check::read(text.as_bytes(), &set, &card, m.record(), &people, &states).unwrap();
    assert_eq!(found.person, cara);
}

#[test]
fn kits_check_code_needed() {
    let (mut m, _request, file) = asked("kits_check_code_needed");
    let text = file.to_text();
    let code = check_code(text.as_bytes());
    let found = m.read_check(text.as_bytes()).unwrap();
    // Nothing the page holds before the code is typed shows it.
    let shown = format!("{found:?} {} {:?}", found.says("bob"), m.record());
    assert!(!shown.contains(&code), "{shown}");
    assert!(!shown.contains(&code.replace('-', "")), "{shown}");
    let wrong = if code.starts_with('0') {
        "1111-1111"
    } else {
        "0000-0000"
    };
    assert!(m.code_typed(&found, wrong).is_none());
    let mut wrong_tail = code.clone();
    let end = wrong_tail.pop().unwrap();
    wrong_tail.push(if end == '0' { '1' } else { '0' });
    assert!(m.code_typed(&found, &wrong_tail).is_none());
    assert!(m.code_typed(&found, "").is_none());
    let bob = who(&m, "bob");
    assert!(m.person_state(bob).unwrap().seeds.is_empty(), "no entry");
    let typed = format!(" {} ", code.to_lowercase().replace('-', " "));
    let mv = m.code_typed(&found, &typed).expect("the right code");
    do_move(&mut m, mv);
    assert_eq!(m.person_state(bob).unwrap().seeds[0].code, code);
    assert_eq!(found.done("bob").len(), 1);
}

#[test]
fn kits_check_file_seed_and_order() {
    let (mut m, request, good) = asked("kits_check_file_seed_and_order");
    // Bob's file with another seed's letter, or another seed's seat.
    for (letter, seat) in [('C', 2), ('F', 3)] {
        let f = CheckFile {
            letter,
            seat,
            ..good.clone()
        };
        assert_eq!(
            refusal(&m, &f),
            CheckRefusal::NotThisRefugium,
            "{letter}{seat}"
        );
    }
    // A used seat (KP-29) is said before a changed hash (KP-28).
    check_seed(&mut m, &request, 'F', 2);
    let f = CheckFile {
        request_sha256: "0".repeat(64),
        ..good
    };
    let got = refusal(&m, &f);
    assert!(matches!(got, CheckRefusal::Used { .. }), "{got:?}");
}

#[test]
fn check_names_the_recorded_copy() {
    use mr_codec::sitting::kit_files::CopyKind;
    let (mut m, _request, mut file) = asked("check_names_the_recorded_copy");
    for (copy, expected) in [
        (CopyKind::Paper, "paper"),
        (CopyKind::Steel, "steel"),
        (CopyKind::Have, "your own copy"),
    ] {
        file.copy = copy;
        let found = m.read_check(file.to_text().as_bytes()).unwrap();
        assert!(found.says("bob").contains(expected));
    }
}
