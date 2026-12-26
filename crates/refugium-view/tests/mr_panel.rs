//! Calling mr and showing what it printed (plan lane D23, phase D23-1; UI
//! spec §4.1.1 "Showing an `Outcome`", "Where mr names a flag"; §4.6.1 "No
//! other field takes a seed"; §12.1 "What each field accepts"). Every
//! expected text is the spec's, typed here, never the module's constant.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mr_codec::api::{Failure, Io, Outcome, Report, ScriptedIo};
use refugium_view::field_guard::{self, GuardedText};
use refugium_view::mr_panel::{CallScreen, CallState, LegendContext, Mark, Panel, Shown};

/// §4.6.1's text, verbatim.
const SEED_RULE: &str = "This looks like seed words. Refugium Wallet never takes cold seeds here. If these are the words of one of your cold seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";
/// §4.1.1 codes 1 to 63's reason, verbatim.
const REFUSED: &str = "mr refused: correct what its text names, then try again.";
/// §4.1.1 code 64's text, verbatim.
const USAGE: &str = "Refugium Wallet built a request that mr refuses as a usage error. This is a bug in Refugium Wallet; nothing was saved.";
/// §4.1.1 code 101 (and any code no class covers)'s text, verbatim.
const INTERNAL: &str = "mr stopped on an internal error. This is a bug in mr, not in what you gave it; nothing was saved.";

/// §4.1.1's six legend lines, in the fixed list's order, with the flag each
/// one is for.
const LEGEND: [(&str, &str); 6] = [
    ("--keys", "`--keys` is the field Plates and key records."),
    ("--seat-check", "`--seat-check` is the field Seat checks."),
    ("--digest", "`--digest` is the field Refugium digest."),
    ("--set-id", "`--set-id`: this version does not ask for it."),
    (
        "--seeds",
        "`--seeds`: Refugium Wallet never takes a seed on this computer (D13); give the seat's mk1 plate or key record instead.",
    ),
    (
        "mr repair",
        "`mr repair`: not part of this version: re-read the string from the steel and type it \
         again.",
    ),
];

/// A constructed `Outcome` (API spec §3.2: `report` and `result` are public).
fn outcome(
    out: &[&str],
    warnings: &[&str],
    notes: &[&str],
    result: Result<u8, Failure>,
) -> Outcome<()> {
    let mut report = Report::default();
    for l in out {
        report.line(*l);
    }
    for w in warnings {
        report.warn(*w);
    }
    for n in notes {
        report.note(*n);
    }
    Outcome {
        report,
        result: result.map(|c| (c, ())),
    }
}

fn texts(panel: &Panel) -> Vec<&str> {
    panel.lines().iter().map(|l| l.text.as_str()).collect()
}

#[test]
fn panel_lines_in_order() {
    let o = outcome(
        &["set id: c28a084c0fcb06a1", "", "two\nlines"],
        &["a warning"],
        &["a note"],
        Err(Failure::no("a refusal")),
    );
    let mut io = ScriptedIo::new("");
    io.stderr_line("io line 1");
    io.stderr_line("io line 2");
    let panel = Panel::of(&o, &io);
    // stdout, then the Io's stderr, then the outcome's stderr (its notes,
    // warnings and failure line, in mr's own order), one line per line,
    // the blank line kept.
    assert_eq!(
        texts(&panel),
        [
            "set id: c28a084c0fcb06a1",
            "",
            "two",
            "lines",
            "io line 1",
            "io line 2",
            "a note",
            "warning: a warning",
            "mr: a refusal",
        ]
    );
    // The same from the three texts directly.
    let direct = Panel::new(&o.stdout(), io.stderr(), &o.stderr());
    assert_eq!(texts(&direct), texts(&panel));
    // Nothing merged: a stream's lines are never joined to the next one's.
    let p = Panel::new("a", "b", "c");
    assert_eq!(texts(&p), ["a", "b", "c"]);
    // Empty streams give no line.
    assert!(Panel::new("", "", "").lines().is_empty());
}

#[test]
fn panel_warning_lines_amber() {
    let p = Panel::new(
        "warning: on stdout\nnot a warning: here\n",
        "warning: from io\n",
        "warning:no space\nWarning: capital\n",
    );
    let marks: Vec<Mark> = p.lines().iter().map(|l| l.mark).collect();
    assert_eq!(
        marks,
        [
            Mark::Warning,
            Mark::Plain,
            Mark::Warning,
            Mark::Plain,
            Mark::Plain
        ]
    );
}

