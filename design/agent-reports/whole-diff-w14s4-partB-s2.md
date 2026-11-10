**⚠ 3 Important (test gaps, fixes with observed RED included)**

# whole-diff w14s4 Part B, slice 2 (Sonnet, medium): tests-can-fail

Head 59ec464f. Own worktrees `/scratch/cache/whole-diff-w14s4-partB/s2/wt` and `wt2` (detached at head), own target dirs.
Harness `/scratch/cache/whole-diff-w14s4-partB/s2/h/mut.py` (scratch edit, run one test with
`cargo nextest run --locked -p mr-gui --features sitting -E 'test(=<row>)' -j 4`, revert); results in `h/results.tsv`, `h/results2.tsv`.
Baseline at head: `cargo nextest run --locked -p mr-gui --features sitting -j 8`: 293 passed, 0 failed (mr-gui package only).
`scripts/sitting-feature-check.sh` ok; `--self-test` ok (prints "cargo tree failed (exit 101)" for the deliberate bad package, as designed).

## Method and coverage

54 scratch mutants of the real code (`crates/mr-gui/src/sitting/{files,root,dir,screen}.rs`, `launcher.rs`), each run first
against the one row that names the behaviour, survivors re-run against all of `sitting_root`, `sitting_screen`, `sitting_build`
(25 tests), then reverted (`git status` clean in both scratch worktrees). Table: `/scratch/cache/whole-diff-w14s4-partB/s2/h/results.tsv`,
`results2.tsv`, `resultsall.tsv`, `resultsall2.tsv`, `resultsall.first`. Killed by the named row: files 0600 chmod, truncate, delete_from `>=`,
letters bit order, final-LF rule, B..P range, draws LF, RootDrawsNotMixed/RootPublished clear (both halves), still_current,
unreadable-file delete target, mismatch clear, letters write failure, T13 filter, passphrase LF strip, CRLF words, wrong passphrase in fingerprint,
words count 24, dev/inode (inode half), 0700 `out/`, leftover removal, InUse, T32 text, remove_when_idle without wait, launcher `wait_exit`,
generation guard (draws done), clear-draws, clear-pass, T15/T16 note, invalidate Letters/Draws deletes, result off, picked-source kept, close-asks (source, confirm), `none`-box toggle, words numbering, plate line.
Not run: `w14s4_slint_paste_space` and `w14s4_online_binary_lacks_sitting_texts`'s named mutant (both green at head; the online row's printed command passes).

## Findings

### I1 (Important): TRACE row `w14s4_write_failure_drops_later` covers 1 of the 4 write sites; the spec rule is for every Next
`design/SPEC_w14s4_root.md` S4-12 **Write failure** (l.409-413): a Next whose file cannot be written drops every part below and deletes the files they wrote.
`crates/mr-gui/tests/sitting_root.rs` `w14s4_write_failure_drops_later` (l.449-468) makes only `in/root-1.letters` unwritable. Mutants that survive the whole 25-test suite (as printed:
`cargo nextest run --locked -p mr-gui --features sitting -E 'binary(sitting_root) + binary(sitting_screen) + binary(sitting_build)'` with the edit in place):
- `root.rs` `draws_next` `delete_from(dir, Part::Passphrase)` -> `Part::Words`: SURVIVES (the draws failure no longer deletes the passphrase file).
- `root.rs` `passphrase_next` write-failure `delete_from(dir, Part::Words)` -> `Part::Draws`: SURVIVES (deletes the accepted draws file and leaves the words).
- `root.rs` `root_core` words-write failure `delete_from(dir, Part::Words)` removed: SURVIVES (see M3: not testable by the directory-in-place trick).
Fix (RED seen): append to `w14s4_write_failure_drops_later`, before its closing `}` (full diff `/scratch/cache/whole-diff-w14s4-partB/s2/h/fix-root.diff`):
```rust
    // The draws file is unwritable: S4-T25, the passphrase file and the words go, the letters file stays.
    let dir = sitting("write-failure-draws");
    let (_, out) = run(&dir, r);
    assert!(matches!(out, RootOutcome::Made(_)));
    std::fs::remove_file(Part::Draws.path(&dir)).expect("rm");
    std::fs::create_dir(Part::Draws.path(&dir)).expect("dir in place");
    let got = root::draws_next(&dir, &r.draws).expect_err("refused");
    assert!(got.line.starts_with(&format!("could not write {}: ", Part::Draws.path(&dir).display())));
    assert!(!exists(&dir, Part::Passphrase) && !exists(&dir, Part::Words));
    assert!(exists(&dir, Part::Letters));
    // The passphrase file is unwritable: the words go; the letters and draws stay.
    let dir = sitting("write-failure-pass");
    let (_, out) = run(&dir, r);
    assert!(matches!(out, RootOutcome::Made(_)));
    std::fs::remove_file(Part::Passphrase.path(&dir)).expect("rm");
    std::fs::create_dir(Part::Passphrase.path(&dir)).expect("dir in place");
    let got = root::passphrase_next(&dir, r.pass.0, r.pass.1).err().expect("refused");
    assert!(got.line.starts_with(&format!("could not write {}: ", Part::Passphrase.path(&dir).display())));
    assert!(!exists(&dir, Part::Words));
    assert!(exists(&dir, Part::Letters) && exists(&dir, Part::Draws));
```
Observed: both mutants (`draws_wfail`, `pass_wfail`) now FAIL at `sitting_root w14s4_write_failure_drops_later` (resultsall.tsv); unmutated head passes (2 passed).

