**⚠ 4 Important (tests that pass while the behaviour is broken: spec wording unpinned, draft round-trip self-compared, create-time Exists race untested, gate red proof stale)**

# Whole-diff review saveload s2 (Sonnet, medium): tests-can-fail

Target 8b9cf7c9 (archived by `git archive` into /scratch/cache/whole-diff-saveload/s2/src; the shared worktree was not touched).
Baseline: `cargo nextest run --locked -p refugium-view` 578 passed, 1 skipped (kdf bench ignored).
(a) Every P1 test name in the coverage TSV (sl1_*, slp1_*) resolves to a `fn` (script check, no MISSING).
(c) Create-input table, see below.

## Findings

### I-1 Holder-visible texts T2-T10, T12, T14-T20 are not pinned to the spec's words by any test
Tests assert `texts::T6` etc. against the same constant (e.g. save_file.rs `sl1_existing_name_refused`: `assert_eq!(d.message(), Some(texts::T6))`),
so a wording change in `crates/refugium-view/src/saveload/texts.rs` fails nothing. Only T1, T11, T13, T21 have a literal in a test.
Planted fault (scratch, reverted): T6 "...open it, or choose another name" -> "...choose another name" (drops the instruction to open the file),
T6B -> "That name is taken.", run `cargo nextest run --locked --no-fail-fast -p refugium-view --test save_file`:
`Summary 73 tests run: 73 passed`. (mr-gui tests use the same constants, `has_label(&app, texts::T..)`.) I checked all 22 constants against the spec by script
(all present verbatim in SPEC_gui_save_load_v0.md today), so no wording is wrong now; the gap is that nothing keeps it so. The mutation gate cannot close it (brief), and the plan
leaves SL-19 to a one-off wording review.
Fix: add to crates/refugium-view/tests/save_file.rs the test in /scratch/cache/whole-diff-saveload/s2/fix-texts-test.rs
(`slp1_texts_match_spec`: a `[(texts::Tn, "<spec words>"); 22]` table, assert_eq per row), and its coverage row (SL-4..SL-7 texts) in
PLAN_gui_save_load_v0-coverage.tsv. RED row as run: with texts.rs T6 set to "That file exists: open it, or choose another name." (an added period),
`cargo nextest run --locked -p refugium-view --test save_file slp1_texts_match_spec` -> `FAIL ... left: "That file exists: open it, or choose another name."
right: "That file exists: open it, or choose another name"` / `1 test run: 0 passed, 1 failed`; unmodified: `1 passed`.