#[test]
fn panel_failure_line_also_at_top() {
    let p = Panel::new(
        "first\nmr: on stdout\n",
        "",
        "warning: w\nmr: the refusal\n",
    );
    // At the top, in their order...
    assert_eq!(p.top(), ["mr: on stdout", "mr: the refusal"]);
    // ...and in their place, nothing removed.
    assert_eq!(
        texts(&p),
        ["first", "mr: on stdout", "warning: w", "mr: the refusal"]
    );
    assert_eq!(p.lines()[1].mark, Mark::Failure);
    assert_eq!(p.lines()[3].mark, Mark::Failure);
    // A line that only contains it is not a failure line.
    let q = Panel::new("see mr: here\n", "", "");
    assert!(q.top().is_empty());
    assert_eq!(q.lines()[0].mark, Mark::Plain);
}

#[test]
fn panel_copy_all_text() {
    let p = Panel::new("a\n\nb\n", "c\n", "warning: d\nmr: e\n");
    assert_eq!(p.copy_all(), "a\n\nb\nc\nwarning: d\nmr: e");
    assert_eq!(Panel::new("", "", "").copy_all(), "");
}

#[test]
fn outcome_code0_success() {
    let o = outcome(&["verify: passed"], &[], &[], Ok(0));
    let io = ScriptedIo::new("");
    let shown = Shown::of(&o, &io);
    assert_eq!(shown.state(), CallState::Success);
    assert!(shown.lead().is_empty());
    assert!(shown.continue_enabled());
    assert_eq!(shown.continue_reason(), None);
    assert_eq!(texts(shown.panel()), ["verify: passed"]);
}

#[test]
fn outcome_code1_refusal() {
    let o = outcome(
        &["set id: c28a084c0fcb06a1"],
        &["a warning"],
        &[],
        Err(Failure::invalid(
            "seat @1, letter P: no seed and no plate given",
        )),
    );
    let io = ScriptedIo::new("");
    let shown = Shown::of(&o, &io);
    assert_eq!(shown.state(), CallState::Refused);
    // The failure line(s) first, then the panel.
    assert_eq!(
        shown.lead(),
        ["mr: seat @1, letter P: no seed and no plate given"]
    );
    assert_eq!(
        texts(shown.panel()),
        [
            "set id: c28a084c0fcb06a1",
            "warning: a warning",
            "mr: seat @1, letter P: no seed and no plate given",
        ]
    );
    assert!(!shown.continue_enabled());
    assert_eq!(shown.continue_reason(), Some(REFUSED));
    // Code 1 with no failure line (a refusal mr prints on stdout).
    let o = outcome(&["verify: failed"], &[], &[], Ok(1));
    let shown = Shown::of(&o, &io);
    assert_eq!(shown.state(), CallState::Refused);
    assert_eq!(shown.continue_reason(), Some(REFUSED));
}

#[test]
fn outcome_code64_usage() {
    let o = outcome(&[], &[], &[], Err(Failure::usage("unknown --chain value")));
    let io = ScriptedIo::new("");
    let mut screen = CallScreen::new(vec!["mr1 as typed".to_owned(), "mk1 as typed".to_owned()]);
    screen.show(Shown::of(&o, &io));
    let shown = screen.shown().unwrap();
    assert_eq!(shown.state(), CallState::Usage);
    assert_eq!(shown.lead(), [USAGE]);
    assert_eq!(texts(shown.panel()), ["mr: unknown --chain value"]);
    assert!(!shown.continue_enabled());
    // The inputs stay as typed.
    assert_eq!(screen.inputs(), &["mr1 as typed", "mk1 as typed"]);
}

