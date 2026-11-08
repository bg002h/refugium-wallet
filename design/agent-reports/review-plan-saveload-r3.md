**⚠** r3: 0C/2I/2M/0N

# Review: save/load v0 plan, round r3 FINAL (head 721313a)

Of this round's findings, 1 (I-1) comes from the r2 fix commit cd58fac (Haiku transcription of the r2 reviewer's proposed text); I-2 and both Minors are pre-existing (original author commits 413c9f1 / 42da440).

Checked by tool: `plan-saveload-gate.sh static` rc 0; `ci/run-decision-test.sh` 86/0; `ci/code-docs-check.sh` FAILS (I-2); read CreateModel/add_person/sync_menu_seats/changed in create/mod.rs; host CPU is the i7-13700K reference machine (load 101, benchmark not run).
Phase-1 order: P1a..P1c land as testable mr-gui, P1d (freeze last) closes phase 1 before P2 (D-1): OK.

## Important

### I-1 [fold r2 cd58fac Haiku] Row `slp1_draft_roundtrip` asserts the opposite of the model's rule
PLAN line 493 Asserts: "after the load, adding a person clears no key field". `CreateModel::add_person` (create/mod.rs:995-1001) and `add_participant` (:1889-1903) call `clear_all_keys()` unconditionally ("every key field is cleared"), in both entries. A correct from_draft therefore FAILS this row: the row can never go GREEN. The Sonnet implementer must either weaken the row, pick another edit (an undecided point), or break add_person. A wrong from_draft that leaves `key_ids` empty is only caught by an edit that keeps fields when `key_ids` match (`sync_menu_seats`, :703), i.e. a rename.
Fix text (replace the clause in the Asserts cell of `slp1_draft_roundtrip`):
`after the load, renaming a row (`set_name`; in a Build my own model `set_person_name`) leaves every key field's text and no cleared notice, as in a model never saved (pattern: `create_keys_kept_on_other_step2_change`), and adding a person still clears them all; the next row, person, refuge and path ids are above every loaded id; and a path or Mint result called before the load gives no result`
Catches cell unchanged ("key fields cleared by the first edit" now reads: key fields cleared by a rename).
(Evidence: preset `set_name` -> changed(true) skips sync_menu_seats, keys kept, tests/create_round.rs:3337; Build my own `set_person_name` -> sync_menu_seats keeps a field when `key_ids` equals, so empty `key_ids` after load clears it.)

### I-2 [pre-existing 413c9f1] CI job code-docs-check is red on the head
`bash ci/code-docs-check.sh` at 721313a: `FAIL scripts/plan-saveload-check.py:8 names the docs directory design/: name each file it reads instead` and "globs docs files" (line 8: "the checks read crates/*/tests/*.rs and design/*.md"); `code-docs check: 2 failure(s)`. CI runs this job (ci.yml:383) and `plan-saveload-gate.sh green` lists it; the static gate does not run it, so the controller's green did not see it. Red suite blocks.
Fix (run on a tracked `git archive` copy: `code-docs check: ok (249 code files, 444 docs files, 32 listed as code)`): replace line 8 of scripts/plan-saveload-check.py with
`Run from the repository root (the checks read the crates' test files and the plan, spec and coverage files).`

## Minor
- M-1 [pre-existing] P1d `slp1_kdf_frozen_values` says it equals "the KDF_FROZEN line of this plan" but not how the test gets the line (include_str! of the plan path and a parse is the only way); implementer picks. Fails closed.
- M-2 [pre-existing] Row `slp1_draft_roundtrip` "a path or Mint result called before the load" names no API for a stale result; the implementer must find the generation-token entry points.

## Design concern (ungraded)
The code-docs/CI jobs are absent from `static`; adding `code-docs-check` to the static mode would catch I-2-type breaks at each fold.

C / I / M / N
0 / 2 / 2 / 0
