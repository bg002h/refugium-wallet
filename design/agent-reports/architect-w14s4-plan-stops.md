architect w14s4-plan-stops: 6 answered; 0 prior rulings changed
**⚠ One Important, closed by the edits below: the plan gate's rustdoc ratchet can report a false PASS. `doc_count` runs mr-gui without `--features sitting`, so the stage's new modules are never documented, and `ratchet` treats a non-number as a pass (`[ "" -gt 2 ]` is false); with the feature at base, cargo's one "does not contain this feature" error counts 1 <= 2 and passes (E20-E24).**

Sources: rw plan/w14s4-root db041a9 (design/PLAN_w14s4.md, PLAN_w14s4-coverage.tsv,
scripts/plan-w14s4-check.py, scripts/plan-w14s4-gate.sh, design/FOLLOWUPS.md, author report);
spec design/SPEC_w14s4_root.md (closed, r3); architect-w14s4-spec-stops.md; review-w14s4-spec-r2.md
M-2, M-3; i-slint-core 1.18.1 and i-slint-backend-testing 1.18.1 in ~/.cargo/registry (no vendor
dir in rw); mr 08b6ccb7 (crates/mr-codec/Cargo.toml, tests/all.rs); mr origin/master FOLLOWUPS
`plan-gate-cargo-doc-warnings` (L7373). Brian unreachable: these are rulings, he gets an FYI.

## Measured