#[test]
fn outcome_class_codes_refusal() {
    // Exit-code spec R12: 1 to 63 are sums of bits, each a refusal of what was
    // given (no, invalid, refused, a file or helper failed), never usage.
    let io = ScriptedIo::new("");
    for code in [1u8, 2, 3, 8, 32, 34, 63] {
        let f = Failure {
            code,
            message: "m".into(),
            keep: None,
        };
        let s = Shown::of(&outcome(&[], &[], &[], Err(f)), &io);
        assert_eq!(s.state(), CallState::Refused, "{code}");
        assert_eq!(s.lead(), ["mr: m"], "{code}");
        assert_eq!(s.continue_reason(), Some(REFUSED), "{code}");
    }
    for f in [
        Failure::no("m"),
        Failure::invalid("m"),
        Failure::refused("m"),
        Failure::io("m"),
    ] {
        let s = Shown::of(&outcome(&[], &[], &[], Err(f)), &io);
        assert_eq!(s.state(), CallState::Refused);
    }
    // A sum held in an Ok result (a refusal mr prints on stdout).
    let two = Shown::of(&outcome(&["x"], &[], &[], Ok(2)), &io);
    assert_eq!(two.state(), CallState::Refused);
}

/// The numbers are the exit-code spec's §3 table and R11's legend (mr-codec's
/// copy, which refugium-wallet uses as is).
#[test]
fn exit_codes_pinned_to_the_spec() {
    use mr_codec::app::exit_codes::*;
    assert_eq!(
        (OK, NO, INVALID, UNVERIFIED, REFUSED, REPAIRED, IO),
        (0, 1, 2, 4, 8, 16, 32)
    );
    assert_eq!((USAGE, INTERNAL, STOPPED), (64, 101, 130));
    assert_eq!(
        LEGEND,
        "Exit status: 0 = done, every check passed. 64 = bad command line, nothing ran. \
         101 = internal error. 130 = stopped by the operator. Other codes from 128 up = \
         killed by a signal. Otherwise the sum (1 to 63) of: 1 a check said no; 2 an input \
         is invalid; 4 verify the result before trusting it; 8 refused (network mismatch, \
         secret on the command line, unsafe output); 16 a correction was applied; 32 a \
         file, device or helper failed."
    );
}

/// Review M1: no `api` call the wallet makes can return 16 (only `repair` sets it, and
/// the wallet never calls it); if one did, a 16 alone fails closed as a refusal, never
/// as success.
#[test]
fn sixteen_alone_fails_closed() {
    let io = ScriptedIo::new("");
    assert_eq!(CallState::of_code(16), CallState::Refused);
    let s = Shown::of(&outcome(&["x"], &[], &[], Ok(16)), &io);
    assert_eq!(s.state(), CallState::Refused);
    assert!(!s.continue_enabled());
}

#[test]
fn outcome_internal_and_other_codes() {
    let io = ScriptedIo::new("");
    let other = Failure {
        code: 101,
        message: "m".into(),
        keep: None,
    };
    let s = Shown::of(&outcome(&[], &[], &[], Err(other)), &io);
    assert_eq!(s.state(), CallState::Internal);
    assert_eq!(s.lead(), [INTERNAL]);
    assert!(!s.continue_enabled());
    assert_eq!(s.continue_reason(), None);
    assert_eq!(texts(s.panel()), ["mr: m"]);
    // Outside 0 to 64 and not 101: ended abnormally, shown as 101 (R12).
    for code in [65u8, 100, 102, 125, 130, 255] {
        assert_eq!(CallState::of_code(code), CallState::Internal, "{code}");
    }
    assert_eq!(CallState::of_code(0), CallState::Success);
    assert_eq!(CallState::of_code(1), CallState::Refused);
    assert_eq!(CallState::of_code(2), CallState::Refused);
    assert_eq!(CallState::of_code(64), CallState::Usage);
    assert_eq!(CallState::of_code(101), CallState::Internal);
}

#[test]
fn legend_lines_only_for_flags_present() {
    // None present: no legend.
    let p = Panel::new("verify: passed\n", "", "");
    assert!(p.legend(LegendContext::Default).is_empty());
    // Each flag alone gives exactly its own line.
    for (flag, line) in LEGEND {
        let p = Panel::new(&format!("x {flag} y\n"), "", "");
        assert_eq!(p.legend(LegendContext::Default), [line], "{flag}");
    }
    // Present anywhere in the panel's text (here: the failure line), in the
    // fixed list's order whatever order the text names them.
    let p = Panel::new(
        "use mr repair\n",
        "",
        "mr: give `--seeds` or `--keys`; or --set-id, --digest, --seat-check\n",
    );
    let all: Vec<&str> = LEGEND.iter().map(|(_, l)| *l).collect();
    assert_eq!(p.legend(LegendContext::Default), all);
    // A flag named twice gives its line once.
    let p = Panel::new("--keys --keys\n", "--keys\n", "");
    assert_eq!(p.legend(LegendContext::Default), [LEGEND[0].1]);
}