### I2 (Important): S4-11 "a late core's result is dropped" is untested for the root core's refusal, and an edit of a passphrase field is not tested to delete the words file
`crates/mr-gui/src/sitting/screen.rs:429-433` (done closure of `passphrase_next`: `if current.load(..) != at { return; }`) replaced by `if false`: SURVIVES all 25 tests.
Failure reachable by a user: root core blocked, holder ticks a letter (`invalidate` deletes the draws file), core returns `Refused` (S4-T27), the stale line is set under the passphrase part after `invalidate` cleared it, and shows again when the part reappears. `w14s4_s3_change_drops_results`'s "change-late-root" leg only edits a passphrase field, where `still_current` already yields `Dropped`, so the guard is never what saves it.
Also `screen.rs` `invalidate` `Edited::Passphrase` arm: removing `files::delete_from(&s.dir, Part::Words)` SURVIVES (the result vanishes from the screen, `out/root-1.words` stays).
Fix (RED seen; diff `h/fix-screen.diff`): append to `w14s4_s3_change_drops_results` before its closing `}`:
```rust

    // An edit of a passphrase field after the result deletes the words file (S4-11).
    let e = env("change-pass-deletes-words");
    to_result(&e, &["B", "D"], "");
    assert!(exists(&e.dir, "out/root-1.words"));
    type_into(&e.w, pass_label(0), "x");
    assert!(!exists(&e.dir, "out/root-1.words"));
    assert!(exists(&e.dir, "in/root-1.draws"));

    // A root core still running when the letters change refuses (its files went):
    // that stale refusal is dropped, not shown under the passphrase part.
    let e = env_with("change-late-root-refused", holding(&hold));
    to_draws(&e, &["B", "D"], PILLS, P);
    type_into(&e.w, pass_label(0), "ab");
    type_into(&e.w, pass_label(1), "ab");
    hold.store(true, Ordering::SeqCst);
    press_id(&e.w, "passphrase-next");
    press(&e.w, "C");
    hold.store(false, Ordering::SeqCst);
    settle(&e.w);
    assert_eq!(bridge(&e.w).get_pass_refusal().as_str(), "");
```
Observed: `scr_gen2` (guard -> `if false`) and `scr_inv_pass` now FAIL at `sitting_screen w14s4_s3_change_drops_results`; head passes.

