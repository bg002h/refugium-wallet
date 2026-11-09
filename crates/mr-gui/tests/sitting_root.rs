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
    // The draws file is unwritable: S4-T25, the passphrase file and the words go, the letters file stays.
    let dir = sitting("write-failure-draws");
    let (_, out) = run(&dir, r);
    assert!(matches!(out, RootOutcome::Made(_)));
    std::fs::remove_file(Part::Draws.path(&dir)).expect("rm");
    std::fs::create_dir(Part::Draws.path(&dir)).expect("dir in place");
    let got = root::draws_next(&dir, &r.draws).expect_err("refused");
    assert!(got.line.starts_with(&format!(
        "could not write {}: ",
        Part::Draws.path(&dir).display()
    )));
    assert!(!exists(&dir, Part::Passphrase) && !exists(&dir, Part::Words));
    assert!(exists(&dir, Part::Letters));
    // The passphrase file is unwritable: the words go; the letters and draws stay.
    let dir = sitting("write-failure-pass");
    let (_, out) = run(&dir, r);
    assert!(matches!(out, RootOutcome::Made(_)));
    std::fs::remove_file(Part::Passphrase.path(&dir)).expect("rm");
    std::fs::create_dir(Part::Passphrase.path(&dir)).expect("dir in place");
    let got = root::passphrase_next(&dir, r.pass.0, r.pass.1)
        .err()
        .expect("refused");
    assert!(got.line.starts_with(&format!(
        "could not write {}: ",
        Part::Passphrase.path(&dir).display()
    )));
    assert!(!exists(&dir, Part::Words));
    assert!(exists(&dir, Part::Letters) && exists(&dir, Part::Draws));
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

// ---- B3: the start, the removal, the core wait (S4-4 The start, S4-12 Where, Removal)

use std::process::ExitCode;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use mr_gui::launcher::{Supervised, supervise_process};
use mr_gui::protocol::Record;
use mr_gui::sitting::dir::{self, CoreCount, StartError};

const T32_TAIL: &str = ": close it first";

/// Two (or more) fresh places under the target temp directory.
fn places(name: &str, n: usize) -> Vec<PathBuf> {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("w14s4-{name}"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).expect("base");
    (0..n).map(|i| base.join(format!("place{i}"))).collect()
}

fn ls(p: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(p)
        .expect("read_dir")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

/// Whether another handle on `p` is refused its lock.
fn locked_elsewhere(p: &Path) -> bool {
    let f = std::fs::File::open(p).expect("open dir");
    matches!(f.try_lock(), Err(std::fs::TryLockError::WouldBlock))
}

fn same_code(a: ExitCode, b: ExitCode) -> bool {
    format!("{a:?}") == format!("{b:?}")
}

#[test]
fn w14s4_sitting_dir_start() {
    // A fresh place: made 0700 with in/ and out/ 0700, locked.
    let p = places("dir-start-fresh", 2);
    let s = dir::start(&p).expect("start");
    assert_eq!(s.path(), p[0]);
    assert_eq!(ls(&p[0]), ["in", "out"]);
    #[cfg(unix)]
    for d in [p[0].clone(), p[0].join("in"), p[0].join("out")] {
        assert_eq!(mode_of(&d), 0o700, "{}", d.display());
    }
    assert!(locked_elsewhere(&p[0]));
    assert!(!p[1].exists(), "the second place is not made");
    drop(s);
    assert!(!locked_elsewhere(&p[0]), "the lock goes with the value");

    // A leftover holding files is removed and made again empty, 0700, locked.
    let p = places("dir-start-leftover", 2);
    std::fs::create_dir_all(p[0].join("in")).expect("leftover");
    std::fs::write(p[0].join("in").join("root-1.draws"), "old\n").expect("file");
    std::fs::write(p[0].join("stray"), "x").expect("file");
    set_mode(&p[0], 0o755);
    let s = dir::start(&p).expect("start over a leftover");
    assert_eq!(s.path(), p[0]);
    assert_eq!(ls(&p[0]), ["in", "out"]);
    assert!(ls(&p[0].join("in")).is_empty() && ls(&p[0].join("out")).is_empty());
    #[cfg(unix)]
    assert_eq!(mode_of(&p[0]), 0o700);
    assert!(locked_elsewhere(&p[0]));
    drop(s);

    // A directory locked through another open handle: S4-T32, left as it was,
    // and no next place.
    let p = places("dir-start-locked", 2);
    std::fs::create_dir_all(p[0].join("in")).expect("dir");
    std::fs::write(p[0].join("in").join("root-1.draws"), "live\n").expect("file");
    let other = std::fs::File::open(&p[0]).expect("open");
    other.lock().expect("lock");
    let Err(e) = dir::start(&p) else {
        panic!("a locked place was taken");
    };
    assert!(matches!(&e, StartError::InUse(x) if *x == p[0]), "{e:?}");
    assert_eq!(
        e.lines(),
        [format!(
            "another Sitting app is using {}{T32_TAIL}",
            p[0].display()
        )]
    );
    assert_eq!(read_to(&p[0].join("in").join("root-1.draws")), "live\n");
    assert!(!p[1].exists());
    drop(other);

    // A symlink at the first place falls to the second; the link and its
    // target are left as they were.
    let p = places("dir-start-symlink", 2);
    let target = p[0].with_file_name("target");
    std::fs::create_dir_all(&target).expect("target");
    std::fs::write(target.join("keep"), "k").expect("file");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&target, &p[0]).expect("symlink");
        let s = dir::start(&p).expect("second place");
        assert_eq!(s.path(), p[1]);
        assert!(
            std::fs::symlink_metadata(&p[0])
                .expect("link")
                .file_type()
                .is_symlink()
        );
        assert_eq!(ls(&target), ["keep"]);
        drop(s);
    }

    // Both places failing: S4-T31 once per place, each place left as it was.
    let p = places("dir-start-both-fail", 2);
    std::fs::write(&p[0], "a file").expect("file");
    std::fs::write(&p[1], "another file").expect("file");
    let Err(e) = dir::start(&p) else {
        panic!("a file was taken as a place");
    };
    let lines = e.lines();
    assert_eq!(lines.len(), 2, "{lines:?}");
    for (line, place) in lines.iter().zip(&p) {
        let want = format!("could not make {}: ", place.display());
        assert!(line.starts_with(&want), "{line}");
        assert!(line.len() > want.len(), "{line}");
    }
    assert_eq!(read_to(&p[0]), "a file");
    assert_eq!(read_to(&p[1]), "another file");

    // The places in order (S4-12 **Where**): `/run/refugium-sitting`, then
    // `$XDG_RUNTIME_DIR/refugium-sitting` only when that is absolute.
    let run = PathBuf::from("/run/refugium-sitting");
    assert_eq!(dir::default_places(None), std::slice::from_ref(&run));
    assert_eq!(
        dir::default_places(Some(std::ffi::OsStr::new("relative/dir"))),
        std::slice::from_ref(&run)
    );
    assert_eq!(
        dir::default_places(Some(std::ffi::OsStr::new("/run/user/1000"))),
        [run, PathBuf::from("/run/user/1000/refugium-sitting")]
    );
}