#[test]
fn legend_minted_seeds_variant() {
    let minted = "`--seeds` (in the kit notes): a check each holder runs with `mr` on their own offline computer, typing their own seed at its seeds prompt (`--seeds -`), never on the command line. Refugium Wallet does not run it and cannot (D13). It must pass before the first deposit.";
    let keys = "`--keys` (in the kit notes): the mk1 plates or key records each holder gives \
`mr` at their own kit.";
    let p = Panel::new("mr verify MR1 --seeds 0=... --keys @1=mk1...\n", "", "");
    assert_eq!(
        p.legend(LegendContext::Minted),
        [keys, minted],
        "the --keys and --seeds lines read Create's Minted texts"
    );
    assert_eq!(p.legend(LegendContext::Default), [LEGEND[0].1, LEGEND[4].1]);
}

/// The text naming every flag of the fixed list, once each.
const ALL_FLAGS: &str = "--keys --seat-check --digest --set-id --seeds mr repair";

#[test]
fn legend_create_lines() {
    use refugium_view::mr_panel::legend;
    assert_eq!(
        legend(ALL_FLAGS, LegendContext::Create),
        [
            "`--keys` is the Key record field of each seat at step 3.",
            "`--seat-check`: Create does not ask for it.",
            "`--digest`: Create does not ask for it.",
            "`--set-id`: this version does not ask for it.",
            "`--seeds`: Refugium Wallet never takes a seed on this computer (D13); give the seat's mk1 plate or key record instead.",
            "`mr repair`: not part of this version: re-read the string from the steel and type \
             it again.",
        ],
        "Create's lines before Minted"
    );
    assert_eq!(
        legend("x --keys y", LegendContext::Create),
        ["`--keys` is the Key record field of each seat at step 3."]
    );
    let default: Vec<&str> = LEGEND.iter().map(|(_, l)| *l).collect();
    assert_eq!(
        legend(ALL_FLAGS, LegendContext::Default),
        default,
        "Default's six lines unchanged"
    );
}

#[test]
fn legend_minted_lines() {
    use refugium_view::mr_panel::legend;
    assert_eq!(
        legend(ALL_FLAGS, LegendContext::Minted),
        [
            "`--keys` (in the kit notes): the mk1 plates or key records each holder gives `mr` \
             at their own kit.",
            "`--seat-check` (in the kit notes): the seat-check values each holder's kit notes \
             give.",
            "`--digest` (in the kit notes): this Refugium's digest, shown above as Refugium digest.",
            "`--set-id` (in the kit notes): this Refugium's set id, shown above as Set id.",
            "`--seeds` (in the kit notes): a check each holder runs with `mr` on their own offline computer, typing their own seed at its seeds prompt (`--seeds -`), never on the command line. Refugium Wallet does not run it and cannot (D13). It must pass before the first deposit.",
            "`mr repair`: not part of this version: re-read the string from the steel and type \
             it again.",
        ],
        "Create's lines on Minted"
    );
    assert_eq!(
        legend(ALL_FLAGS, LegendContext::Restore),
        [
            "`--keys` is the field Key plate.",
            LEGEND[1].1,
            LEGEND[2].1,
            LEGEND[3].1,
            "`--seeds`: Refugium Wallet never takes a seed on this computer (D13); give the seat's mk1 plate instead.",
            LEGEND[5].1,
        ],
        "Restore's lines unchanged"
    );
}

#[test]
fn legend_restore_variants() {
    let keys = "`--keys` is the field Key plate.";
    let seeds = "`--seeds`: Refugium Wallet never takes a seed on this computer (D13); give the seat's mk1 plate instead.";
    let p = Panel::new(
        "",
        "",
        "mr: seat @1, letter P: no seed and no plate given: give seat @1's seed with `--seeds` \
or its mk1 plate with `--keys`; --digest\n",
    );
    assert_eq!(
        p.legend(LegendContext::Restore),
        [keys, LEGEND[2].1, seeds],
        "the --keys and --seeds lines read Restore's texts; the others are unchanged"
    );
}

