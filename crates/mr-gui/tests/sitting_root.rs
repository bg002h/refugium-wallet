//! W-14 stage 4, B2: the Sitting's file layer and root cores (S4-6 to S4-9,
//! S4-12), through the cores alone in a temp directory under
//! `CARGO_TARGET_TMPDIR` (never `/run`).
#![cfg(feature = "sitting")]

use std::cell::Cell;
use std::path::{Path, PathBuf};

use mr_codec::root::Source;
use mr_gui::sitting::files::{self, NotLetters, Part};
use mr_gui::sitting::root::{self, LetterTicks, Refusal, RootOutcome};

// Inputs of the spec's gate-env (S4-14).
const P: &str = "orbit sudden lamp vessel cradle ozone fiber humble tunnel walnut eager spice ritual blanket canyon mirror pledge zebra harbor velvet quarter anchor";
const PZ: &str = "orbit sudden lamp vessel cradle ozone fiber humble tunnel walnut eager spice ritual blanket canyon mirror pledge zebra harbor velvet quarter bitcoinz";
const PV: &str = "abandon ability able about above absent absorb abstract absurd abuse access accident account accuse achieve acid acoustic acquire across act action actor";

fn repeat(n: usize, pat: &str) -> String {
    pat.chars().cycle().take(n).collect()
}
fn po() -> String {
    ["orbit"; 22].join(" ")
}

const FP_TAIL: &str =
    " (screen only: compare it with what `mr child` and `create` print; never write it down)";
fn fp_line(fp: &str) -> String {
    format!("root fingerprint with this passphrase: {fp}{FP_TAIL}")
}

/// A fresh sitting directory as the start makes it: 0700, `in/` and `out/` 0700.
fn sitting(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("w14s4-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    for d in [dir.clone(), dir.join("in"), dir.join("out")] {
        std::fs::create_dir_all(&d).expect("make dir");
        set_mode(&d, 0o700);
    }
    dir
}

#[cfg(unix)]
fn set_mode(p: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode)).expect("chmod");
}
#[cfg(not(unix))]
fn set_mode(_: &Path, _: u32) {}

#[cfg(unix)]
fn mode_of(p: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).expect("stat").permissions().mode() & 0o777
}

fn ticks(letters: &str, none: bool) -> LetterTicks {
    let mut t = LetterTicks {
        none,
        ..LetterTicks::default()
    };
    for c in letters.chars() {
        t.letters[(c as u8 - b'B') as usize] = true;
    }
    t
}

fn read(dir: &Path, part: Part) -> String {
    std::fs::read_to_string(part.path(dir)).expect("read file")
}
fn exists(dir: &Path, part: Part) -> bool {
    std::fs::symlink_metadata(part.path(dir)).is_ok()
}

/// A row's whole path through the cores, up to the root core.
struct Row {
    letters: LetterTicks,
    source: Source,
    draws: String,
    pass: (&'static str, &'static str),
}

/// Run all four Nexts; the root core's outcome and the passphrase part's result.
fn run(dir: &Path, r: &Row) -> (root::Asked, RootOutcome) {
    root::letters_next(dir, &r.letters).expect("letters accepted");
    root::draws_next(dir, &r.draws).expect("draws written");
    root::draws_core(dir, r.source).expect("draws accepted");
    let asked = root::passphrase_next(dir, r.pass.0, r.pass.1).expect("passphrase accepted");
    let out = root::root_core(dir, r.source, &|| true);
    (asked, out)
}

const G1_WORDS: &str = "anxiety above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen elegant";
const G2_WORDS: &str = "abandon above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen enlist";
const G3_WORDS: &str = "anxiety above rice inch tool siren napkin chair entire now comic frame rice inch tool siren napkin chair entire now comic frame rice isolate";
const G4_WORDS: &str = "anxiety able inner sight refuse grape pupil athlete pet genuine grace rival clap aisle aerobic guitar organ legend orphan measure behave fancy parade since";

