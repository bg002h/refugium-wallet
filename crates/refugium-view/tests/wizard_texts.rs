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
        "if this is an heir's path: at slot 0, path @5 opens 65,535 blocks (409 to 501 days) after each deposit, before your lead of 1y: use a to-deadline row (§10) or refresh each UTXO within 65,535 blocks (409 to 501 days)"
    );
}

// ---- mr's own source (review GUI-M1-R3 M4) --------------------------------
//
// The pins above compare a fixture with a literal typed in this repo. These
// compare the fixtures with mr's source itself: the checkout of the pinned
// `mr-codec` git dependency (the whole mr repository, `mr-cli` included),
// found through `cargo metadata`. A bump of the rev that moves mr's words
// fails here. They fail, never skip, when the checkout cannot be found.

/// The root of the `mnemonic-refugium` checkout cargo built `mr-codec` from.
fn mr_checkout() -> std::path::PathBuf {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = std::process::Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--locked", "--offline"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "cargo metadata: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    // Windows paths are JSON-escaped (`\\`): fold them to `/`.
    let json = String::from_utf8(out.stdout).unwrap().replace("\\\\", "/");
    let tail = "/crates/mr-codec/Cargo.toml\"";
    let end = json.find(tail).expect("mr-codec in the dependency graph");
    let key = "\"manifest_path\":\"";
    let start = json[..end].rfind(key).unwrap() + key.len();
    let root = std::path::PathBuf::from(&json[start..end]);
    assert!(
        root.join("crates/mr-cli/src/create.rs").is_file(),
        "mr's create.rs is not in {}",
        root.display()
    );
    root
}

fn mr_file(rel: &str) -> String {
    std::fs::read_to_string(mr_checkout().join(rel)).unwrap()
}

/// The text between the first `from` and the next `to` after it.
fn between<'a>(s: &'a str, from: &str, to: &str) -> &'a str {
    let a = s.find(from).unwrap_or_else(|| panic!("no `{from}` in mr")) + from.len();
    let b = s[a..].find(to).unwrap_or_else(|| panic!("no `{to}` in mr")) + a;
    &s[a..b]
}

#[test]
fn preset_descriptions_are_the_pinned_mr_sources() {
    let src = mr_file("crates/mr-codec/src/app/create.rs");
    let table = between(
        &src,
        "TEMPLATE_PRESETS: [(&str, &str, &str); 6] = [",
        "\n];",
    );
    let literals: Vec<&str> = table.split('"').skip(1).step_by(2).collect();
    assert_eq!(literals.len(), 18, "six (name, template, description) rows");
    let theirs: Vec<(&str, &str)> = literals.chunks(3).map(|r| (r[0], r[2])).collect();
    let ours: Vec<(&str, &str)> = fx::MR_PRESET_DESCRIPTIONS.to_vec();
    assert_eq!(ours, theirs);
}

#[test]
fn preset_notes_are_the_pinned_mr_sources() {
    let src = mr_file("crates/mr-codec/src/app/create.rs");
    let privacy = between(&src, "const PRESET_PRIVACY: &str = \"", "\";");
    assert_eq!(fx::MR_PRESET_PRIVACY, privacy);
    let duty = between(&src, "if name.starts_with(\"3of5-2heirs\") {", "}");
    let duty = duty.split('"').nth(1).unwrap();
    assert_eq!(fx::MR_HEIR1_DUTY, duty);
}

#[test]
fn the_to_deadline_alternative_is_the_pinned_mr_template_filled() {
    // mr-codec `current.rs`: the warning's string continuation (`\` at a line
    // end drops the newline and the next line's indent).
    let raw = mr_file("crates/mr-codec/src/current.rs");
    let at = raw.find("\"if this is an heir's path: at slot {}").unwrap() + 1;
    let literal = between(&raw[at..], "", "\",\n");
    let template: String = literal
        .split("\\\n")
        .enumerate()
        .map(|(i, p)| if i == 0 { p } else { p.trim_start() })
        .collect();
    let n = refugium_view::dashboard::format::wait_text(65_535);
    let filled = template
        .replacen("{}", "0", 1)
        .replace("{keys}", "@5")
        .replace("{opens}", &n)
        .replacen("{}", "1y", 1)
        .replace("{advice}", &format!("within {n}"));
    assert_eq!(fx::mr_to_deadline_alternative(), filled);
}