fn refused(raw: &str) -> bool {
    let mut f = GuardedText::default();
    f.edit(raw);
    match f.refusal() {
        Some(text) => {
            assert_eq!(text, SEED_RULE, "the rule's text, verbatim");
            assert_eq!(f.text(), "", "a refused text is cleared");
            true
        }
        None => {
            assert_eq!(f.text(), raw, "an accepted text stays as typed");
            false
        }
    }
}

#[test]
fn seed_rule_six_words_refused() {
    // The BIP-39 English list, any case, split on any whitespace (PMD-7r).
    assert!(refused("bacon bacon bacon bacon bacon bacon"));
    assert!(refused("Zebra FLAG gas Slice summer THEY"));
    assert!(refused("bacon\tflag\ngas\r\nslice  summer they"));
    // A run of 6 inside other text, and a longer run.
    assert!(refused(
        "@0=[deadbeef/270028h] bacon flag gas slice summer they zebra"
    ));
    // Across a multi-line field's lines: the field's text holds the run.
    assert!(refused("mr1qq bacon flag gas\nslice summer they"));
    // After a refusal, the next accepted edit clears the text of the rule.
    let mut f = GuardedText::default();
    f.edit("bacon flag gas slice summer they");
    assert_eq!(f.refusal(), Some(SEED_RULE));
    f.edit("mr1qq");
    assert_eq!(f.refusal(), None);
    assert_eq!(f.text(), "mr1qq");
}

#[test]
fn seed_rule_ms1_refused() {
    // Whatever the checksum (these have none that verifies), either case.
    assert!(refused("ms10qqqqqqqqqqqqqq"));
    assert!(refused("MS10QQQQQQQQQQQQQQ"));
    assert!(refused("  ms1"));
    // A token of the text that begins ms1.
    assert!(refused("mr1qq\nms12nameaxxxxxxxx"));
    // Not a prefix: not refused.
    assert!(!refused("mr1qqms1qq"));
    assert!(!refused("tb1qms1"));
}

#[test]
fn seed_rule_five_words_allowed() {
    assert!(!refused("bacon flag gas slice summer"));
    // Two runs of 5, split by a word not on the list.
    assert!(!refused(
        "bacon flag gas slice summer refugium they zebra bacon flag gas"
    ));
    // Six tokens, one of them not a list word.
    assert!(!refused("bacon flag gas slice summer theyy"));
    assert!(!refused(""));
    assert!(field_guard::check("bacon flag gas slice summer").is_ok());
    assert!(field_guard::check("bacon flag gas slice summer they").is_err());
}

#[test]
fn whitespace_rule_per_value() {
    // One value: runs of spaces, tabs and line breaks become one space; the
    // ends are trimmed.
    assert_eq!(
        field_guard::value("  mk1qq  qqqq\t\tqqqq\r\n  qqqq \n"),
        "mk1qq qqqq qqqq qqqq"
    );
    assert_eq!(
        field_guard::value("\t`--seat-check  @0=x`\r\n"),
        "`--seat-check @0=x`"
    );
    assert_eq!(field_guard::value(" \t\r\n "), "");
    // Card lines: each line is a value of its own.
    assert_eq!(
        field_guard::line_values("mr1aa  bb \n\t mr1cc\r\nmr1dd\t\rmr1ee"),
        ["mr1aa bb", "mr1cc", "mr1dd", "mr1ee"]
    );
    assert_eq!(field_guard::line_values("mr1aa"), ["mr1aa"]);
}

/// D24-E33 (19) (STOP 2 ruling): in mr's text shown in Plex Mono, "Δ"
/// (U+0394) is shown as "∆" (U+2206), Plex Mono's same glyph; nothing else
/// changes.
#[test]
fn mr_panel_mono_substitutes() {
    use refugium_view::mr_panel::{MONO_SUBSTITUTES, for_mono};
    assert_eq!(MONO_SUBSTITUTES, [('\u{0394}', '\u{2206}')]);
    assert_eq!(
        for_mono("Δ = 65,536 blocks ≈ 409.6 days at 9 minutes per block, from the preset"),
        "\u{2206} = 65,536 blocks ≈ 409.6 days at 9 minutes per block, from the preset"
    );
    assert_eq!(for_mono("σ_base … § → ≈ · abc"), "σ_base … § → ≈ · abc");
}