- PE-1, run in the mr checkout (cargo 1.85 per its toolchain, target dir /scratch/cache/arch-w14s4-mr):
  `cargo nextest run --locked -p mr-codec --test w14s4_root_texts` exits 101 ("Available test
  targets: codec_tests"); `--test codec_tests -E 'test(~fi_chain_abandon_art_full_mask_base_inclusive)'`
  runs `fi2_root::fi_chain_abandon_art_full_mask_base_inclusive`, 1 passed, exit 0 (so `~name` matches
  the module-prefixed name); `-E 'test(~w14s4_app_root_texts_public)'` with no such test: "error: no
  tests to run", exit 4. mr 08b6ccb7 `crates/mr-codec/Cargo.toml`: `autotests = false`, one
  `[[test]] name = "codec_tests" path = "tests/all.rs"`.
- Slint 1.18.1 (`i-slint-core-1.18.1/items/text.rs`): `insert` L1943; L1962-L1963
  `if text_to_insert.contains('\n') && self.single_line() { inserted_text = text_to_insert.replace('\n', " ")`;
  `paste` L2100 -> `paste_clipboard` -> `self.insert(&text, ...)` L2116; the Paste shortcut L1097
  (not read-only); IME commit also goes through `insert` (L1205). `widgets/common/lineedit-base.slint:156`
  sets `single-line: true`. Only '\n' is replaced: a '\r' is kept. The testing backend has a clipboard
  (`i-slint-backend-testing-1.18.1/testing_backend.rs` L238-L246).
- rw rustdoc at the plan worktree (base code): `cargo doc --no-deps -p mr-gui` with `-D warnings`:
  2 errors (`crates/mr-gui/src/restore_round.rs:10` unresolved link `round_timers::ElapsedRedraw`;
  `crates/mr-gui/src/diagnostics.rs:53` `line` both a function and a macro), exit 101. With
  `--features sitting`: one line, `error: the package 'mr-gui' does not contain this feature: sitting`.
- mr origin/master: all four older gates run `run doc cargo doc --locked --workspace --no-deps
  --document-private-items --all-features` without RUSTDOCFLAGS (w14s3 L137, gift-excision L105,
  fixed-excision L172, w14s2-s2 L134); `run` executes `"$@"`. mr FOLLOWUPS names the owner
  "W-14 stage 4 (next mr phase; fix before its plan gate runs)".

## Rulings

**P1 (unreadable file): deleted.** The Next that ran the core deletes its own file and every later one
(draws Next: draws, passphrase, words; passphrase Next: passphrase, words); files above stay; S4-T27's
form, fields kept. Why: S4-7 already deletes `in/root-1.draws` "On any refusal" and S4-12's write-failure
rule deletes the later files "so that a half-written file never feeds a later core"; a file the core
cannot read feeds nothing, the kept fields make the next Next rewrite it at zero holder steps, and no
passphrase is left on the RAM disk for nothing. It stays a plan ruling (FOLLOWUPS r2-m2 says "The stage 4
plan states both"); the spec stays closed. The plan's row is tightened: its legs now start with all four
files present (otherwise "do not exist afterwards" passes trivially) and leg 2 runs at the passphrase Next
(E1, E5, E10).

**P2 (race loser): (a) fall through, the spec as written.** Why: both apps then hold their own locked
directory, so no core can read the other's draws (r2 M-3: "no data risk once I-1 is fixed"); the holder
closes one window either way, and (b) is a spec change for a double click within milliseconds (E1, E5).

**P3 (Slint paste): the claim holds in Slint 1.18.1; fallback ruled now.** Why: L1962-L1963 above. The row
must exercise `insert` (clipboard plus the Paste shortcut; setting `text` directly bypasses it), so E11
says how. If it still fails, the screen does the same replacement itself as the field is edited, so the
field holds what the core gets and S4-8's sentence stays true with no spec change; the build never STOPs
on it. The coverage map had the paste row on S4-7's multi-line draws field and not on S4-8's single-line
sentence; moved (E16, E17). Open (not decided, filed `w14s4-p3-pasted-cr`, E18): a pasted CR is kept.

**(a) rw rustdoc ratchet: accept, amended.** Why: rw CI has no doc job and fixing refugium-view's 66 is out
of stage; a no-rise ratchet with a red proof is sound for crates the stage does not edit. Amended because
it could not fail where it matters: mr-gui is documented with `--features sitting`, rustdoc not running is
a FAIL ("none"), and mr-gui's base is 0 (B1 fixes the two doc links), so a swapped error cannot hide in the
crate this stage edits. A second red proof plants "none" (E3, E9, E14, E19-E24).

**(b) mr's four older gates: owned by this stage's Part A (A3), own commit.** Why: mr FOLLOWUPS already
names W-14 stage 4 as owner and Part A is that mr PR; the fix is one word per script, proved by running
each script's doc line on a planted `<n>` (E2, E4, E7, E15, E18).

**PE-1: a correct erratum, extended.** The command fix is right (measured above). As printed, S4-3's RED
state "with the new test file only" is also wrong under `codec_tests`: an unlisted file is not compiled,
so the run ends "no tests to run" (exit 4), not E0432. A second `EDIT PE-1` line fixes it; plan A1 already
adds the `#[path]` line. Also B6 said it applies PE-1, B0 too; B6 now defers to B0 (E8, E12, E13). Exact
post-B0 spec text: S4-3 L146-L147 "RED row (NOT RUN by the gate; the build runs it): at 08b6ccb7 with the
new test file and its `#[path]` line in `tests/all.rs` only," / "`cargo nextest run --locked -p mr-codec
--test codec_tests -E 'test(~w14s4_app_root_texts_public)'` fails to compile with"; S4-22 L1311 "cargo
nextest run --locked -p mr-codec --test codec_tests -E 'test(~w14s4_app_root_texts_public)'".

## Verification (Appendix A applied as a scratch change, then `git checkout --`; worktree clean after)

- applier: E1..E24 each "applied" (each old text once).
- `MR=$(which mr) bash scripts/plan-w14s4-gate.sh static` (mr 0.1.0-alpha.1 (08b6ccb7)), exit 0:
  `PASS plan checks: plan check: 27 rows, 7 FILTER, 98 spec units, 98 coverage lines, 32 follow-ups, 0 failure(s)`,
  `PASS spec gate`, `PASS spec gate --self-test`, nine checker red proofs PASS, `PASS red proof doc-ratchet`,
  `PASS red proof doc-ratchet-none`, `RESULT PASS (static)` (14 PASS lines).
  Without `MR` set the gate prints `FAIL MR is not set` and `RESULT FAIL (static)`: set MR.
- `bash scripts/w14s4-spec-gate.sh design/SPEC_w14s4_root.md`: `w14s4-spec-gate: 195 passed, 0 failed`;
  `--self-test`: `w14s4-spec-gate self-test: all 15 plants fail the gate`.
- B0 simulated (both EDIT lines applied to a spec copy): checker `--want-post-edits` 0 failures; plain
  checker on it `FAIL spec edit PE-1 before B0: old x0, new x1`; `--want-post-edits` on the unedited spec
  `old x2, new x0` and `old x1, new x0`; spec gate on the edited copy `195 passed, 0 failed`.
- `build` mode on base code: `PASS doc ratchet refugium-view: 66 errors, base 66`,
  `FAIL doc ratchet mr-gui: rustdoc did not document it (none)` (correct: no `sitting` feature yet; the old
  gate passed it), `PASS doc ratchet refugium-node: 2 errors, base 2`, `RESULT FAIL (build)` (plus the
  author's expected pin, FILTER and texts.rs FAILs).

## Fold

Needed: one fold commit applying E1-E24 (Appendix A, `python3 -I apply.py <worktree> edits.txt`), then
`MR=<mr at 08b6ccb7> bash scripts/plan-w14s4-gate.sh static` (expect `RESULT PASS (static)`, 32
follow-ups, both doc-ratchet red proofs), outputs in the commit message. The gate script changes; the
coordinator's catalog row for `plan-w14s4-gate.sh` needs no usage change.

## Open

- `w14s4-p3-pasted-cr`: refuse, convert or keep a pasted CR in a passphrase (product point, filed, not
  decided). Not Brian's-alone items: none.

## Essential files

- design/PLAN_w14s4.md:24-38, 48-53, 105-110, 120-146, 223-256, 258-285, 320-336, 365-370, 401-439
- design/PLAN_w14s4-coverage.tsv:48, 54
- scripts/plan-w14s4-gate.sh:1-46, 76-96, 128-135
- scripts/plan-w14s4-check.py:239-249
- design/SPEC_w14s4_root.md:136-150, 249-312, 360-426, 1286-1322
- design/FOLLOWUPS.md:4380-4442
- ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/i-slint-core-1.18.1/items/text.rs:1943-1975, 2097-2117

## Appendix A: exact edits (old between `<<<` and `>>>`, new after `>>>`; files relative to the worktree; copy between the ~~~~ fences verbatim, it is the applier's input `edits.txt`)

~~~~
@@@ E1 design/PLAN_w14s4.md (STOPs P1-P3 become rulings, L24-L37)
<<<
## STOP and report (do not choose) when

- **P1 (r2-m2, ruled by this plan pending confirmation).** S4-7 and S4-8 do not say whether
  `in/root-1.draws` and `in/root-1.passphrase` are deleted when the root core cannot read a file. The plan
  writes the recommended answer: deleted, as on any refusal (S4-7's refusal rule), and the part's Next
  shows S4-T27's form. If the coordinator rules the other way, rows `w14s4_unreadable_file_deletes` and the
  matching leg of `w14s4_root_core_refusals` change; nothing else does.
- **P2 (r2-m3).** In a double-launch race the loser may fail its first place only because another live app
  holds it. The plan keeps the spec as written: a failure in step 2 (a lock another app took first
  included) fails the place and the start goes on to the next place; only a lock found held in step 1
  shows S4-T32. If the coordinator wants S4-T32 for the race too, that is a spec change.
- **P3 (r3-m3).** If the paste test `w14s4_slint_paste_space` shows Slint 1.18.1 does NOT turn a pasted
  line break into a space in a single-line field, stop: the core would have to refuse or strip an LF in
  the passphrase, which the spec does not say.
>>>
## Architect rulings (design/agent-reports/architect-w14s4-plan-stops.md)

These bind as the spec does.

- **P1 (r2-m2): deleted.** When the root core cannot read a file, the Next that ran it deletes its own
  file and every later one, as on any refusal: the draws Next deletes `in/root-1.draws`,
  `in/root-1.passphrase` and `out/root-1.words`; the passphrase Next deletes `in/root-1.passphrase` and
  `out/root-1.words`. Files above it stay. The part shows S4-T27's form for the file and keeps its fields.
- **P2 (r2-m3): fall through (the spec as written).** A failure in step 2, a lock another app took first
  included, fails the place and the start goes on to the next place; only a lock found held in step 1
  shows S4-T32.
- **P3 (r3-m3): the paste row is expected to pass; its fallback is ruled.** Slint 1.18.1's text input
  replaces each LF with a space when it inserts text into a single-line field (i-slint-core 1.18.1
  `items/text.rs` L1962-L1963, reached from `paste` at L2100-L2116). If `w14s4_slint_paste_space` fails
  anyway, the build does not stop: the screen replaces each LF in a passphrase field's text with a space
  as the field is edited and sets the field's text to the result, so the field holds what the core gets;
  the row must then pass, and the B4 GREEN commit message says which of the two held. A CR is not
  replaced (Slint keeps it; FOLLOWUPS `w14s4-p3-pasted-cr`).

## STOP and report (do not choose) when

@@@ E2 design/PLAN_w14s4.md (phase table, A3 row, L50)
<<<
| A3 | mr | byte-identity, docs, FOLLOWUPS: rerun the spec gate with `MR_BUILD_REV`; TRACE row; API inventory line; S4-E5 and `w14s4-note-errata` entries in mr FOLLOWUPS | gate rows A-1 to A-7, A-H pass; `grep` of `app/root.rs` shows no file function |
>>>
| A3 | mr | byte-identity, docs, FOLLOWUPS: rerun the spec gate with `MR_BUILD_REV`; TRACE row; API inventory line; S4-E5 and `w14s4-note-errata` entries in mr FOLLOWUPS; the four older plan gates' doc step gets `-D warnings` (closes mr `plan-gate-cargo-doc-warnings`) | gate rows A-1 to A-7, A-H pass; `grep` of `app/root.rs` shows no file function; each older gate's doc line fails on a planted `<n>` |
@@@ E3 design/PLAN_w14s4.md (the rustdoc ratchet, L107-L110)
<<<
- The rustdoc ratchet: rw's `cargo doc --no-deps` with `-D warnings` already fails at base (measured at
  `a7fbb7e`: refugium-view 66 errors, mr-gui 2, refugium-node 2; filed as `w14s4-rw-doc-baseline`). The
  gate holds those counts as `DOC_BASE_*` and fails when any crate's count is higher; the new
  `sitting` modules add zero. The doc gate for mr's Part A is plain `-D warnings` and must be clean.
>>>
- The rustdoc ratchet: rw's `cargo doc --no-deps` with `-D warnings` already fails at base (measured at
  `a7fbb7e`: refugium-view 66 errors, mr-gui 2, refugium-node 2; filed as `w14s4-rw-doc-baseline`). The
  gate holds the counts as `DOC_BASE_*` and fails when any crate's count is higher, or when rustdoc did
  not document the crate (a cargo error such as an unknown feature). mr-gui, the crate this stage edits,
  is documented with `--features sitting` and its base is 0: B1 fixes its two base errors. The doc gate
  for mr's Part A is plain `-D warnings` and must be clean.
@@@ E4 design/PLAN_w14s4.md (DISP bi-10, L125)
<<<
DISP w14s4-bi-10 closed this plan's gate commit (all four mr scripts are owed their own fix; see the report)
>>>
DISP w14s4-bi-10 closed this plan's gate commit (the four older mr gates are fixed in A3)
@@@ E5 design/PLAN_w14s4.md (DISP r2-m2, r2-m3, L139-L140)
<<<
DISP w14s4-r2-m2-unreadable-file-delete applied B2 row `w14s4_unreadable_file_deletes` (P1: deleted)
DISP w14s4-r2-m3-race-loser-text applied STOP P2 (spec kept; fall through)
>>>
DISP w14s4-r2-m2-unreadable-file-delete applied B2 row `w14s4_unreadable_file_deletes` (ruling P1: deleted)
DISP w14s4-r2-m3-race-loser-text applied ruling P2 (spec kept; fall through)
@@@ E6 design/PLAN_w14s4.md (DISP r3-m3, rw-doc-baseline; new p3-pasted-cr, L145-L146)
<<<
DISP w14s4-r3-m3-slint-paste applied B4 row `w14s4_slint_paste_space` (STOP P3 if it fails)
DISP w14s4-rw-doc-baseline parked a docs-cleanup stage: the gate ratchets the counts (refugium-view 66, mr-gui 2, refugium-node 2) and the new modules add none
>>>
DISP w14s4-r3-m3-slint-paste applied B4 row `w14s4_slint_paste_space` (ruling P3: its fallback if it fails)
DISP w14s4-rw-doc-baseline parked a docs-cleanup stage: the gate ratchets refugium-view 66 and refugium-node 2; mr-gui is fixed in B1 (base 0, documented with `--features sitting`)
DISP w14s4-p3-pasted-cr parked next spec fold (a product point: a pasted CR stays in a passphrase field)
@@@ E7 design/PLAN_w14s4.md (A3 section, L246-L248)
<<<
  S4-E5 in `design/FOLLOWUPS.md`, and `w14s4-note-errata`. No `mr` flag or printed text changes, so the
  toolkit manual has no edit; the `manual-mr` job is run to show it.
>>>
  S4-E5 in `design/FOLLOWUPS.md`, and `w14s4-note-errata`. No `mr` flag or printed text changes, so the
  toolkit manual has no edit; the `manual-mr` job is run to show it.
- The older plan gates (mr FOLLOWUPS `plan-gate-cargo-doc-warnings`, closed here, in its own commit):
  in `scripts/plan-w14s3-gate.sh`, `plan-gift-excision-gate.sh`, `plan-fixed-excision-gate.sh` and
  `plan-w14s2-s2-gate.sh` the line `run doc cargo doc --locked ...` becomes `run doc env
  RUSTDOCFLAGS="-D warnings" cargo doc --locked ...` (the rest unchanged). Proof, in the commit message:
  for each script, `eval "$(grep -m1 '^ *run doc ' <script> | sed 's/^ *run doc //')"` in the Part A
  worktree fails with a planted `<n>` in a doc comment of `crates/mr-codec/src/app/root.rs` and passes
  after the plant is reverted.
@@@ E8 design/PLAN_w14s4.md (B0, PE-1, L256)
<<<
- PE-1 is applied here to the spec (S4-3 and S4-22): the RED command becomes the `codec_tests` form.
>>>
- PE-1 is applied here to the spec (S4-3 and S4-22): the RED command becomes the `codec_tests` form, and
  S4-3's RED state names the `tests/all.rs` line (without it the file is not compiled and nothing fails).
@@@ E9 design/PLAN_w14s4.md (B1, mr-gui's base doc errors)
<<<
  ["sitting"]` and passing on the real graph (the commit message pastes both); the catalog row is the
  coordinator's.
>>>
  ["sitting"]` and passing on the real graph (the commit message pastes both); the catalog row is the
  coordinator's.
- B1's first commit fixes mr-gui's two base rustdoc errors (doc comments only: the unresolved link to
  `round_timers::ElapsedRedraw` at `crates/mr-gui/src/restore_round.rs:10` and the ambiguous link to
  `line` at `crates/mr-gui/src/diagnostics.rs:53`); from then on the gate's mr-gui ratchet is 0 with
  `--features sitting`.
@@@ E10 design/PLAN_w14s4.md (B2 row w14s4_unreadable_file_deletes, L281-L285)
<<<
- `w14s4_unreadable_file_deletes` (P1). `in/root-1.letters` replaced by a directory (the read fails for any
  uid): the letters core returns S4-T27's form for that file and `in/root-1.draws`, `in/root-1.passphrase`
  and `out/root-1.words` do not exist afterwards; then the same with `in/root-1.draws` unreadable: its form
  is shown, `in/root-1.passphrase` and `out/root-1.words` are deleted. RED: not implemented. Catches: a
  core that leaves the later files.
>>>
- `w14s4_unreadable_file_deletes` (ruling P1). Leg 1: all four files present from an accepted run, then
  `in/root-1.letters` replaced by a directory (the read fails for any uid) and the draws Next's core run:
  its result is S4-T27's form for that path, and `in/root-1.draws`, `in/root-1.passphrase` and
  `out/root-1.words` do not exist afterwards. Leg 2: all four files present again, then `in/root-1.draws`
  replaced by a directory and the passphrase Next's core run: S4-T27's form for that path,
  `in/root-1.passphrase` and `out/root-1.words` do not exist, and `in/root-1.letters` is unchanged. RED:
  not implemented. Catches: a core that leaves the later files; a core that deletes `in/root-1.letters`.
@@@ E11 design/PLAN_w14s4.md (B4 row w14s4_slint_paste_space, L325-L326)
<<<
- `w14s4_slint_paste_space` (r3-m3). Sets a passphrase field's text through the testing backend's paste
  path with `a` LF `b` and expects `a b`. If it fails, STOP P3.
>>>
- `w14s4_slint_paste_space` (r3-m3). Puts `a` LF `b` on the testing backend's clipboard, focuses the first
  passphrase field and sends the paste shortcut (setting the `text` property directly skips Slint's
  insert and proves nothing); expects the field's text `a b`. If it fails, ruling P3's fallback applies.
@@@ E12 design/PLAN_w14s4.md (B6, L335)
<<<
- B6 applies S4-E7 and S4-E8 and the PE-1 text, and sets each FOLLOWUPS closing status below. B7: the
>>>
- B6 applies S4-E7 and S4-E8 (PE-1 is applied in B0), and sets each FOLLOWUPS closing status below. B7: the
@@@ E13 design/PLAN_w14s4.md (PE-1 EDIT lines, L369)
<<<
EDIT PE-1 :: cargo nextest run --locked -p mr-codec --test w14s4_root_texts :: cargo nextest run --locked -p mr-codec --test codec_tests -E 'test(~w14s4_app_root_texts_public)'
>>>
EDIT PE-1 :: cargo nextest run --locked -p mr-codec --test w14s4_root_texts :: cargo nextest run --locked -p mr-codec --test codec_tests -E 'test(~w14s4_app_root_texts_public)'
EDIT PE-1 :: at 08b6ccb7 with the new test file only, :: at 08b6ccb7 with the new test file and its `#[path]` line in `tests/all.rs` only,
@@@ E14 design/PLAN_w14s4.md (Gates parts 3 and 4, L418-L423)
<<<
   1 with its failure line; the doc ratchet with a planted count one above the base fails.
4. Build state: each FILTER's `cargo nextest list` count equals its name count (and a name removed gives a
   mismatch, shown); the `texts.rs` consts equal the spec's `gui` blocks; `cargo doc --no-deps` with
   `RUSTDOCFLAGS="-D warnings"` per crate: no crate's error count exceeds `DOC_BASE_*`, and mr's is zero.
>>>
   1 with its failure line; the doc ratchet with a planted count one above the base fails, and so does
   one for a crate rustdoc never documented.
4. Build state: each FILTER's `cargo nextest list` count equals its name count (and a name removed gives a
   mismatch, shown); the `texts.rs` consts equal the spec's `gui` blocks; `cargo doc --no-deps` with
   `RUSTDOCFLAGS="-D warnings"` per crate (mr-gui with `--features sitting`): rustdoc documented the crate
   and its error count does not exceed `DOC_BASE_*` (mr-gui 0), and mr's is zero.
@@@ E15 design/PLAN_w14s4.md (Does not cover, L438-L439)
<<<
build's commit messages carry them); that the four older mr plan gates carry `-D warnings` (their own
fix, filed); rw's pre-existing rustdoc errors beyond the ratchet; the toolkit manual (no change).
>>>
build's commit messages carry them); that the four older mr plan gates carry `-D warnings` (A3 fixes
them; its commit message shows the proof); rw's pre-existing rustdoc errors beyond the ratchet; the
toolkit manual (no change).
@@@ E16 design/PLAN_w14s4-coverage.tsv (S4-7 draws field: the paste row tests the passphrase field, not this one)
<<<
w14s4_s3_draws_field_unguarded,w14s4_slint_paste_space
>>>
w14s4_s3_draws_field_unguarded
@@@ E17 design/PLAN_w14s4-coverage.tsv (S4-8 single-line fields: the paste row)
<<<
w14s4_s3_passphrase_mismatch,w14s4_s3_order_on_screen
>>>
w14s4_s3_passphrase_mismatch,w14s4_s3_order_on_screen,w14s4_slint_paste_space
@@@ E18 design/FOLLOWUPS.md (rw-doc-baseline Owed; new entry p3-pasted-cr)
<<<
- Owed: rw's `cargo doc --no-deps` with `RUSTDOCFLAGS="-D warnings"` fails at base: refugium-view 66 errors, mr-gui 2, refugium-node 2. The stage-4 plan gate ratchets the counts (no crate may rise); the cleanup itself is owed to a later stage. mr's four older plan gates (plan-w14s3-gate.sh, plan-gift-excision-gate.sh, plan-fixed-excision-gate.sh, plan-w14s2-s2-gate.sh) still lack the `-D warnings` doc step (mr FOLLOWUPS `plan-gate-cargo-doc-warnings`).
>>>
- Owed: rw's `cargo doc --no-deps` with `RUSTDOCFLAGS="-D warnings"` fails at base: refugium-view 66 errors, mr-gui 2, refugium-node 2. The stage-4 plan gate ratchets the counts (no crate may rise; a crate rustdoc did not document fails); stage 4's B1 fixes mr-gui's two (base 0, documented with `--features sitting`); the refugium-view and refugium-node cleanup is owed to a later stage. mr's four older plan gates' `-D warnings` doc step (mr FOLLOWUPS `plan-gate-cargo-doc-warnings`) is fixed in stage 4's A3 (architect-w14s4-plan-stops.md).

