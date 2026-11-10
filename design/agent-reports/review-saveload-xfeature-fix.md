**⚠ Important: I-F1 (Appendix B does not file Brian's Q1/Q2 rulings); fix text below, gate-checked.**

# Review: save/load xfeature FIX (I-1/I-2), architect Appendices A+B

Reviewer: Opus 5.5, effort medium. Target: architect-saveload-xfeature.md at a0a0a9f, applied on 238a24d.
Scratch: detached worktree /scratch/cache/review-saveload-xfeature-fix/wt; CARGO_TARGET_DIR /scratch/cache/review-saveload-xfeature-fix/target.

## Working notes (appended as found)

- Appendix A/B extracted from report lines 178-534 / 540-1112 are byte-identical to architect xa.diff / xb.diff; both `git apply` cleanly in sequence on 238a24d.
- RED (A on 238a24d), view command as printed in the architect report: rc 100, `5 tests run: 0 passed, 5 failed, 207 skipped`; each panic message is the architect's (lines 3910, 3311 with "File exists (os error 17)", 1215, 3896, create_round 6498), i.e. each fails for its stated reason.
- Holder-path writes outside saveload (own grep of fs::write|File::create(|OpenOptions::new|fs::copy|fs::rename over mr-gui/src, refugium-view/src, refugium-node/src): create/mod.rs:4050, :4139, send/mod.rs:760 (all three now behind T29), screenshot.rs:74 (N-1), create/run.rs:91 (create_new in temp_dir: never over a file), scan_record.rs / remembered.rs (app-data, own names). The architect's list is complete.
- std 1.92.0 checked from source (library/std/src/sys/fs/unix.rs:1376): `try_lock` is `flock(LOCK_EX|LOCK_NB)` on linux/apple/BSD, per open file description, so the probe's own handle conflicts with this window's handle and dropping it does not release that lock. library/std/src/sys/path/windows.rs `get_long_path`: absolute paths under 248 units go to Win32 as is, others through GetFullPathNameW first; both strip a final trailing dot/space, so the Windows-only gui names `work.dat.` and `WORK.DAT` reach the same file and (trimmed) the same lock.
- RED gui command as printed: rc 100, `2 tests run: 0 passed, 2 failed, 13 skipped`; panics save_load_behaviour.rs:808 "...work.dat: the Replace question was asked for an open save file" and send_behaviour.rs:322 "the open save file was not refused" (the stated reasons).
- GREEN (A then B): `cargo nextest run --locked -j 8 --no-fail-fast -p refugium-view -p mr-gui` rc 0, `864 tests run: 864 passed (1 slow), 16 skipped`. Gate `FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh static`: rc 0 at RED (`62 entries dispositioned`) and at GREEN (`66 entries dispositioned, 12 closing lines`; `ERRATA: 23 errata`; spec gate 0 failures).
- fmt `cargo fmt --all --check` rc 0; `cargo clippy --locked -p refugium-view -p mr-gui --all-targets -- -D warnings` rc 0 (linux). Windows clippy/tests not run (no mingw); reasoned below.

## Findings

### I-F1 Appendix B does not file Brian's two 2026-11-09 rulings on the architect's Q1 and Q2 (fold gap)

Where: Appendix B, design/FOLLOWUPS.md hunk (B.diff lines 277-350) and PLAN `## Dispositions` hunk (B.diff 486-491);
design/FOLLOWUPS.md:4237 (saveload-whole-diff-r2s1-n1, unchanged by A or B).

Failure: the brief's settled rulings say hard links / 8.3 short-name aliases are out of scope for v0 "file with
saveload-whole-diff-r2s1-n1", and the export-onto-`.tmp` Replace race is "Minor (FOLLOWUPS)". The architect report
predates both rulings (it lists them as open Q1/Q2, report:75-91), so its appendices carry neither: r2s1-n1 still
says "nothing is lost" (now false for the export alias, which writes over the open file), and no entry names the
Q2 race. A Haiku folder applying A then B verbatim lands GREEN with two ruled residual data-loss paths untracked;
the folder has to choose whether and how to file them (an implementer-must-choose gap). The gate cannot see it.

RED row (run on the A+B tree): `grep -c 'saveload-xfeature-q2\|WORKDA~1' design/FOLLOWUPS.md` -> `0`.

Fix (add to Appendix B; run: gate static rc 0, `FOLLOWUPS: 67 entries dispositioned, 12 closing lines`, and the
grep above -> `2`; the entry without its DISP line fails the gate with `deferred-minor with no disposition:
saveload-xfeature-q2`, so both lines are needed). Applied by /scratch/cache/review-saveload-xfeature-fix/fixcheck/apply_fix.py:

1. design/FOLLOWUPS.md, saveload-whole-diff-r2s1-n1, append to its Owed line:
   ` Also (Brian 2026-11-09, out of scope for v0): an export with Replace to a hard link or a Windows 8.3 short name (`WORKDA~1.DAT`) of an open save file has another `.lock` name, so SL-6 "Exports and the open file" does not refuse it and the export writes over the open file (design/agent-reports/architect-saveload-xfeature.md Q1).`
2. design/FOLLOWUPS.md, new entry before `## s6-no-card-line-executor-kit`:
   ```
   ## saveload-xfeature-q2

   - Tier: save/load v0 (cross-feature fix, Minor; Brian 2026-11-09)
   - Status: deferred-minor
   - Owning phase: save/load v0 build, after P1
   - Source: design/agent-reports/architect-saveload-xfeature.md (Q2); design/agent-reports/review-saveload-xfeature-fix.md
   - Owed: an export to `<open save file>.tmp` asks Replace only while a save of that file runs (its `.tmp` exists); Replace then truncates the save's `.tmp` while the save's handle keeps writing, and the rename can put a damaged save file in place. Conditions: the `.tmp` name typed; Save pressed during a save; Replace pressed during a later save; Close before another save shows T20. Fix direction: `is_open_save_file` also probes the name with one trailing `.tmp` removed.
   ```
3. design/PLAN_gui_save_load_v0.md, after `DISP saveload-xfeature-n1 ...`:
   `DISP saveload-xfeature-q2 park after v0 (an export's Replace onto a save's in-flight .tmp; FOLLOWUPS saveload-xfeature-q2)`

## Case table: T29 (`file::is_open_save_file`, file.rs:283-290 on the GREEN tree)

Code: `let Ok(file) = ops.resolve(path) else { return false; };` (284-286); `let lock = lock_path(&file);` (287);
`matches!(ops.is_regular_file(&lock), Ok(true)) && matches!(ops.lock(&lock), Err(LockError::Held))` (288-289).
`resolve` (file.rs:71-76) canonicalizes only a final-component symlink and errs when nothing is at `path`.
Callers: create_round.rs:723 (`ctl.save.export_refused`, window ops) and balance_round.rs:370 (`StdOps`), each before
`model.save`/`save_kit`/`send.save`, on Save and on Replace (create_round.rs:497/503, balance_round.rs:264/270 both call `save`).

| Export target | Outcome | Why (line) | Tested |
|---|---|---|---|
| open file, plain path | T29, nothing written | 288 regular, 289 Held (this window's DiskLock is another open file description) | gui row, send row |
| `home/../home/work.dat` | T29 | 287 path kept; OS opens the same lock inode | gui row |
| final-component symlink to it | T29 | 284 canonicalize, then as plain | gui row (unix) |
| symlinked folder in the middle | T29 | same lock inode through the OS | no (reasoned) |
| other case, case-insensitive FS (Windows, macOS) | T29 | same lock file | gui row (windows only) |
| other case, Linux | not refused; Replace writes the other file (correct: another file) | 288 false (no `WORK.DAT.lock`) | no |
| another window's open file | T29 | flock / LockFileEx conflict across handles | gui row (held File), send row |
| no file open anywhere | unchanged | 288 false, or 289 Ok -> guard dropped at once | gui tail, send second half, existing export tests |
| file open, `.lock` deleted by the holder under the running window | NOT refused; Replace writes over the open file | 288 false (unlinked lock) | no; see Q-A |
| lock stale | cannot occur (OS releases a lock with its handle, SL-2 "The lock"); a present free lock -> not refused, correct | 289 Ok | yes |
| open file moved away, export to its old path | not refused (285, nothing there); no Replace; the window's next save gives T20, its work is in memory and the moved file | 285 | no |
| `<open>.lock` | not refused; Replace: Unix writes text into the lock file, the flock stays (the export's card lives in a never-deleted file); Windows: write error (locked range) | 287 gives `work.dat.lock.lock` | no |
| `<open>.tmp`, no save running | not refused, written; next save T17b, file kept (I-1) | 287 gives `work.dat.tmp.lock` | xf_card row |
| `<open>.tmp` during a save | Q2 race (ruled Minor; unfiled, see I-F1 above) | | no |
| Linux `w.dat.` while `w.dat` open | T29 (untrue, another file); fails closed | with_suffix 272 trims | architect noted |
| Windows `w.dat.` / `w.dat ` | T29 | Win32 and with_suffix both trim | gui row (windows) |
| hard link / 8.3 short name | not refused (ruled out of scope) | other lock name | no |
| Windows `work.dat::$DATA` | NOT refused; Replace writes over the open file | lock `work.dat::$DATA.lock` is not a valid stream name, 288 Err | no; see Q-B |

## Open questions for Brian (scope; not graded C/I, each is the I-2 loss and so cannot be Minor by the letter)

- **Q-A `.lock` deleted under a running window.** SL-2 "The lock" says Refugium never deletes it, but the holder
  can (Unix unlink keeps the flock on the orphan inode; Windows: std opens with FILE_SHARE_DELETE, so the delete
  goes through). Then file.rs:288 is false, the export to the open file asks Replace and writes over it; a Close
  with no due save loses the work. The same act already defeats T11 (pre-existing). Conditions: the holder
  deletes Refugium's `.lock` while the file is open; exports to the open file's name; presses Replace; closes with
  no due save. Recommend: same class as the outside-Refugium aliases (Brian: out of scope for v0); add one clause
  to the r2s1-n1 sentence of I-F1 above ("or after the holder deleted the open file's `.lock`").
- **Q-B NTFS stream syntax `work.dat::$DATA`.** Microsoft's File Streams page (MicrosoftDocs/win32
  desktop-src/FileIO/file-streams.md:34, fetched raw): "To fully specify the default data stream, use
  "filename::$DATA" ... This is the equivalent of "filename"." The probe builds `work.dat::$DATA.lock` (not the
  open file's lock; no such object), so file.rs:288 is false, `path.exists()` is true, Replace writes over the
  open save file. Reasoned only (no Windows host here). Conditions: Windows; that name typed; Replace; Close with
  no due save. Recommend: an alias typed inside Refugium but of the 8.3 kind; file with the alias sentence
  ("a Windows 8.3 short name or stream name (`WORKDA~1.DAT`, `work.dat::$DATA`)"), or, if Brian wants it closed,
  the export refuses a Windows final name holding `:` (a colon there always names a stream).

## Advice lens

- **T17b** "Not saved: something is in the way at <path>. Move or rename it, then save again." `<path>` is
  `tmp_path` of the open (resolved) file (model.rs `in_the_way`), the true entry. Followed literally for each
  entry that reaches it: a crash leftover (kept, the holder now owns a copy, possibly newer than the file); a card
  text exported there (kept); a save file `w.dat.tmp` open in another window (moved: that window's next save gives
  T20 "Save again to save your work in a new file", its work is in memory and in the moved file; nothing lost);
  a folder or symbolic link (moved as is). "Save again" then succeeds (slp1_tmp_in_the_way_t17_names_it). No case
  where moving or renaming the entry loses data, except renaming it onto the open file's own name, a
  file-manager overwrite the holder confirms. A `.tmp` the holder cannot move (folder owned by another user)
  leaves T17b unfollowable; the work stays in the window and the close question counts it unsaved (fails closed).
  When the folder refuses the create (EACCES) and an entry is also there, T17b shows instead of T17: following it
  then gives T17 next; fails closed.
- **T29** "This is the open save file. Choose another name." Every other name is safe except `<open>.tmp`
  during a save (Q2, ruled Minor) and the aliases above; `<open>.tmp` with no save running leads to T17b (above),
  safe. T29 is untrue (fails closed) for Linux `w.dat.` vs `w.dat`, a foreign program's held `<name>.lock`,
  and app-data `scan-records` during a scan (M-4); no case where it leads to a write.

## Check 4: false refusal and probe side effects

- False refusals (all fail closed, nothing written): Linux trailing-dot twins (architect noted); a path whose
  `<name>.lock` another program holds with flock/LockFileEx; `scan-records` during a scan (M-4).
- Side effects: no `.lock` is made (288 checks first; only a delete between 288 and 289 lets `StdOps::lock`'s
  `create(true)` make an empty one); a free lock is held for the duration of one call, so an Open or first save of
  that file in another window at that instant gets T11 / `LockHeld` (fails closed, timing only); Restore's
  scan-record writer waits for its lock (scan_record.rs:418-424, `take_lock` polls), so a probe of it costs a
  wait, not a write. The probe never steals a held lock (try_lock is non-blocking; flock is per open file
  description, std 1.92.0 unix.rs:1376). Both promises are untested: see M-1.

## Minor

- **M-1 Probe promises untested (two surviving mutants).** file.rs:288-289. Mutant 1 (drop the
  `is_regular_file` guard: a `.lock` made beside every existing export target) and mutant 2 (keep a free lock:
  `Ok(g) => { std::mem::forget(g); false }`, so a closed save file the holder exported over stays locked until
  mr-gui exits: untrue T11 on Open, untrue T29 on a second export) each pass the full view+gui suite (run:
  `864 tests run: 864 passed` for each). Fails closed (no write, no loss); conditions: a later regression; export
  over an existing file. Fix (run: GREEN pass; m1 fails at :846 "the export made a lock file"; m2 at :839 "the
  export kept the closed file's lock"; fmt rc 0): in slp1_gui_export_refuses_open_file, after
  `assert!(b.get_save_ask_replace(), "a closed save file is not open");` add
  ```rust
      // The probe left the free lock free, and made no lock file beside a plain file.
      let probe = std::fs::File::open(home.join("other.dat.lock")).unwrap();
      assert!(
          probe.try_lock().is_ok(),
          "the export kept the closed file's lock"
      );
      drop(probe);
      let plain = home.join("notes.txt");
      std::fs::write(&plain, b"notes").unwrap();
      b.set_save_path(plain.display().to_string().into());
      b.invoke_save();
      assert!(b.get_save_ask_replace(), "a plain file asks Replace");
      assert!(
          !home.join("notes.txt.lock").exists(),
          "the export made a lock file"
      );
  ```
  and the plan row's text (PLAN slp1_gui_export_refuses_open_file) gains, after "not T15 or T16 (SL-E23)", "; the probe leaves a free lock free and makes no `.lock` beside a plain file" (run: gate static rc 0).
  (Script: /scratch/cache/review-saveload-xfeature-fix/mutkill.sh.) The existing `work.dat..lock` assertion
  cannot fail on Linux (no `work.dat.` name there) nor on Windows (288 guards it).
- **M-2 Plan row text stale.** design/PLAN_gui_save_load_v0.md:636 (GREEN) still reads "Each of the 22 texts T1
  to T21 (with T6b)"; the test now pins 24 (counted). Fix: "Each of the 24 texts T1 to T21 (with T6b), T17b and
  T29 in `texts` equals" (run: gate static rc 0 with it).

## Nit

- N-1 save_file.rs (A, slp1_tmp_left_over_refused comment) "the save fails with T17 naming it": T17b.
- N-2 The RED commit renames `slp1_tmp_left_over_replaced` to `..._refused` in the test while the plan index and
  FILTER P1a keep the old name until GREEN; `plan-saveload-gate.sh build` at RED would count a missing name (not
  run; the RED commit's stated gate is `static`, which passes).
- N-3 `with_suffix` trims only UTF-8 names (`to_str()`); a non-UTF-8 Windows name with a trailing dot keeps the
  M-2 split. Unreachable through a Slint text field.

## Check 5: errata and bookkeeping

SL-E22/SL-E23 (spec cites pass the spec gate at SL_BASE_REV), SL-2 "Writing", SL-6 "Exports and the open file",
SL-7 "In the way", SL-16/17/18/19, the plan rows/FILTER/CHANGE/ERRATA/CLOSE/DISP, the coverage TSV and FOLLOWUPS
i1/i2 agree with the code: `write_tmp(.., false)` for create and save, `true` only in last.rs; T17b for both
`TmpInTheWay` arms; T29 before the Replace question on Save and Replace in all three exports; trimming in
`with_suffix` on every OS. Gaps: I-F1 (rulings unfiled) and M-2 (row count).

## Verdict

A then B, applied verbatim, close I-1 and I-2 in code: RED rows fail for the stated reasons on 238a24d and pass
after; 864/864; no new data-loss path is introduced by the fix itself (residual alias paths are Q1-ruled or put to
Brian as Q-A/Q-B). The fold must also carry the I-F1 filing text above. Not run: Windows clippy/tests (the
`#[cfg(windows)] names.extend` line and the Windows outcomes in the case table are reasoned, owed to the Windows
CI job), the mutation gate. Not a re-review: no counts come from a previous fix commit.

C / I / M / N: 0 / 1 / 2 / 3