#[test]
fn seed_rule_numbered_lists_and_pipe_delimiters() {
    let words = ["bacon", "flag", "gas", "slice", "summer", "they"];
    for sep in [" – ", " -- ", ". - ", " . ", " : ", " ) ", "/ "] {
        let layout = words
            .iter()
            .enumerate()
            .map(|(i, w)| format!("{}{sep}{w}", i + 1))
            .collect::<Vec<_>>()
            .join(" ");
        assert!(refused(&layout), "separator {sep:?}");
    }
    for layout in [
        "#1 - bacon #2 - flag #3 - gas #4 - slice #5 - summer #6 - they",
        "(1) - bacon (2) - flag (3) - gas (4) - slice (5) - summer (6) - they",
        "(1)bacon(2)flag(3)gas(4)slice(5)summer(6)they",
        "#1bacon #2flag #3gas #4slice #5summer #6they",
    ] {
        assert!(refused(layout));
    }
    for sep in [" | ", " / ", "/", ".", "+", "_", "｜"] {
        assert!(refused(&words.join(sep)), "{sep:?}");
        assert!(!refused(&words[..5].join(sep)), "{sep:?}");
    }
    for layout in [
        "(1) bacon (2) flag (3) gas (4) slice (5) summer (6) they",
        "[1] bacon [2] flag [3] gas [4] slice [5] summer [6] they",
        "#1 bacon #2 flag #3 gas #4 slice #5 summer #6 they",
        "1- bacon 2- flag 3- gas 4- slice 5- summer 6- they",
        "1 - bacon 2 - flag 3 - gas 4 - slice 5 - summer 6 - they",
        "1.bacon,2.flag,3.gas,4.slice,5.summer,6.they",
        "bacon|flag|gas|slice|summer|they",
    ] {
        assert!(refused(layout), "{layout}");
    }
    assert!(!refused("bacon|flag|gas|slice|summer"));
    assert!(!refused("bacon flag gas @3 - slice summer they"));
    assert!(!refused("bacon flag gas 3 - - slice summer they"));
}

/// rw-seed-guard-layout-gaps + k-seed-guard (architect-secmn-stops-rw-1206 E6): numbers and
/// punctuation separate words as whitespace does, and a list's numbers neither count nor break
/// a run; `ms1` begins any run of letters and digits.
#[test]
fn seed_rule_list_layouts_refused() {
    assert!(refused(
        "1. bacon\n2. flag\n3. gas\n4. slice\n5. summer\n6. they"
    ));
    assert!(refused(
        "1) bacon 2) flag 3) gas 4) slice 5) summer 6) they"
    ));
    assert!(refused("bacon, flag, gas, slice, summer, they"));
    assert!(refused("bacon,flag,gas,slice,summer,they"));
    assert!(refused("\"ms10qqqqqqqqqqqqqq\""));
    assert!(refused("codex32:ms10qqqqqqqqqqqqqq"));
    assert!(refused("1 bacon 2 flag 3 gas 4 slice 5 summer 6 they"));
    assert!(refused("1.bacon 2.flag 3.gas 4.slice 5.summer 6.they"));
    // A signer's own layout (Coldcard `%2d: %s`) and its unspaced form.
    assert!(refused(
        " 1: bacon\n 2: flag\n 3: gas\n 4: slice\n 5: summer\n 6: they"
    ));
    assert!(refused("1:bacon 2:flag 3:gas 4:slice 5:summer 6:they"));
    assert!(!refused("Meet at 10:30, 11:45, 12:15"));
    // A number inside a piece breaks a run: a public kit's own heading and key line.
    assert!(!refused(
        "# Public seat key @3\nseat key: seat @3 (letter G): x"
    ));
    assert!(refused("@0=ms10qqqqqqqqqqqqqq"));
    // A piece of punctuation alone breaks a run (E6): 3 + 3 words are not 6.
    assert!(!refused("bacon flag gas - slice summer they"));
    assert!(!refused("bacon flag gas ... slice summer they"));
    assert!(refused("/tmp/bacon_flag_gas_slice_summer_they.txt"));
    assert!(refused("/tmp/bacon/flag/gas/slice/summer/they"));
    assert!(refused("bacon/flag_gas.slice+summer/they"));
    for path in [
        "/media/ann/USB Stick/bacon flag gas slice summer they.txt",
        "~/bacon-flag-gas-slice-summer-they.txt",
        "C:/bacon/flag/gas/slice/summer/they",
        "C:\\bacon_flag_gas_slice_summer_they.txt",
    ] {
        assert!(refused(path), "{path}");
    }
    let words = ["bacon", "flag", "gas", "slice", "summer", "they"];
    for sep in ["-", "\u{2013}", "\u{2014}"] {
        assert!(refused(&words.join(sep)), "{sep:?}");
    }
    assert!(refused(
        "1\u{2013}bacon 2\u{2013}flag 3\u{2013}gas 4\u{2013}slice 5\u{2013}summer 6\u{2013}they"
    ));
    // Honest text with commas and numbers, five list words, and keys: not refused.
    assert!(!refused(
        "Safe deposit box 1234, First National Bank, Main Street, second floor"
    ));
    assert!(!refused(
        "1. bacon 2. flag 3. gas 4. slice 5. summer 6. refugium"
    ));
    assert!(!refused(
        "@0=[deadbeef/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ"
    ));
    assert!(!refused("mr1qqms1qq"));
}