## w14s4-p3-pasted-cr

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: deferred-minor
- Owning phase: the next W-14 stage 4 spec fold
- Source: design/agent-reports/architect-w14s4-plan-stops.md (P3)
- Owed: Slint 1.18.1 replaces only LF with a space when text is pasted into a single-line field (i-slint-core `items/text.rs` L1962-L1963); a CR is kept, so a CRLF clipboard puts an invisible CR into the passphrase, and both fields match. Product point, not decided: refuse a CR in the passphrase, turn it into a space, or keep it as S4-8 says ("exactly what the field holds").
@@@ E19 scripts/plan-w14s4-gate.sh (header: does not cover)
<<<
# commit messages and report); the four older mr plan gates' missing `-D warnings` doc step;
>>>
# commit messages and report); the four older mr plan gates' `-D warnings` doc step (A3's proof);
@@@ E20 scripts/plan-w14s4-gate.sh (mr-gui base 0)
<<<
DOC_BASE_mr_gui=2
>>>
DOC_BASE_mr_gui=0
@@@ E21 scripts/plan-w14s4-gate.sh (red proof: a crate rustdoc never documented)
<<<
  else pass "red proof doc-ratchet"; fi
}
>>>
  else pass "red proof doc-ratchet"; fi
  if ratchet mr-gui none $DOC_BASE_mr_gui >/dev/null; then
    fail "red proof doc-ratchet-none: a crate rustdoc never documented passed"
  else pass "red proof doc-ratchet-none"; fi
}
@@@ E22 scripts/plan-w14s4-gate.sh (ratchet: a non-number fails)
<<<
ratchet() { # crate count base
  if [ "$2" -gt "$3" ]; then echo "FAIL doc ratchet $1: $2 errors, base $3"; return 1; fi
>>>
ratchet() { # crate count base; count "none": rustdoc did not document the crate
  case $2 in ''|*[!0-9]*) echo "FAIL doc ratchet $1: rustdoc did not document it ($2)"; return 1;; esac
  if [ "$2" -gt "$3" ]; then echo "FAIL doc ratchet $1: $2 errors, base $3"; return 1; fi
@@@ E23 scripts/plan-w14s4-gate.sh (doc_count: features, and "none" when rustdoc never ran)
<<<
doc_count() { # crate, in RW_BUILD
  (cd "$RW_BUILD" && RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps -p "$1" 2>&1 \
    | grep -E '^error' | grep -vE 'could not document|aborting due' | wc -l)
}
>>>
doc_count() { # crate [features], in RW_BUILD: rustdoc's error count, or "none" if it did not document
  local out
  if out=$(cd "$RW_BUILD" && RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps -p "$1" ${2:+--features "$2"} 2>&1); then
    echo 0; return; fi
  grep -qF "could not document \`$1\`" <<<"$out" || { echo none; return; }
  grep -E '^error' <<<"$out" | grep -vE 'could not document|aborting due' | wc -l
}
@@@ E24 scripts/plan-w14s4-gate.sh (the ratchet loop: mr-gui with --features sitting)
<<<
  for c in refugium-view:refugium_view mr-gui:mr_gui refugium-node:refugium_node; do
    local crate=${c%%:*} v=${c##*:} base
    eval "base=\$DOC_BASE_$v"
    local got; got=$(doc_count "$crate")
>>>
  for c in refugium-view:refugium_view: mr-gui:mr_gui:sitting refugium-node:refugium_node:; do
    local crate=${c%%:*} rest=${c#*:} base
    local v=${rest%%:*} feat=${rest#*:}
    eval "base=\$DOC_BASE_$v"
    local got; got=$(doc_count "$crate" "$feat")
@@@ END
~~~~

## Appendix B: applier (`apply.py`)

~~~~python
import re, sys
root, edits = sys.argv[1], sys.argv[2]
txt = open(edits, encoding="utf-8").read()
parts = re.split(r"^@@@ ", txt, flags=re.M)[1:]
for part in parts:
    head, _, body = part.partition("\n")
    if head.startswith("END"): break
    eid, path = head.split(" ")[:2]
    old = body.split("<<<\n",1)[1].split("\n>>>\n",1)[0]
    new = body.split("\n>>>\n",1)[1].rstrip("\n")
    f = root + "/" + path
    s = open(f, encoding="utf-8").read()
    n = s.count(old)
    if n != 1: print(f"{eid}: old occurs {n} times"); sys.exit(1)
    s = s.replace(old, new, 1); open(f, "w", encoding="utf-8").write(s)
    print(f"{eid}: applied")
~~~~

Counts: 0 Critical, 1 Important (closed by E20-E24), 3 Minor (paste row mapped to the wrong unit, E16-E17; PE-1 RED state names no all.rs line, E13; B6/B0 both apply PE-1, E12), 0 Nit; 3 STOPs ruled, 2 process items ruled, 1 erratum confirmed; 1 open product point filed.