fn g_rows() -> Vec<(&'static str, Row, &'static str, &'static str, bool)> {
    let row = |letters: LetterTicks, source, draws: String, pass| Row {
        letters,
        source,
        draws,
        pass,
    };
    vec![
        (
            "G-1",
            row(ticks("BD", false), Source::Pills, P.into(), ("", "")),
            "3c69d3d5",
            G1_WORDS,
            false,
        ),
        (
            "G-2",
            row(ticks("", true), Source::Pills, P.into(), ("ab", "ab")),
            "a7b59809",
            G2_WORDS,
            true,
        ),
        (
            "G-3",
            row(
                ticks("BD", false),
                Source::Coins,
                repeat(237, "HTTHTHHHTT"),
                ("", ""),
            ),
            "9a63e0b1",
            G3_WORDS,
            false,
        ),
        (
            "G-4",
            row(
                ticks("BD", false),
                Source::Dice,
                repeat(99, "3615242563"),
                ("", ""),
            ),
            "7a653ef1",
            G4_WORDS,
            false,
        ),
        (
            "G-5",
            row(ticks("", true), Source::Pills, P.into(), ("", "")),
            "affcf9f1",
            G2_WORDS,
            false,
        ),
    ]
}

#[test]
fn w14s4_root_core_rows() {
    for (id, r, fp, words, t13) in g_rows() {
        let dir = sitting(&format!("rows-{id}"));
        let (asked, out) = run(&dir, &r);
        let RootOutcome::Made(made) = out else {
            panic!("{id}: the root core did not make the root");
        };
        // `out/root-1.words` holds the row's words then LF (LF, never CRLF).
        assert_eq!(read(&dir, Part::Words), format!("{words}\n"), "{id}");
        assert_eq!(made.fingerprint, fp_line(fp), "{id}");
        // T22's line is given only for G-2 (a non-empty passphrase).
        assert_eq!(
            asked.t13.as_deref(),
            t13.then_some(mr_codec::error::T22_ROOT_FORM),
            "{id}"
        );
        assert_eq!(&*asked.passphrase, r.pass.0, "{id}");
        // The fingerprint is on screen only: no file holds it.
        for part in [Part::Letters, Part::Draws, Part::Passphrase, Part::Words] {
            assert!(!read(&dir, part).contains("fingerprint"), "{id} {part:?}");
        }
    }
}

const R1_EMPTY: &str = "coins: give exactly 237 flips (H/T), you gave 0";

fn refusal(line: &str, clear: bool) -> Result<(), Refusal> {
    Err(Refusal {
        line: line.to_string(),
        clear,
    })
}