/// In a field that asks for a file, words of neighbouring folder names are no phrase. Words within
/// one name, names of one word each, and a whole phrase over any names still are.
#[test]
fn seed_rule_in_a_field_that_asks_for_a_file() {
    use refugium_view::field_guard::check_path;
    for path in [
        "/tmp/save_load_behaviour_slp4_gui_failed_close_other_screen_save_again/other_save_again/home/work.dat",
        "/media/ann/USB Stick/family gift/save again/home work.dat",
        "~/family_gift/save_again/home_work.dat",
        "C:/Users/ann/family_gift/save_again/home_work.dat",
        "C:\\Users\\ann\\family gift\\save again\\home work.dat",
        "/home/ann/other_save_again/home/work-save-again.dat",
        "/home/ann/2026/12/family/gift/2026/save/again/home.dat",
        "",
    ] {
        assert_eq!(check_path(path), Ok(()), "{path}");
    }
    for path in [
        "/media/ann/bacon flag gas slice summer they.txt",
        "~/bacon-flag-gas-slice-summer-they.txt",
        "C:\\bacon_flag_gas_slice_summer_they.txt",
        "/bacon/flag/gas/slice/summer/they",
        "/bacon/1/flag/2/gas/3/slice/4/summer/5/they",
        "/bacon//flag//gas//slice//summer//they",
        "/bacon flag/gas slice/summer they/bacon flag/gas slice/summer they",
        "/1 bacon/2 flag/3 gas/4 slice/5 summer/6 they/7 bacon/8 flag/9 gas/10 slice/11 summer/12 they",
        "ms10testsxxxx",
        // No path at all: the rule of every other field.
        "bacon flag gas slice summer they",
        "bacon/flag_gas.slice+summer/they",
        "home.dat bacon flag gas slice summer they",
    ] {
        assert!(check_path(path).is_err(), "{path}");
    }
}

/// Words in the shape of a path are words in every field that asks for no file: whatever stands
/// between two slashes, no part ends the count.
#[test]
fn seed_rule_words_in_the_shape_of_a_path() {
    for text in [
        "/bacon/1/flag/2/gas/3/slice/4/summer/5/they",
        "/bacon//flag//gas//slice//summer//they",
        "/bacon flag/gas slice/summer they",
        "~/bacon_flag/gas_slice/summer_they",
        "C:\\bacon flag\\gas slice\\summer they",
        "bacon\\flag\\gas\\slice\\summer\\they",
        "./1/bacon/2/flag/3/gas/4/slice/5/summer/6/they",
    ] {
        assert!(refused(text), "{text}");
    }
    assert!(!refused("/bacon/1/flag/2/gas/3/slice/4/summer"));
}

#[test]
fn seed_rule_digits_glued_to_a_word_stay() {
    assert!(!refused("bacon flag gas 4slice summer they"));
    assert!(refused("bacon flag gas 4 slice summer they"));
}

#[test]
fn seed_rule_semicolon_separator() {
    assert!(refused("bacon;flag;gas;slice;summer;they"));
}