#[test]
fn twelve_word_refusal_is_the_pinned_mr_template_filled() {
    // UI §8.4 "The 12-word rule" (plan lane D23, D23-3 GREEN): the stand-in
    // wizard's refusal is mr-codec's `error.rs` template at the pin, filled
    // for seed E. The other §8.4 rows the fixtures hold (the presets, the
    // privacy note, heir 1's note, the to-deadline alternative) are pinned
    // above.
    let src = mr_file("crates/mr-codec/src/error.rs");
    let rest = between(&src, "\"seed {0} has 12 words: ", "\"");
    let theirs = format!("seed E has 12 words: {}", rest.replace("{0}", "E"));
    let d = fx::override_draft();
    let ours = &d.steps[refugium_view::wizard::Step::PeopleRoles.index()].refusals[0].text;
    assert_eq!(*ours, theirs);
}

/// The ways a line of mr's `verify` can say it passed: each string literal of
/// mr-codec that begins "verify: passed", up to its first `:` or `.` after that.
/// A new or changed one fails here: decide its state at Restore step 5
/// (`Step5State`, row `check_every_passed_but_ending_has_its_state`).
#[test]
fn verify_endings_are_the_pinned_mr_sources() {
    const PASSED: &str = "\"verify: passed";
    let mut files = vec![mr_checkout().join("crates/mr-codec/src")];
    let mut found: Vec<String> = Vec::new();
    while let Some(p) = files.pop() {
        if p.is_dir() {
            files.extend(std::fs::read_dir(&p).unwrap().map(|e| e.unwrap().path()));
            continue;
        }
        if p.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let src = std::fs::read_to_string(&p).unwrap();
        for line in src.lines().filter(|l| !l.trim_start().starts_with("//")) {
            for (at, _) in line.match_indices(PASSED) {
                // `\"`: another text quotes the line (`create`'s advice).
                if line[..at].ends_with('\\') {
                    continue;
                }
                let rest = &line[at + PASSED.len()..];
                let end = rest.find([':', '.', '"']).unwrap_or(rest.len());
                found.push(rest[..end].to_owned());
            }
        }
    }
    found.sort();
    assert_eq!(
        found,
        [
            "",
            // `--hot-record`'s and `--seat-lines`', which the wallet never sends.
            " for hot child {ct}'s parentage",
            " for the seeds these lines name",
            ", but no plate, record or seed was compared at {}",
            ", but not everything you gave was compared",
            ", but only the card itself was read",
            ", but only the card itself was read",
            ", but only the cards themselves were read",
            ", but only the cards themselves were read",
            ", but seat @{i} is only filled",
            ", but seats {} are only filled",
            ", but the first card itself was compared with nothing",
            // `--against`'s, which the wallet never sends.
            ", but {q}",
        ]
    );
}

#[test]
fn epoch_step_line_is_built_from_mrs_delta() {
    use mr_codec::eval::EpochAxis;
    use mr_codec::guard::{SUGGESTED_DELTA_BLOCKS, delta_duration};
    use mr_codec::tip::fmt_int;
    let axis = EpochAxis {
        delta_height: Some(SUGGESTED_DELTA_BLOCKS),
        ..EpochAxis::default()
    };
    let want = format!(
        "Each epoch moves the heir deadline by {} blocks, {}",
        fmt_int(i128::from(SUGGESTED_DELTA_BLOCKS)),
        delta_duration(&axis)
    );
    assert_eq!(
        want,
        "Each epoch moves the heir deadline by 52,560 blocks, 1 epoch ≈ 347 … 383 days"
    );
    let m = fx::model(fx::clean_draft());
    let got: Vec<&str> = m
        .view()
        .sections
        .iter()
        .flat_map(|s| s.lines.iter())
        .map(|l| l.text.as_str())
        .filter(|t| t.starts_with("Each epoch moves the heir deadline by"))
        .collect();
    assert_eq!(got, [want.as_str()]);
}
