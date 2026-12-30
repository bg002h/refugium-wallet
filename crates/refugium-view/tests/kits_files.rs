//! The payload plans (plan PR1; spec 6.2).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

use std::fs;

use refugium_view::kits::files::{MAX_BYTES, MAX_CODES, write};
use refugium_view::kits::request::WriteError;
use support::kits::*;

#[test]
fn kits_cards_by_place() {
    let m = family_model();
    for name in ["bob", "cara"] {
        let person = who(&m, name);
        let cards = m.cards(person);
        let plans = m.plans(person, 12, MAX_BYTES).unwrap();
        assert_eq!(plans.len(), 2, "{name}");
        // Every card is in one file, by its place in the kit.
        assert_eq!(plans[0].cards.start, 0);
        assert_eq!(plans[0].cards.end, plans[1].cards.start);
        assert_eq!(plans[1].cards.end, cards.len());
        for (i, p) in plans.iter().enumerate() {
            assert_eq!((p.x, p.y), (i + 1, 2));
            assert_eq!(
                p.name,
                format!(
                    "refugium-kit-7158f72c-{}-{}.txt",
                    m.people()[person].file_name(),
                    i + 1
                )
            );
            let own: Vec<String> = cards[p.cards.clone()]
                .iter()
                .flat_map(|c| c.strings.clone())
                .collect();
            assert!(own.len() <= 12);
            use mr_codec::sitting::sealed::{format_hash, public_data_hash};
            let input: Vec<&str> = own.iter().map(String::as_str).collect();
            assert_eq!(p.digest, format_hash(&public_data_hash(&input, false)));
            for code in &own {
                assert!(p.text.contains(code.as_str()), "{name} {}: {code}", p.x);
            }
        }
        let one = m.plans(person, MAX_CODES, MAX_BYTES).unwrap();
        assert_eq!(one.len(), 1);
        let bytes = cards
            .iter()
            .flat_map(|c| &c.strings)
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\n")
            .len();
        assert_eq!(m.plans(person, MAX_CODES, bytes).unwrap().len(), 1);
        assert!(
            m.plans(person, MAX_CODES, bytes - 1)
                .is_ok_and(|files| files.len() > 1)
        );
        assert!(m.plans(person, MAX_CODES, 1).is_err());
        let dir = scratch(&format!("kits_cards_by_place_{name}"));
        let written = write(&dir, &plans).unwrap();
        assert_eq!(written.len(), 2);
        assert_eq!(write(&dir, &plans).unwrap(), written, "the same contents");
        // A file with other contents stops every write.
        fs::remove_file(&written[0]).unwrap();
        fs::write(&written[1], "other\n").unwrap();
        assert!(matches!(write(&dir, &plans), Err(WriteError::Exists(_))));
        assert!(!written[0].exists());
    }
    assert!(
        m.plans(who(&m, "bob"), 1, MAX_BYTES).is_err(),
        "a card of 3 codes"
    );
}