fn read_to(p: &Path) -> String {
    std::fs::read_to_string(p).expect("read")
}

#[test]
fn w14s4_sitting_dir_dev_inode() {
    // Leg 1: a fresh place; the hook runs after the lock and replaces the
    // path (the locked directory is renamed away, a new directory made).
    let p = places("dir-inode-fresh", 2);
    let first = p[0].clone();
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut hook = |place: &Path| {
        seen.push(place.to_path_buf());
        if place == first {
            std::fs::rename(place, place.with_extension("moved")).expect("rename away");
            std::fs::create_dir(place).expect("replace");
            std::fs::write(place.join("theirs"), "t").expect("file");
        }
    };
    let s = dir::start_with(&p, &mut hook).expect("the next place");
    assert_eq!(s.path(), p[1]);
    // The replacing directory is left as it is.
    assert_eq!(ls(&p[0]), ["theirs"]);
    assert!(p[0].with_extension("moved").exists());
    drop(s);
    assert_eq!(
        seen, p,
        "the hook ran after each lock, once per place tried"
    );

    // Leg 2: a leftover; the hook after step 1's lock replaces the path.
    let p = places("dir-inode-leftover", 2);
    std::fs::create_dir_all(p[0].join("in")).expect("leftover");
    let first = p[0].clone();
    let mut calls = 0;
    let mut hook = |place: &Path| {
        calls += 1;
        if calls == 1 && place == first {
            std::fs::rename(place, place.with_extension("moved")).expect("rename away");
            std::fs::create_dir(place).expect("replace");
            std::fs::write(place.join("theirs"), "t").expect("file");
        }
    };
    let s = dir::start_with(&p, &mut hook).expect("the next place");
    assert_eq!(s.path(), p[1]);
    assert_eq!(
        ls(&p[0]),
        ["theirs"],
        "the replacing directory is not removed"
    );
}

