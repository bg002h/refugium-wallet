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

#[test]
fn preset_descriptions_are_mrs_verbatim() {
    // Review GUI-M1-R2-B I3 (owner question 11 default): the blurbs are mr's
    // own descriptions, mr-cli `create.rs` `TEMPLATE_PRESETS` at a63892c
    // (lines 358-389), copied verbatim and pinned here.
    assert_eq!(
        fx::MR_PRESET_DESCRIPTIONS,
        [
            (
                "owner-heir",
                "the owner spends any time, the heir after the epoch deadline"
            ),
            (
                "owner-heir-tr",
                "the owner spends any time, the heir after the epoch deadline"
            ),
            ("2of3-heir", "2-of-3, or the heir after the deadline"),
            ("2of3-heir-tr", "2-of-3, or the heir after the deadline"),
            (
                "3of5-2heirs",
                "3-of-5, or heir 1 after older(65535) (per UTXO: the quorum refreshes each within about 410 days), or heir 2 after the deadline"
            ),
            (
                "3of5-2heirs-tr",
                "3-of-5, or heir 1 after older(65535) (per UTXO: the quorum refreshes each within about 410 days), or heir 2 after the deadline"
            ),
        ]
    );
    for p in fx::presets() {
        let (_, desc) = fx::MR_PRESET_DESCRIPTIONS
            .iter()
            .find(|(n, _)| *n == p.preset.mr_name(false))
            .unwrap();
        assert_eq!(p.blurb, *desc);
        assert!(!p.blurb.contains("keys are lost"));
    }
}

#[test]
fn mrs_preset_notes_and_alternative_are_verbatim() {
    // mr-cli `create.rs` `PRESET_PRIVACY` and `preset_notes`, mr-codec
    // `current.rs` `older_lines`'s to-deadline warning, at a63892c.
    assert!(fx::MR_HEIR1_DUTY.starts_with("heir 1's `older(65535)` does not move with the epoch"));
    assert_eq!(
        fx::mr_to_deadline_alternative(),
        "if this is an heir's path: at slot 0, path @5 opens 409 days after each deposit, before your lead of 1y: use a to-deadline row (§10) or refresh each UTXO within 409 days"
    );
}
