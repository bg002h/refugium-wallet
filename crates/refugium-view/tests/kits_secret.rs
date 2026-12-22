//! Nothing secret in any file of the page (plan PR1).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

use std::fs;

use refugium_view::kits::files::{MAX_BYTES, MAX_CODES, write};
use refugium_view::kits::request::{WriteError, holds_seed};
use support::kits::*;

#[test]
fn kits_nothing_secret() {
    let dir = scratch("kits_nothing_secret");
    let mut m = family_model();
    let request = save_request(&mut m, &dir);
    check_seed(&mut m, &request, 'F', 2);
    let mut texts = vec![
        fs::read_to_string(&request).unwrap(),
        String::from_utf8(m.record().to_bytes()).unwrap(),
    ];
    for i in 0..m.people().len() {
        texts.extend(
            m.plans(i, MAX_CODES, MAX_BYTES)
                .unwrap()
                .into_iter()
                .map(|p| p.text),
        );
    }
    assert_eq!(texts.len(), 10);
    for t in &texts {
        let low = t.to_lowercase();
        assert!(!low.contains("ms1"), "{t}");
        assert!(!holds_seed(t), "{t}");
        assert!(!low.contains("abandon "), "{t}");
    }

    // A planted seed string is refused before anything is written.
    let planted = format!("ms1{}", "q".repeat(45));
    let mut plans = m.plans(who(&m, "bob"), MAX_CODES, MAX_BYTES).unwrap();
    plans[0].text.push_str(&planted);
    let out = scratch("kits_nothing_secret_out");
    assert!(matches!(write(&out, &plans), Err(WriteError::Secret)));
    assert_eq!(fs::read_dir(&out).unwrap().count(), 0, "nothing written");
}

#[test]
fn kits_secret_guard_covers_every_file() {
    let planted = format!("ms1{}", "q".repeat(45));
    let m = family_model();
    // The second file holds it: the first is not written either.
    let mut plans = m.plans(who(&m, "bob"), 12, MAX_BYTES).unwrap();
    plans[1].text.push_str(&planted);
    let out = scratch("kits_secret_guard_plans");
    assert!(matches!(write(&out, &plans), Err(WriteError::Secret)));
    assert_eq!(fs::read_dir(&out).unwrap().count(), 0, "nothing written");
    // The request's writer.
    let out = scratch("kits_secret_guard_request");
    let got = refugium_view::kits::request::write(&out, "13c4b468c0602615", &planted);
    assert!(matches!(got, Err(WriteError::Secret)), "{got:?}");
    assert_eq!(fs::read_dir(&out).unwrap().count(), 0, "nothing written");
}