#[test]
fn w14s4_removal_on_return() {
    for code in [ExitCode::SUCCESS, ExitCode::from(3)] {
        let p = places("removal", 3);
        // The first place fails (a file), the second is chosen, the third is
        // never touched.
        std::fs::write(&p[0], "not a dir").expect("file");
        let chosen = Arc::new(Mutex::new(None::<PathBuf>));
        let c2 = chosen.clone();
        let got = mr_gui::sitting::run_with(&p, move |start| {
            let s = start.as_ref().expect("a place");
            *c2.lock().expect("lock") = Some(s.path().to_path_buf());
            std::fs::write(s.path().join("in").join("root-1.draws"), "d\n").expect("file");
            code
        });
        assert!(same_code(got, code), "the body's code is returned");
        assert_eq!(
            chosen.lock().expect("lock").as_deref(),
            Some(p[1].as_path())
        );
        assert!(!p[1].exists(), "the chosen directory is removed");
        assert_eq!(
            read_to(&p[0]),
            "not a dir",
            "a place it did not choose is left"
        );
        assert!(!p[2].exists());
    }
    // A directory it did not choose (another app's) is left whole.
    let p = places("removal-not-chosen", 1);
    std::fs::create_dir_all(p[0].join("in")).expect("dir");
    std::fs::write(p[0].join("in").join("root-1.draws"), "live\n").expect("file");
    let other = std::fs::File::open(&p[0]).expect("open");
    other.lock().expect("lock");
    let got = mr_gui::sitting::run_with(&p, |start| {
        assert!(matches!(start, Err(StartError::InUse(_))));
        ExitCode::from(3)
    });
    assert!(same_code(got, ExitCode::from(3)));
    assert_eq!(read_to(&p[0].join("in").join("root-1.draws")), "live\n");
    drop(other);
}

/// The fake child of the launcher row: it records the calls it gets.
struct Fake(Arc<Mutex<Vec<&'static str>>>);

impl Supervised for Fake {
    fn pid(&self) -> u32 {
        1
    }
    fn poll_exit(&mut self) -> std::io::Result<Option<bool>> {
        Ok(None)
    }
    fn wait_exit(&mut self) -> std::io::Result<bool> {
        self.0.lock().expect("log").push("wait_exit");
        Ok(true)
    }
    fn kill_now(&mut self) {
        self.0.lock().expect("log").push("kill_now");
    }
}

#[test]
fn w14s4_launcher_waits_killed_child() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut child = Fake(log.clone());
    let (tx, rx) = mpsc::channel::<Record>();
    let end = supervise_process(&mut child, &rx, Duration::from_millis(1)).expect("ended");
    drop(tx);
    assert!(matches!(
        end,
        mr_gui::launcher::ChildEnd::BeforeFrame {
            timed_out: true,
            ..
        }
    ));
    // Killed, then waited for, before `supervise_process` returned.
    assert_eq!(*log.lock().expect("log"), ["kill_now", "wait_exit"]);
}

#[test]
fn w14s4_core_wait_on_exit() {
    let p = places("core-wait", 1);
    std::fs::create_dir_all(&p[0]).expect("dir");
    let cores = CoreCount::new();
    let (release, hold) = mpsc::channel::<()>();
    let (running_tx, running) = mpsc::channel::<()>();
    cores
        .spawn(
            move || {
                running_tx.send(()).expect("running");
                hold.recv().expect("released");
            },
            |()| {},
        )
        .expect("spawn");
    running.recv().expect("the core runs");
    // The exit is requested on another thread: it must not remove yet.
    let (c2, path) = (cores.clone(), p[0].clone());
    let (requested_tx, requested) = mpsc::channel::<()>();
    let remover = std::thread::spawn(move || {
        requested_tx.send(()).expect("requested");
        dir::remove_when_idle(&c2, &path)
    });
    requested.recv().expect("requested");
    std::thread::sleep(Duration::from_millis(300));
    assert!(p[0].exists(), "removed while a core was running");
    release.send(()).expect("release");
    remover.join().expect("join").expect("removed");
    assert!(!p[0].exists(), "not removed after the core returned");
    // A panicking core still lowers the count.
    let cores = CoreCount::new();
    cores
        .spawn(|| panic!("a core panics"), |()| {})
        .expect("spawn");
    cores.wait_idle();
    // The Sitting's own count is the one its removal waits on (S4-12 **Removal**).
    let p = places("core-wait-sitting", 1);
    let sitting = dir::start(&p).expect("start");
    let (release, hold) = mpsc::channel::<()>();
    let (running_tx, running) = mpsc::channel::<()>();
    sitting
        .cores()
        .spawn(
            move || {
                running_tx.send(()).expect("running");
                hold.recv().expect("released");
            },
            |()| {},
        )
        .expect("spawn");
    running.recv().expect("the core runs");
    let (c2, path) = (sitting.cores().clone(), p[0].clone());
    let remover = std::thread::spawn(move || dir::remove_when_idle(&c2, &path));
    std::thread::sleep(Duration::from_millis(300));
    let kept = p[0].exists();
    release.send(()).expect("release");
    remover.join().expect("join").expect("removed");
    assert!(kept, "removed while a core of the Sitting's count ran");
    assert!(!p[0].exists());
}