#[test]
fn w14s4_root_core_refusals() {
    // (row, ticks, source, draws, refusal line, clear)
    let cases: Vec<(&str, Source, String, &str, bool)> = vec![
        (
            "G-8",
            Source::Coins,
            "HT".into(),
            "coins: give exactly 237 flips (H/T), you gave 2",
            false,
        ),
        (
            "G-9",
            Source::Coins,
            repeat(237, "hTTHTHHHTT"),
            "coins: flip 1 is not H or T (or 1 or 0)",
            false,
        ),
        (
            "G-10",
            Source::Dice,
            repeat(99, "7615242563"),
            "dice: roll 1 is not a digit 1 to 6",
            false,
        ),
        (
            "G-11",
            Source::Pills,
            PZ.into(),
            "pills: draw 22 is not a word of the BIP-39 English list",
            false,
        ),
        (
            "G-12",
            Source::Pills,
            po(),
            "every source gives mixed bits: this input is a test pattern or a mistake",
            true,
        ),
        (
            "G-13",
            Source::Pills,
            PV.into(),
            "root 1 is made from a published test vector's draws: its words are guessable from the spec; make a new root from new draws",
            true,
        ),
        // Empty draws for each source (S4-R1, S4-R3, S4-R5 with 0).
        ("R-1b", Source::Coins, String::new(), R1_EMPTY, false),
        (
            "R-3b",
            Source::Dice,
            String::new(),
            "dice: at least 92 rolls, you gave 0",
            false,
        ),
        (
            "R-8b",
            Source::Pills,
            String::new(),
            "pills: give exactly 22 draws, you gave 0",
            false,
        ),
    ];
    for (id, source, draws, line, clear) in cases {
        let dir = sitting(&format!("refusals-{id}"));
        root::letters_next(&dir, &ticks("BD", false)).expect("letters");
        root::draws_next(&dir, &draws).expect("draws written");
        let got = root::draws_core(&dir, source);
        assert_eq!(got, refusal(line, clear), "{id}");
        if id == "G-11" {
            assert!(!got.unwrap_err().line.contains("bitcoinz"), "{id}");
        }
        // No later file exists, and the refused draws file is gone.
        for part in [Part::Draws, Part::Passphrase, Part::Words] {
            assert!(!exists(&dir, part), "{id} {part:?}");
        }
        assert!(exists(&dir, Part::Letters), "{id}");
    }
    // G-14: a mismatched repeat (S4-R9) clears both fields, writes nothing.
    let dir = sitting("refusals-G-14");
    root::letters_next(&dir, &ticks("BD", false)).expect("letters");
    root::draws_next(&dir, P).expect("draws written");
    root::draws_core(&dir, Source::Pills).expect("draws accepted");
    let got = root::passphrase_next(&dir, "ab", "ac")
        .err()
        .expect("refused");
    assert_eq!(
        got,
        Refusal {
            line: "root 1's passphrase and its repeat differ".into(),
            clear: true
        }
    );
    assert!(!exists(&dir, Part::Passphrase));
    assert!(!exists(&dir, Part::Words));
    // The letters and the draws stay accepted.
    assert_eq!(read(&dir, Part::Letters), "B,D\n");
    assert_eq!(read(&dir, Part::Draws), format!("{P}\n"));
}

#[test]
fn w14s4_root_files_layout() {
    let rows = g_rows();
    for (id, r, _fp, words, _t13) in rows.iter().take(2) {
        let dir = sitting(&format!("layout-{id}"));
        let (_, out) = run(&dir, r);
        assert!(matches!(out, RootOutcome::Made(_)), "{id}");
        // The exact contents (rows G-1 and G-2).
        let (letters, pass) = if *id == "G-1" {
            ("B,D\n", "\n")
        } else {
            ("none\n", "ab\n")
        };
        assert_eq!(read(&dir, Part::Letters), letters, "{id}");
        assert_eq!(read(&dir, Part::Draws), format!("{P}\n"), "{id}");
        assert_eq!(read(&dir, Part::Passphrase), pass, "{id}");
        assert_eq!(read(&dir, Part::Words), format!("{words}\n"), "{id}");
        // The four paths (S4-12).
        assert_eq!(
            Part::Letters.path(&dir),
            dir.join("in").join("root-1.letters")
        );
        assert_eq!(Part::Draws.path(&dir), dir.join("in").join("root-1.draws"));
        assert_eq!(
            Part::Passphrase.path(&dir),
            dir.join("in").join("root-1.passphrase")
        );
        assert_eq!(Part::Words.path(&dir), dir.join("out").join("root-1.words"));
        #[cfg(unix)]
        {
            // Each file 0600; the cores leave the directory and `in/`, `out/` at 0700.
            for part in [Part::Letters, Part::Draws, Part::Passphrase, Part::Words] {
                assert_eq!(mode_of(&part.path(&dir)), 0o600, "{id} {part:?}");
            }
            for d in [dir.clone(), dir.join("in"), dir.join("out")] {
                assert_eq!(mode_of(&d), 0o700, "{id} {}", d.display());
            }
        }
        // No CRLF anywhere.
        for part in [Part::Letters, Part::Draws, Part::Passphrase, Part::Words] {
            assert!(!read(&dir, part).contains('\r'), "{id} {part:?}");
        }
    }
    // A file written again is truncated first and keeps mode 0600 even where
    // an older file was laxer.
    let dir = sitting("layout-rewrite");
    std::fs::write(Part::Draws.path(&dir), "x".repeat(500)).expect("seed");
    set_mode(&Part::Draws.path(&dir), 0o644);
    files::write_part(&dir, Part::Draws, "short\n").expect("write");
    assert_eq!(read(&dir, Part::Draws), "short\n");
    #[cfg(unix)]
    assert_eq!(mode_of(&Part::Draws.path(&dir)), 0o600);
}

