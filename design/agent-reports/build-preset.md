**⚠ STOP at G2 (undecided name): no accessor for the classic pill's disabled state and reason.**

Question (one): `pm_s4_classic_needs_lock` must show "classic disabled with A2's reason" (SPEC PM-13 A2 / PM-10), but the model has only `set_refuge_classic(r, on)` and `refuge_classic(r) -> bool`; the plan's "Names" lists no accessor for the reason, and the mr-gui has no classic pill yet, so the text has nowhere to be read or shown. The plan (r3-m2) says this row has "no new items to stub", which cannot hold if the reason is asserted. Needed from the architect: the accessor's name and signature (proposal: `CreateModel::refuge_classic_reason(&self, r: RefugeId) -> Option<String>`, None when enabled), where the text constant lives (proposal: `CLASSIC_NEEDS_LOCK` in `create/menu/path.rs` or `texts.rs`), and whether `set_refuge_classic(r, true)` on a disabled pill is a silent no-op (proposal: yes, "a click is ignored"). Nothing else in G2 is undecided: A1/A4/A7/A11/A12 texts and conditions are fully in the S4 spec (A12: the emergency remedy only when the Creator has an emergency key and n == 17; the existing 18-seed leg of `gate_limit_legs` then loses the remedy).

State: G0, RED G1, GREEN G1 committed and pushed; G2 not started (tree clean).

# build-preset report (appended as I go)

PR #87 (draft), branch build/preset-multi-role, base a7fbb7ed.

- G0 done. Note: `plan-preset-gate.sh static` fails with 1 failure on this base: "deferred-minor with no disposition: s6-preset-kit-save" (FOLLOWUPS has the S6 entry already, but S6's code and the plan's two S6 DISP lines come in only with the S6 merge, per the plan). red/green-group modes do not run that check. Not touched; expected to clear when S6 is merged and DISP lines added.
- RED G1 committed: gate 'RED G1: 1 rows run, all fail' (pmp_texts_in_spec_ui: the pointer sentence is missing); create_texts_are_the_specs also fails (empty stubs).
- GREEN G1 committed: green-group G1 0 failures; create_step2_page_order pass. Spec gate cites into src files are re-pointed in each GREEN commit (python script).

Planted mutants at G1: none listed for G1 in the plan.
Counts: groups done 2 of 9 (G0, G1); STOP 1; Critical 0, Important 0.

## Continuation from G2

**⚠ STOP at G7 (unlisted existing-test change): the plan's GUI callbacks force edits to tests the plan does not list.**

Question (one): G7's GREEN says `tick-row-role(row, role-index, on)` "replaces `set-role`" and `toggle-row-letter(row, role-index, letter)` "replaces `toggle-letter`". Both old callbacks are called by ~20 existing mr-gui test call sites that the plan's CHANGE/CHANGE+ lines do not list: `create_round_behaviour.rs` lines 121-127, 624-625, 717-718, 807-808, 1353-1357, 1396, 2028, 2045, 2276-2280; `w38_xvfb.rs` 176-182 and 290-296; `node_screen.rs` 589-593; `round_screens.rs` 407-413, 6586-6587, 7323-7325 (the plan lists only `create_step2_glance_on_screen` and `s4c_redraw_reads_the_clock` as compile-forced, plus the four CHANGE gui rows). Decide either (a) keep `set-role` and `toggle-letter` as they are beside the new callbacks (no unlisted test changes; bridge keeps the one-role shim for them), or (b) replace them and add the call-site files to the CHANGE+ list. I stopped rather than choose. G7 and G8 not started; S6 is not on main (origin/main a7fbb7e), so the "waiting for S6" STOP also stands.

### Results

- G2: RED 3a513af, GREEN 96ad0ed (architect-preset-g2 names; green-group G2 0 failures).
- G3: RED 004bb50, GREEN d32aa81. green-group G3 0 failures; clippy clean; workspace run: only later-group CHANGE tests failed.
- G4: RED 89a03e3 (`RED G4: 2 rows run, all fail`), GREEN c1e25e7. `green-group G4`: `GREEN G4: 2 pass`, `G4-change-create_round: 19 pass`, `G4-change-create_menu: 10 pass`, 0 failures. Workspace (816 tests): 813 pass; the 3 failures are G5 `mint_summary_heir_modes` and G7 `create_step2_gate_on_screen`, `create_step2_rows_on_screen`. Clippy clean.
- G5: RED 72d6f09 (`RED G5: 2 rows run, all fail`), GREEN 2fa6397. `green-group G5`: `GREEN G5: 2 pass`, `G5-change-create_round: 23 pass`, `G5-change-create_menu: 10 pass`, 0 failures. Workspace (818 tests): 815 pass; the 3 failures are the G7 mr-gui CHANGE tests (`create_step2_rows_on_screen`, `create_step2_gate_on_screen`, `create_step4_summary_on_screen`). Clippy clean. `SUMMARY_KITS` in texts.rs, its table entry and its name in `create_pr3_texts_are_the_specs` removed; `kits_sentence` lost its bmo argument.
- Logs: /scratch/cache/build-preset-logs/g{2,3,4,5}-*.log.
- Planted mutants run (each makes exactly its row fail): G3 re-tick resets the card mode (`pm_untick_role_clears_its_set`); G3 uniqueness across rows (`pm_titles_tokens_numbers`); G4 item 9 on the Heir set only (`pm_heir_union`); G4 item 9 not passing over a Creator row (`pm_gate_items`); G5 Co-signer value from the Heir set (`pm_request_values`). G6 mutant not yet run (G6 not reached). Each mutant was reverted; tree clean.
- Not run: full CI (`green` mode plus xvfb), as G7/G8/G6 are open.