### I-2 The draft round trip compares the draft with itself; a lost field passes (draft.rs:124, 143, 200 and "wait")
`roundtrip()` (save_file.rs:1796) asserts `loaded.to_draft() == draft`, and `slp1_draft_roundtrip` asserts `rec.data == m.to_draft()`: both sides go through the
same writer, so a field written as a constant reads back as that constant and the bytes match. Nothing reads a name back through an accessor
(`person_name`, `refuge_name`, `name` are never called on a loaded model in save_file.rs).
Planted (scratch, each reverted), run `cargo nextest run --locked --no-fail-fast -p refugium-view --test save_file` (74 tests):
- create/draft.rs:143 `"name": name` -> `"name": ""` (person names): 74 passed.
- create/draft.rs:200 same (refuge name): 74 passed.
- create/draft.rs:124 same (row name): only `slp1_autosave_due_rules` fails, by accident (it compares drafts across a rename), not a round-trip test.
- create/draft.rs path_value `"wait": wait` -> `"wait": ""`: 74 passed (the holder's waiting period silently reset on reopen).
Holder effect: reopening a saved setup shows blank people/refuge names and a reset wait, with the file claiming "Autosave is on".
Fix: add to save_file.rs the test in /scratch/cache/whole-diff-saveload/s2/fix-names-test.rs (`slp1_draft_names_survive`: loads `bmo_full()` and `owner_heir()`
through `roundtrip` and asserts the accessor values "Alice","Bob","Eve","Deep vault","Ann","Ben"); extend the same pattern (assert accessor values on the loaded
model, not the re-encoded bytes) to every other input group, see the try.out results below for which groups the current test misses.
RED rows as run (test added, writer fault in draft.rs, `cargo nextest run --locked --no-fail-fast -p refugium-view --test save_file slp1_draft_names_survive`):
line 124 -> `left: ["", ""] right: ["Ann", "Ben"]`; line 143 -> `left: ["", "", ""] right: ["Alice", "Bob", "Eve"]`; line 200 -> FAIL (refuge assertion);
unmodified -> `1 test run: 1 passed`.

### I-3 CreateError::Exists at the last check before the rename (file.rs:384) has no test
Planted: file.rs:384 `return Err(CreateError::Exists);` -> `let _ = 0;` (the file is then renamed over): 74 passed. The first check (file.rs:326) is masked by the second,
so replacing it (fault `Ok(_) => {}` at :326) also passes everything, which is fine (the end result is the same). But SL-2 "Creating"/SL-4 step 4 and plan SL-E18
promise "checks again that no file exists ... one does: T6, the lock released, nothing written": the race where another process creates the file during the 1 s key
derivation is the whole reason for the second check, and no test drives it. `sl1_existing_name_refused` only reaches the dialog's pre-check (model.rs:248), and
`slp1_create_stat_error_fails_closed` covers the error arm, not `Ok(_)`.
Fix: add a test with a `FileOps` wrapper whose `len` returns NotFound for the first call on the path (the :326 check) and the real answer afterwards, over an existing file;
call `OpenFile::create(..)` and assert `Err(CreateError::Exists)`, the existing file's bytes unchanged, `!tmp_path(&path).exists()` and `lock_is_free(&path)`.
(Not run in full here; the RED is the planted fault above, which the existing suite does not detect.)

I-2 addendum (more planted writer faults in create/draft.rs, `--test save_file`, 74 tests, each reverted; script /scratch/cache/whole-diff-saveload/s2/try.sh, output try.out):
passed unnoticed (74/74): `"keys_after"` -> 0, `"nb"` -> "", `"numbers"` -> [0,0,0,0] (rows), `"classic"` -> false (the vault is set classic in `bmo_full`), `"wait"` -> "";
caught: `"decay"` (slp1_draft_every_word_loads, slp1_draft_roundtrip), `"sibling"`, `"step"`. So the pattern is general: only fields that a test happens to branch on are guarded.
Fix scope: the same accessor-level assertions for keys_after, nb, numbers, classic and wait (the loaded `bmo_full()` must show the values set in the fixture; `Field::Wait` "300",
`Field::NotBefore` "500000", `set_path_keys(multi, 2)`, `set_refuge_classic(vault, true)`), one assert each, RED = the planted fault above.

### I-4 plan-saveload-gate.sh `static` (and so `green`) fails at head: the "removed closing line" red proof can no longer fail
Run in a history-bearing clone (`git clone` of the target at 8b9cf7c9; `git archive` copies lack SL_BASE_REV history and fail 27 cites, ignore that):
`FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh static` -> part 1 `RESULT: 0 failure(s)`, part 2 ok, part 3
`FAIL red proof: removed closing line did not fail as expected (rc=1)`, `RESULT: 1 failure(s)`, exit 1.
Cause: scripts/plan-saveload-gate.sh:62 takes the first `CLOSE` line (`saveload-spec-ui-pointer`, now `closed`); plan-saveload-check.py:310 only demands a CLOSE line for
`owed-to-build` entries, so deleting that line no longer fails. `green` (line 174) runs `part_static`, so it cannot go green, and the proof as written is a gate that cannot fail.
(The settled `green-group P1d` run does not include part 3.)
Fix (line 62, replace `c=$(grep -m1 '^CLOSE ' "$PLAN" | cut -d' ' -f2)` with the owed-to-build lookup):
`c=$(awk -v FU="$FOLLOWUPS_FILE" 'BEGIN{while((getline l<FU)>0){if(l~/^## saveload-/){n=substr(l,4)}else if(l~/^- Status: owed-to-build/&&n!=""){o[n]=1}}} /^CLOSE /&&($2 in o){print $2; exit}' "$PLAN")`
Run as printed in the clone: `... static` -> `ok   red proof: removed closing line fails (has no CLOSE line)`, `RESULT: 0 failure(s)`, rc=0.
Caveat: it needs one owed-to-build entry with a CLOSE line; after P7 closes them all, the proof needs a different witness (a scratch FOLLOWUPS copy with one entry set to owed-to-build).

## Faults planted per file (all reverted; baseline 578/578 or 74/74 save_file)
| file | fault | result |
| saveload/format.rs | aad drops the `part` byte | caught: slp1_seal_aad_binds_place |
| saveload/file.rs | :326 first Exists check -> `Ok(_) => {}` | passes, equivalent (masked by :384 check, same end state) |
| saveload/file.rs | :384 second Exists check removed | PASSES all tests: I-3 |
| saveload/model.rs | `is_reserved` check -> `if false` | caught: sl1_reserved_name_refused, slp1_save_dialog_check_order |
| saveload/texts.rs | T6, T6B reworded | PASSES all tests: I-1 |
| create/draft.rs | names, wait, keys_after, nb, numbers, classic | PASSES: I-2 |
| saveload/mod.rs | re-exports only, nothing to plant | n/a |

## (c) Create-input table (spec's save, load, open inputs)
| input | save | open | test |
| missing | n/a | T10 | slp1_open_missing_or_unreadable (OpenError::Missing), mr-gui T10 label not checked here |
| empty (0 bytes), truncated, wrong size | n/a | T13 | slp1_open_size_check_first (0,1,31,32,4194335,4194337, 8 GiB; no read), sl1_wrong_password (1000-byte cut) |
| wrong version | n/a | n/a | the file has no visible version (SL-2); a random file in sl1_wrong_password covers "not written by this format" |
| wrong password | n/a | T13, retry x5 | sl1_wrong_password |
| existing file | T6 | n/a | sl1_existing_name_refused (dialog pre-check; the create-time check is I-3) |
| reserved name | T6b | n/a | sl1_reserved_name_refused (.tmp/.lock/case/`..`/symlinked folder) |
| trailing separator / empty | T4, button off | T9 | slp1_trailing_separator_names_no_file, slp1_save_dialog_gating, slp1_open_dialog_gating |
| symlink as the path itself (to a file, dangling, or to the lock) | none | none | NO ROW (spec names symlinks only for the app-data folder comparison; see Minor M-2) |
| no create draft in file | n/a | T14 | slp1_t14_no_create_draft |
| unreadable (permission) | T17/T18/T19 | T18 | slp1_open_stat_failure_is_t18, slp1_t18_read_failed, slp1_t19_lock_failed |

## Minors / Nits
- M-1 save_file.rs:781 `Body::parse(&body_with_l(1_048_364, &[])).is_err()` asserts no error kind (BodyError::LengthTooLarge); use `assert_eq!(.., Err(BodyError::LengthTooLarge))` (needs PartialEq/matches!).
- M-2 No test for a symlink at the save/open path itself (dangling link at the save path: `ops.len` follows links and says NotFound, so create proceeds and the rename replaces the link, not a target; fails safe, undocumented).
- M-3 I did not run the mr-gui suite or xvfb jobs (settled gate: 925 passed); the mr-gui tests use the same `texts::T*` constants (see I-1), so they cannot catch wording either.
- M-4 `OpenFile::open` computes the derived-slot trial into `_derived_slot` and ignores it (by design, constant work); no test would notice if the trial were dropped except slp1 wrap-trial counter tests, which do cover it (seam::wrap_trials). Nothing to do.

C / I / M / N = 0 / 4 / 4 / 0