const T6: &str = "tick the letters you plan to grow from this root, or No letter";
const T7: &str = "No letter names no letter: tick it alone";

#[test]
fn w14s4_letters_rules() {
    // G-6: nothing ticked is S4-T6, and nothing is written.
    let dir = sitting("letters-G-6");
    assert_eq!(
        root::letters_next(&dir, &ticks("", false)),
        Err(Refusal {
            line: T6.into(),
            clear: false
        })
    );
    assert!(!exists(&dir, Part::Letters));
    // G-7: No letter with B is S4-T7, and nothing is written.
    assert_eq!(
        root::letters_next(&dir, &ticks("B", true)),
        Err(Refusal {
            line: T7.into(),
            clear: false
        })
    );
    assert!(!exists(&dir, Part::Letters));
    // The file and the mask.
    for (t, mask, text) in [
        (ticks("BD", false), 0x5000u16, "B,D\n"),
        (ticks("C", false), 0x2000, "C\n"),
        (ticks("BCD", false), 0x7000, "B,C,D\n"),
        (ticks("", true), 0, "none\n"),
        (ticks("P", false), 0x0001, "P\n"),
    ] {
        assert_eq!(root::letters_next(&dir, &t), Ok(mask), "{text:?}");
        assert_eq!(read(&dir, Part::Letters), text);
        assert_eq!(files::letters_mask(text), Ok(mask), "{text:?}");
        assert_eq!(files::letters_text(mask), text, "{text:?}");
    }
    // No trailing comma, whatever is ticked.
    assert!(!files::letters_text(0x5000).contains(",\n"));
}

#[test]
fn w14s4_unreadable_file_deletes() {
    let r = &g_rows()[0].1;
    let read_msg = |p: &Path| format!("could not read {}: ", p.display());
    // Leg 1: letters unreadable (a directory), the draws Next's core.
    let dir = sitting("unreadable-1");
    let (_, out) = run(&dir, r);
    assert!(matches!(out, RootOutcome::Made(_)));
    std::fs::remove_file(Part::Letters.path(&dir)).expect("rm");
    std::fs::create_dir(Part::Letters.path(&dir)).expect("dir in place");
    let got = root::draws_core(&dir, r.source).expect_err("refused");
    assert!(
        got.line.starts_with(&read_msg(&Part::Letters.path(&dir))),
        "{}",
        got.line
    );
    assert!(got.line.len() > read_msg(&Part::Letters.path(&dir)).len());
    for part in [Part::Draws, Part::Passphrase, Part::Words] {
        assert!(!exists(&dir, part), "{part:?}");
    }
    // Leg 2: draws unreadable (a directory), the passphrase Next's core.
    let dir = sitting("unreadable-2");
    let (_, out) = run(&dir, r);
    assert!(matches!(out, RootOutcome::Made(_)));
    std::fs::remove_file(Part::Draws.path(&dir)).expect("rm");
    std::fs::create_dir(Part::Draws.path(&dir)).expect("dir in place");
    let RootOutcome::Refused(got) = root::root_core(&dir, r.source, &|| true) else {
        panic!("not refused");
    };
    assert!(
        got.line.starts_with(&read_msg(&Part::Draws.path(&dir))),
        "{}",
        got.line
    );
    for part in [Part::Passphrase, Part::Words] {
        assert!(!exists(&dir, part), "{part:?}");
    }
    assert_eq!(read(&dir, Part::Letters), "B,D\n");
}