### Judgement calls to flag (all inside the spec's silence; none changes holder-visible text)

1. Item 6 notices stand under every empty seat-holding set of a row (each with its own role in PT-4), while the bar names only the first.
2. Items 4 and 5 card notices stand on every row they apply to (item 4 already did so), the bar names the first.
3. Item 8's text is chosen by the number of ticked roles, Executor counted (spec: "Executor included").
4. Item 9's notice goes under the first of Co-signer, Heir whose own letters fill a seat the text names.
5. A row with no role has no set (nothing to tick).
6. The plan text says "eight" rows once where PM-3 lists nine items; I built nine.
7. G4 RED fixture fix after the RED commit: in `pm_gate_items` Ben ticked Co-signer before Creator, so item 5 also stood under his card; the leg now unticks Co-signer first.
8. R-7 comment reworded to name steps by title: the Save of "What each kit gets" is the "Save as text file…" of "Check, then mint the card".
9. `mint_summary_heir_modes` (listed G5 CHANGE): its Co-signer leg could not tick Co-signer on owner-heir (disabled); it now unticks Executor, leaving a role-less row, with the same expected heir lines.
10. The mr-gui bridge keeps one role per row through G6 (`on_set_role` ticks one role and unticks the rest).

Counts: groups done 6 of 9 (G0 to G5); STOP 1 (G7); Critical 0, Important 0.


## Continuation from G7

Commits (all pushed to build/preset-multi-role, PR rw#87 draft, head c279361dfbcc2ce4288d2570c2b95a4c58c70374):
- Minor: 5871fc4 (six stale cites re-pointed) after 9ccc6cb (rustfmt of two G1 files, plus the texts.rs cite 124 to 121).
  `static` at the Minor commit: RESULT 1 failure(s): `deferred-minor with no disposition: s6-preset-kit-save` (see STOP).
- RED G7 a88037d: `RED G7: 1 rows run, all fail` (log g7-red-gate.txt).
- GREEN G7 c279361: `green-group G7` RESULT: 0 failure(s): G7 1 pass, G7-kill 4, change-create_round 25, create_menu 10,
  create_round_behaviour 12, create_menu_behaviour 1, round_screens 3, node_screen 1. Logs in /scratch/cache/build-preset-logs.

Mutants at RED and again at GREEN (same lines, same result): sync_people `!=` killed by pmp_gui_sync_people_identity; bands col 27 `!=`
and col 45 `!=` each killed by pmp_gui_sync_bands_identity; bands col 37 `&&` to `||` SURVIVES (2 passed).

Findings
- IMPORTANT: the `&&` to `||` mutant in sync_bands (`o.kind == w.kind && o.id == w.id`) survives. I judge it observably equivalent: the only
  pill-bearing parts (Units(2,0), NotBefore(5,2)) never share exactly one of kind and id, and the pill repeaters are recreated inside
  kind-conditional blocks. `s4-mut-gui-focus-survivors` is closed by the plan's "kill rows" line anyway; the controller decides.
- Kill rows that use `fill_steps_1_and_2` (pmp_gui_path_call_seat_step_only, pmp_gui_mint_worker_clock) fail in RED because the new
  callbacks have no handler; the plan says they pass on main.
- The 360 px role-pill wrap leg is dropped from create_step2_rows_on_screen (the four checkboxes follow Build my own's HorizontalLayout);
  the cursor leg of pm_step2_multi_role_on_screen is a source check (the testing backend cannot observe cursors).
- Compile-forced helper edit: round_screens.rs `each(r.tick_notices, ...)` now flattens `r.sets[*].notices`.
- The S6 DISP lines (s6-preset-kit-save, s6-emergency-key-own-kit) are absent from the plan, though the S6 spec fold put both entries in
  FOLLOWUPS; hence the static failure. s6-emergency-key-own-kit is already closed.

STOP (G8, nothing committed; the G8 edits are in the worktree, uncommitted)
Applying the plan's Dispositions and Closing commits (42 entries closed or parked, the FIX doc duplicate dropped, "no cites" printed by
scripts/s4-spec-gate.sh, the two ruled S6 DISP lines added to the plan, s6-preset-kit-save owning phase set) leaves static at
RESULT: 2 failure(s): the checker's red proofs "removed disposition" and "removed closing line" (scripts/plan-preset-gate.sh lines 68-69)
remove `DISP preset-spec-r3-m1-pm3-notice-seat-set` and `CLOSE preset-s4-minors-build`, whose entries G8 closes, so the checker no longer
fails on the removal. After G8 no owed-to-build entry is left, so the "removed closing line" proof has nothing to remove. Which entries or
fixture the proofs should use is not decided by the plan. Question for the architect: what do these two proofs run against after G8?
Also decided by me and to check: for `apply G0` and G1 to G7 the status is `closed (GREEN <G> <short sha>)`; for park lines the owning
phase text is the plan's text after `park` verbatim; s4-spec-r1-m6 (already S3 spec) and preset-mr-heir-check-per-kit (already closed) left
as they were; the FIX duplicate removed is the definition sentence in the earlier paragraph, keeping its "A plant is..." sentence.
Not done: G6 (waits for S6), the full `green` gate, the xvfb tests, the wording handover commit message.

Counts: groups done 8 of 9 (G0 to G5, G7; G8 edits uncommitted); STOP 1 (G8); Critical 0, Important 1.
