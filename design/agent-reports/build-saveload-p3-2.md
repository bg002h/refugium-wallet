**⚠ STOP-class point for the architect: MINT_PAGE.** Plan line 430/864 says `MINT_PAGE` "adds Close at P3". Spec (line ~360) shows Close only with a file open, and the `w38_xvfb` mint-page test has no file open, so Close is not on that page. I left the constant unchanged (CONST only checks the constant exists, so the gate is green). r3-m7 stays deferred. This needs an architect ruling on whether the plan sentence or the spec governs. Nothing else blocks.

# build-saveload-p3-2 (Sonnet)

Branch `build/saveload-p3`, PR #98 (draft). Final head 3f9749b, pushed with `git push origin HEAD`. Nothing merged or tagged; `.github/` untouched.

## Commits (in order)
- c384704 fold: architect E1-E10 verbatim plus SL-E24a (Brian's two 2026-11-09 rulings). Static gate: RESULT: 0 failure(s).
- cec39a8 RED P3: 17 rows (11 view, 6 gui); six earlier tests changed (8 CHANGE rows). RED gate: view 11 rows all fail, gui 6 rows all fail.
- 6ed544e GREEN P3.
- 99cf305 mutation hardening tests.
- 3f9749b merge origin/main (f901961) as its own commit.

## Gate on the final head (3f9749b)
`plan-saveload-gate.sh green-group P3`: save_file 11 pass; save_load_behaviour 6 pass; change-behaviour 1; change-keyboard 1; change-round_screens 3; change-create_round_behaviour 3; checker --after P3; RESULT: 0 failure(s).

Local CI on 3f9749b, each captured once to a file: `cargo fmt --all --check` ok; `clippy --locked --workspace --all-targets -- -D warnings` ok; `nextest --workspace --locked -j 8`: 969 run, 969 passed, 16 skipped; `ci/code-docs-check.sh` ok. Rustdoc (`-D warnings`, `--no-deps`): refugium-view 66 errors (base 66, no new), mr-gui 0 (base 2). No GitHub CI run was waited on; CI on the pushed head is not yet checked.

## Mutation gate (6ed544e vs c384704, tests of 99cf305 in the tree)
caught 136, MISSED 1, timeout 0, unviable 0 (29 SIGKILLed mutants re-run once; all resolved). The survivor is `file.rs:23 Clock::utc_offset_secs -> 0` in the trait default whose body is already `0`: equivalent. Output: /scratch/cache/mutation-gate/build-saveload-p3-6ed544e (missed.txt has that one line).
Survivors from the first pass that the new tests killed: add_item `Ok([0;16])`/`Ok([1;16])`, `started_of` `&&`->`||`, `begin_save` two mutants at model.rs:630, `utc_offset_secs` +1/-1 (trait and SystemClock), `delete !` at save_load.rs 411/466/649, and the four `close_card_question` mutants (caught by the gui tests through the bridge text).
Tests added beyond the 17 rows: `slp3_save_appends_missing_records` (whole-diff-r2s2-m2), `slp3_add_item_returns_its_id`, `slp3_begin_save_gates`, `slp3_system_clock_offset_is_the_local_zone`, `slp3_gui_close_holds_file_while_saving`, `slp3_gui_delete_holds_file_while_running`, `slp3_gui_close_waits_for_running_save`; `slp3_name_follows_entry` gained two near-miss kept names.
Not run after the merge: the gate itself (the merge brings no src change to these crates beyond main's own).

## The choice asked for: when "Close without saving" goes away
It appears after a failed Close save (the Close's save job fails). It is cleared by: `start()` of any later save job (success or failure), `end_item` (the item ends), and `close()` / Go back. So a second failed Save keeps it hidden until Close is pressed again.

## FOLLOWUPS closed by GREEN P3
saveload-spec-r1-m14, r1-n2, r2-m6 (via `slp3_close_without_saving`), r1-m4, r3-m6, whole-diff-r2s2-m2. plan-r1-n3 left open; plan-r1-m9, m11, m12 stay deferred-minor (the sweep marks them "Not built in P3": they need decisions).

## Changes to earlier tests (8 CHANGE rows)
behaviour 1, keyboard 1, round_screens 3, create_round_behaviour 3, as listed in the plan.

## Points for the architect or later review (none blocks P3)
- (a) The RED stubs lacked the `KNOWN_KINDS` change (`[KIND_CREATE_DRAFT, KIND_NAME]`), so it landed in GREEN.
- (b) A fresh Create after Close becomes due on any draft change (the spec says "from its first input").
- (c) `press_close` while a save runs is a caller contract; the gui waits via `closing_item`.
- (d) A non-UTF-8 name record is listed lossily and written back unchanged.
- (e) A `saved_at` beyond the calendar reads as the epoch.
- (f) `save`'s positional merge assumes the draft record precedes the name record.
- (g) T20 after a Delete shows in the start screen's `open-refusal` slot; a failed Delete's text shows through `list-message` above the list.
- (i) SL-E17/SL-E24 MANUAL errata: nothing beyond the phase review.
- Machine note: mutation gate wall clock was 171 min because load was 40-80 on the box.

Counts: 0 Critical, 1 Important (MINT_PAGE ruling), 0 Minor, 0 Nit
