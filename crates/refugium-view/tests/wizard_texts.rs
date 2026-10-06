//! Every text the wizard shows as the spec's is verbatim from
//! `design/SPEC_ui_refugium_wallet.md` (whitespace folded, as the spec wraps).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::fixtures::wizard as fx;
use refugium_view::wizard::texts;

fn spec() -> String {
    let p = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../design/SPEC_ui_refugium_wallet.md"
    );
    let s = std::fs::read_to_string(p).unwrap();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn fold(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn spec_texts_are_verbatim() {
    let spec = spec();
    let mut missing = Vec::new();
    for (at, t) in texts::SPEC.iter().chain([&("§8.1", fx::GATE_STEP7)]) {
        if !spec.contains(&fold(t)) {
            missing.push(format!("{at}: {t}"));
        }
    }
    assert!(
        missing.is_empty(),
        "not in the spec:\n{}",
        missing.join("\n")
    );
}

#[test]
fn composed_texts_are_not_claimed_as_the_specs() {
    // The composed texts are the wizard's own words, kept apart for U0.
    for t in texts::COMPOSED {
        assert!(!texts::SPEC.iter().any(|(_, s)| s == t));
    }
}

#[test]
fn fill_replaces_placeholders() {
    assert_eq!(
        texts::fill(
            texts::KEEP_PLATE,
            &[("<L>", "A"), ("<setup code>", "FAM-1")]
        ),
        "keep plate A: it serves FAM-1"
    );
}