### I3 (Important): `w14s4_close_asks` never ticks the "No letter" box alone
SPEC S4-12 **Closing asks first**: "a ticked box". `screen.rs` close handler `|| s.borrow().ticks.none` removed: SURVIVES (a window with only the none box ticked closes without asking, losing the holder's choice). Kinds list has `box` (B) but not the none box.
Fix (RED seen): in `kinds`, change `[Kind; 7]` to `[Kind; 8]` and add after the `("box", ..)` line:
`        ("none-box", |e| press(&e.w, texts::T4)),`
Observed: `scr_close_none` now FAILS at `sitting_screen w14s4_close_asks`.

### M1 (Minor): the 5 timeout mutants hide a gap a bounded test catches
`CoreGuard::drop` (count never lowered) and `CoreCount::wait_idle` (`while *n > 0` -> `>= 0`) hang `w14s4_core_wait_on_exit` (unbounded `remover.join()` / `cores.wait_idle()`); with no nextest `slow-timeout`/`terminate-after` and no `timeout-minutes` in `.github/workflows/ci.yml`, a regression stalls CI for the runner default (6 h) rather than failing. It fails closed, hence Minor, but it is "detected" only by a wall clock. Fix (RED seen, diff in `h/fix-root.diff`): add before the row
```rust
fn within_10s<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || { let _ = tx.send(f()); });
    rx.recv_timeout(Duration::from_secs(10)).expect("hung: the running-core count was not lowered")
}
```
and wrap the three waits: `within_10s(move || remover.join().expect("join").expect("removed"));` (twice) and `within_10s(move || cores.wait_idle());`. Observed with `*lock_count(lock) -= 1;` removed, and with `>` -> `>=`: `FAIL [10.3s] w14s4_core_wait_on_exit ... hung: the running-core count was not lowered`; head passes. Other timeout mutants of the same two functions (`wait_idle -> ()`) already fail on the assert at once.

### M2 (Minor): mismatch (S4-R9) deletion of a stale passphrase file and words has no test
`root.rs` `passphrase_next` mismatch arm `delete_from(dir, Part::Passphrase)` -> `Part::Words`: SURVIVES. The G-14 rows start from no passphrase file, so `!exists` is vacuous. Spec says only "no file is written" (S4-9), so the delete is hardening whose doc comment (root.rs, `passphrase_next`) promises it. Fix (RED seen): in `w14s4_root_core_refusals`, after the G-14 `assert!(!exists(&dir, Part::Words));` add
```rust
    let dir2 = sitting("refusals-G-14-stale");
    let (_, out) = run(&dir2, &g_rows()[0].1);
    assert!(matches!(out, RootOutcome::Made(_)));
    assert!(exists(&dir2, Part::Passphrase) && exists(&dir2, Part::Words));
    root::passphrase_next(&dir2, "ab", "ac").err().expect("refused");
    assert!(!exists(&dir2, Part::Passphrase) && !exists(&dir2, Part::Words));
    assert!(exists(&dir2, Part::Letters) && exists(&dir2, Part::Draws));
```
Observed: `pass_mismatch_del` FAILS at `w14s4_root_core_refusals`; head passes.

### M3 (Minor): words-write-failure delete is untestable as written
`root_core`'s `files::delete_from(dir, Part::Words)` on a words write failure cannot be observed with a directory in place (`remove_file` on a directory fails silently), nor a read-only `out/` (delete also fails). Equivalent for any test the suite can build without a full disk. Keep it as defence in depth; no fix owed. Not a gate.

### N1: equivalent / redundant survivors (one line each)
- `files.rs` `options.mode(0o600)` -> `0o644`: SURVIVES; `set_permissions(0o600)` right after open tightens it (a umask-window only).
- `dir.rs` `private_dir` `mode(0o700)` -> `0o755`: SURVIVES; the `set_permissions` that follows makes it equivalent (the test sees only the final mode). Same pair as the first.
- `dir.rs` `same_dir` drop the `dev` half: SURVIVES; needs two filesystems, unreachable in a unit test (`dev_inode` kills the inode half).
- `dir.rs:` `try_place` non-dir guard -> `if false`: SURVIVES; `remove_dir_all` on a file or the dev/inode check then fails the place with another reason text; outcome identical.
- `files.rs` `letters_mask` `body.contains('\n')` removed: SURVIVES; the per-item `[B..P]` check already rejects `D\n`. Redundant.
- `screen.rs` `draws_next`/`passphrase_next` busy-guard -> `Some(())`: SURVIVES; the Slint `enabled` property is the real guard and is asserted (`id_enabled`).
- `screen.rs` `on_words_back` clearing of `word_items`/`words_error` removed: SURVIVES. Secret-handling (words leave memory on Back): follow-up only, never C/I.

### Grade of the mutation-gate record
130 caught + 5 timeouts + 1 equivalent + 5 hardened: consistent with what I found. The 1 equivalent (`try_place` `NotFound -> true`, dir.rs) reads correct. The gate's blind spots, shown by I1-I3: it mutates operators and bodies but not the *argument* of `delete_from` (`Part::Words` vs `Part::Draws`) or the removal of a call that sits inside an already-failing path, so deletion legs survive where the test never makes the precondition file exist.

### Commands run as printed
`scripts/sitting-feature-check.sh`: "ok (the online graph has no mr-gui sitting feature)", exit 0. `--self-test`: "ok" (prints "cargo tree failed (exit 101)" for the deliberate bad package). B1 online row `cargo nextest run --locked -p mr-gui --test sitting_build -E 'test(=w14s4_online_binary_lacks_sitting_texts)' -j 8`: 1 passed. Full mr-gui nextest at head with `--features sitting`: 293 passed. Fix tests also pass on head (sitting_root 2 rows, sitting_screen 2 rows). A fix build must also update any inventory/hash file that pins these test bodies (lessons: FIX gate), and the row's Asserts cell in S4-17 if it enumerates legs.

Counts of C/I/M/N origin: this is a first review of the PR head; the previous round's fix commit (hardening, harden-w14s4-partB-survivors) added the `close_asks` text-field kinds and `core_wait_on_exit` legs; none of I1-I3/M1-M3 came from that commit's changes (all are gaps it did not reach). Author model/effort of that commit is not recorded in the report I read.

0 C / 3 I / 3 M / 7 N
