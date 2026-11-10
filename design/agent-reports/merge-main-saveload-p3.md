# Merge origin/main (c2f63210) into build/saveload-p3 (hand merge)

Merge commit: ddb76275c860370fbd881f7207662c278224a775 (parents ef91cf2, c2f63210). Eight files conflicted, 13 hunks by `grep -c '^<<<<<<<'` (the brief said 15; every marker found is listed below).
All resolutions keep both sides. Check with `git show --remerge-diff ddb7627`.

## Conflicted hunks and resolutions

1. crates/mr-gui/tests/save_load_behaviour.rs (1 hunk): git interleaved main's P6 and P7 tests and P3's whole test block around the shared final `}`. Resolved as main's block (P6 section with `item` helper and its two tests, P7 section), a closing `}`, a blank line, then P3's block (the "P3 rows" section, helpers and tests ending with `slp3_gui_list_row_lines`) and the shared closing `}`.
2. crates/refugium-view/Cargo.toml (1 hunk): `chrono` (P3, with its two comment lines) then `zxcvbn` (main, with its comment), both kept in that order after `zeroize`. Cargo.lock merged with no conflict and no manual change.
3. crates/refugium-view/src/saveload/model.rs (1 hunk): `texts::{..}` import is the sorted union: T1 .. T8, T8C, T9 .. T21, T22, T25, T26, T27, T28, fill.
4. crates/refugium-view/tests/save_file.rs hunk A (texts table): main's T25, T26, T27 rows, then P3's T8c, T22, T28 rows.
5. crates/refugium-view/tests/save_file.rs hunk B (test blocks, around the shared `    }` / `}` / `#[test]`): main's P6 section and tests (through the end of main's weak-password test body) + shared closing + main's `slp7_weak_rule` (hunk C main side); then a blank line, P3's section (hunk B head side) + shared closing + P3's tests (hunk C head side, ending with the stale `.tmp` test).
6. crates/refugium-view/tests/save_file.rs hunk C: see 5 (main's `slp7_weak_rule` complete, then P3's `slp3_unopenable_items_hidden` and the tests after it, each with its own `#[test]` and braces).
7. design/FOLLOWUPS.md (1 hunk): P3's `saveload-whole-diff-p3-*` entries, a blank line, main's `saveload-whole-diff-p6p7-*`, `saveload-architect-p6-cloudstorage-m1` entries.
8. design/PLAN_gui_save_load_v0-coverage.tsv (1 hunk, SL-16 rows): SL-E24, SL-E24a (P3) then SL-E25/SL-E26 and SL-E27 (main).
9. design/PLAN_gui_save_load_v0.md hunk A (Names blocks): "Names for P3" block (ending with its Fixture bullet), a blank line, then "Names for P6 and P7" block.
10. design/PLAN_gui_save_load_v0.md hunk B (DISP lines): P3's `saveload-whole-diff-p3-*` DISP lines then main's p6p7, cloudstorage and xfeature DISP lines.
11. design/SPEC_gui_save_load_v0.md hunk A (errata bullets): SL-E24, SL-E24a (P3) then SL-E25, SL-E26, SL-E27 (main).
12. design/SPEC_gui_save_load_v0.md hunk B (SL-16 table rows): SL-E24, SL-E24a rows then the SL-E25/SL-E26 and SL-E27 rows.
13. design/SPEC_gui_save_load_v0.md hunk C (SL-18 item 2, `saveload-errata-fold`): the sentence replaced with exactly the brief's text (item 2 prefix kept, "errata SL-E1 to SL-E27 ... SL-E17 to SL-E27 edit only this spec)."). NOTE for the reviewer: main's line carried one more sentence after it (" SL-E25 and SL-E27 are folded with phase 6 and SL-E26 with phase 7; all three edit only this spec."); the HEAD line had none. I kept it as written under "anything after the sentence", though it now repeats what the new sentence says. It contradicts nothing; drop it if you prefer.

## Gate (outputs in /scratch/cache/build-saveload-p3/merge/)

- `cargo fmt --check`: clean (fmt.txt).
- clippy `--locked --workspace --all-targets -D warnings`: exit 0 (clippy.txt).
- `cargo nextest run --locked -j 8 --workspace`: 989 run, 989 passed, 16 skipped (nextest.txt).
- `plan-saveload-gate.sh static`: 0 failures (gate_static.txt).
- `green-group P3`: 0 failures (gate_green_P3.txt).
- `green-group P6`: one failure, `GONE SL-E14` (accepted until P4); no other (gate_green_P6.txt).
- `green-group P7`: one failure, `GONE SL-E14` (accepted until P4); no other (gate_green_P7.txt).
- No check that reads the SL-18 sentence failed.

Scratch scripts from the earlier attempt were not reused; the resolution logic for the test files is the same (main's tests, then P3's).

Critical 0, Important 0, Minor 0, Nit 1 (item 13 redundant trailing sentence).