#[test]
fn w14s4_stale_core_no_write() {
    let r = &g_rows()[0].1;
    let dir = sitting("stale");
    root::letters_next(&dir, &r.letters).expect("letters");
    root::draws_next(&dir, &r.draws).expect("draws");
    root::draws_core(&dir, r.source).expect("draws core");
    root::passphrase_next(&dir, "", "").expect("passphrase");
    // Not current: asked after the words are made and before the write.
    let asked = Cell::new(0);
    let file_when_asked = Cell::new(true);
    let out = root::root_core(&dir, r.source, &|| {
        asked.set(asked.get() + 1);
        file_when_asked.set(exists(&dir, Part::Words));
        false
    });
    assert!(matches!(out, RootOutcome::Dropped));
    assert_eq!(asked.get(), 1);
    assert!(!file_when_asked.get(), "asked after the write");
    assert!(!exists(&dir, Part::Words));
    // Current: the file is written.
    let out = root::root_core(&dir, r.source, &|| true);
    assert!(matches!(out, RootOutcome::Made(_)));
    assert_eq!(read(&dir, Part::Words), format!("{G1_WORDS}\n"));
}

#[test]
fn w14s4_write_failure_drops_later() {
    let r = &g_rows()[0].1;
    let dir = sitting("write-failure");
    let (_, out) = run(&dir, r);
    assert!(matches!(out, RootOutcome::Made(_)));
    for part in [Part::Letters, Part::Draws, Part::Passphrase, Part::Words] {
        assert!(exists(&dir, part));
    }
    // The letters file is unwritable (a directory in its place).
    std::fs::remove_file(Part::Letters.path(&dir)).expect("rm");
    std::fs::create_dir(Part::Letters.path(&dir)).expect("dir in place");
    let got = root::letters_next(&dir, &r.letters).expect_err("refused");
    let want = format!("could not write {}: ", Part::Letters.path(&dir).display());
    assert!(got.line.starts_with(&want), "{}", got.line);
    assert!(got.line.len() > want.len());
    for part in [Part::Draws, Part::Passphrase, Part::Words] {
        assert!(!exists(&dir, part), "{part:?}");
    }
}

#[test]
fn w14s4_damaged_letters_file() {
    let texts: [&[u8]; 14] = [
        b"",
        b"x\n",
        b"B;D\n",
        b"A\n",
        b"B,,D\n",
        b"b,d\n",
        b"None\n",
        b"BX\n",
        b"1\n",
        b"none,B\n",
        b"B,none\n",
        b"B,D\r\n",
        b"B,D",
        b"B,D\n\n",
    ];
    // Leg 1: through the draws core, with a valid draws file (input P).
    let dir = sitting("damaged");
    for t in texts {
        std::fs::write(Part::Letters.path(&dir), t).expect("letters");
        files::write_part(&dir, Part::Draws, &format!("{P}\n")).expect("draws");
        let want = format!(
            "could not read {}: not a list of letters",
            dir.join("in").join("root-1.letters").display()
        );
        assert_eq!(
            root::draws_core(&dir, Source::Pills),
            refusal(&want, false),
            "{:?}",
            String::from_utf8_lossy(t)
        );
        assert!(
            !exists(&dir, Part::Draws),
            "{:?}",
            String::from_utf8_lossy(t)
        );
    }
    // Leg 2: `files::letters_mask` alone.
    for t in texts {
        let s = String::from_utf8_lossy(t);
        assert_eq!(files::letters_mask(&s), Err(NotLetters), "{s:?}");
    }
    assert_eq!(files::letters_mask("none\n"), Ok(0));
    for t in ["B,D\n", "D,B\n", "B,B,D\n"] {
        assert_eq!(files::letters_mask(t), Ok(0x5000), "{t:?}");
    }
    assert_eq!(files::letters_mask("P\n"), Ok(0x0001));
    for m in 0..=0x7fffu16 {
        assert_eq!(
            files::letters_mask(&files::letters_text(m)),
            Ok(m),
            "{m:#x}"
        );
    }
    assert_eq!(NotLetters.to_string(), "not a list of letters");
}
