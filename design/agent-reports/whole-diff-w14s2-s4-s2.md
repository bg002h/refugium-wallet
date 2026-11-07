⚠ 14 Important, 5 Minor (grouped), 1 Nit. The 78 hard survivors below that carry a spec rule were not killed by the PR's own tests; each Important is closed by the named test in `s2-tests.patch`.

Resume point: COMPLETE. All 89 hard, 2 TIMEOUT and 31 advisory survivors graded. Patch with every new test: `/scratch/cache/whole-diff-w14s2-s4/s2/s2-tests.patch` (`git apply` on f91d152; 870 added lines, tests only, 25 refugium-view `s2_*` tests plus 1 mr-gui test `s2_editor_values_on_screen`).

# Whole-diff review W14S2 S4 (rw#71 f91d152), slice s2: mutation survivors

Method: detached worktree of f91d152 at `/scratch/cache/whole-diff-w14s2-s4/s2/wt`; each mutant planted with `patch -p0` from the gate's diff dir, tests run with `cargo nextest run --locked`, reverted. New tests are in `crates/refugium-view/tests/create_menu.rs`, `create_round.rs` and `crates/mr-gui/tests/create_menu_behaviour.rs`. The whole of `crates/refugium-view/tests/create_menu.rs` + `create_round.rs` passes on f91d152 with them (174 passed, 0 failed).

## Findings (the three re-opened ones first)

- I-1 consent.rs:44:21 (`*` -> `+` in `nb_distance`, seconds branch) SURVIVED. Not equivalent (first call: equivalent was wrong). RED: test `s2_decaying_wait_against_a_date_not_before_far_out` fails on the mutant (`the seeds named left: [] right: [SeedId { person: RowId(0), ...}]`), passes on f91d152.
- I-2 path.rs:239:42 (`&&` -> `||` in `parse_whole`'s `digits`) SURVIVED. Not equivalent: "+5" is accepted as 5 (Rust's `u64::from_str` takes a leading "+"); spec line 352 says a sign is refused. RED: `s2_a_plus_sign_is_not_a_whole_number` fails on the mutant (`Wait: "+5" is refused`).
- M-1 mod.rs:2667:43 (`n - 1` -> `n / 1` in `action_bar`'s Back `enabled`) SURVIVED. Not equivalent, only reachable when the clock passes a date Not before while the holder sits on step 4. RED: `s2_back_from_step_four_when_a_date_has_gone_by`.

## Grading of the 78 killed hard survivors (grouped by the test that kills them)

RED/GREEN evidence: `merged.txt` in this directory has one line per mutant (`KILLED <test>`, tab, the mutant) from planting each gate diff with `patch -p0` on a clean wt, running `cargo nextest run --locked -p refugium-view -E 'test(<test>)'` and reverting. Every test passes on f91d152 (full `create_menu` + `create_round`: 174 passed, `full1.txt`). Spec lines are in `design/SPEC_w14s2_s4_create.md`. A group is Important when its rule is stated there; count = mutants it kills.

| # | Grade | Killer test (file `crates/refugium-view/tests/create_menu.rs`) | n | Rule it protects |
|---|---|---|---|---|
| I-3 | Important | `s2_person_name_is_as_typed` | 4 | 157: a name is kept as typed (mod.rs:1041 `person_name` returned "" / "xyzzy" unnoticed) |
| I-4 | Important | `s2_advanced_shapes_reach_the_request` | 1 | 620: Advanced shapes reach the mr request (mod.rs:2449) |
| I-5 | Important | `s2_bmo_rail_gates_pages_and_bar`, `s2_closed_steps_show_no_status_and_an_ineligible_person_leaves_the_picker`, `s2_step_four_shows_no_status_once_closed` | 17+2+1 | 119-125: rail, page gates and action bar "follow today's rule"; step_open arm 6, rail_status guards |
| I-6 | Important | `s2_path_call_is_due_only_at_the_seat_step_without_a_result` | 1 | 569, 632: path call is due only at the seat step with no result |
| I-7 | Important | `s2_executor_who_is_no_longer_a_helper_names_no_mode` | 1 | 141-143: Executor pill / helper mode in mint_summary (mod.rs:3347) |
| I-8 | Important | `s2_dominated_by_not_before_and_decaying_phases`, `s2_too_many_paths_in_a_refuge_after_another` | 2+1 | 427-443 Warning A (checks.rs:48, 69, 403), 229 path cap |
| I-9 | Important | `s2_hot_cold_openings_follow_the_not_before_and_unit`, `s2_hot_cold_a_refused_not_before_counts_for_nothing` | 15+1 | 651-656 hot/cold rule: consent.rs 21-44, derive.rs:185 |
| I-10 | Important | `s2_empty_refuge_has_no_shapes_block` | 1 | 225, 496: an empty refuge adds no shapes block |
| I-11 | Important | `s2_w84_names_the_right_refuge_of_two` | 1 | 705: W84 names the right refuge (mint.rs:41 `index`) |
| I-12 | Important | `s2_dates_round_trip_and_known_days` | 9 | 360: date format and known days (path.rs parse/format) |
| I-13 | Important | `s2_keys_after_stepper_and_hints`, `s2_hints_refusals_and_a_ticked_off_not_before` | 6+3 | 352: number fields, bounds, hints and refusals; keys-after range |
| I-14 | Important | `s2_role_numbers_are_taken_and_freed` | 1 | 158, 641: role numbers taken and freed |
| M-2 | Minor | `s2_unchanged_setters_keep_minted_card` | 5 | `set_name`/`set_heir_card`/`set_classic`/`Letters::set` with an unchanged value drop the Minted card. Only 686 "a Minted card stays" and the plan's `set_level` note bear on it; fails closed (holder re-mints); no printed command fails. |
| M-3 | Minor | `s2_choosing_the_same_preset_again_keeps_the_keys` (create_round.rs) | 1 | mod.rs:1830: preset flow, not BMO; the keys are re-typed; fails closed |
| M-4 | Minor | `s2_picker_sanitising_reason_and_editor` | 2 | mod.rs:1297, 1364: no spec line found; picker still refuses an ineligible add elsewhere |
| M-5 | Minor | `s2_second_refuge_rows_numbers_and_templates` | 3 | mod.rs:1757 `template_text`: row text only; no spec line located |

Fix for every Important: apply `s2-tests.patch` (adds the tests above at the end of `create_menu.rs`, `create_round.rs`, `create_menu_behaviour.rs`). I-1, I-2 and M-1 have their own tests (see Findings).

### I-1/I-2/M-1 RED rows as run (lane1, mutant planted, test run, mutant reverted)
- consent.rs:44:21 `s2_decaying_wait_against_a_date_not_before_far_out`: FAIL `the seeds named left: [] right: [SeedId { person: RowId(0), emergency: false }]`; PASS on f91d152.
- path.rs:239:42 `s2_a_plus_sign_is_not_a_whole_number`: FAIL `Wait: "+5" is refused`; PASS on f91d152.
- mod.rs:2667:43 `s2_back_from_step_four_when_a_date_has_gone_by`: FAIL `Back to Refuges is enabled, so the holder can mend the date`; PASS on f91d152.

## Equivalent (8, reasons)
- mod.rs:3303:32 `bmo` guard false: BMO `holders(l)` equals `title(person)` because `Letters::set` refuses a letter already on another seed.
- checks.rs:86:56 `>`→`>=`: behind an `i != j` guard.
- consent.rs:30:14 `<`→`<=`: with `a == target` the max with 0 is the same.
- consent.rs:31:31 `-`→`/`: `target/a` and `target-a` both ceil to 1 for date Not-befores at least today+1 (differs only if the clock is off by about 11 months).
- mint.rs:34:36 `&&`→`||`: mr prints the creator-text line after the refuge's own block with the same k (mr `kits/refuges.rs` at 9364399), so the resulting open state is the same.
- path.rs:226:31 `||`→`&&` in `parse_date`: the `date_text` round trip afterwards rejects any invalid month or day.
- path.rs:343:63 `>`→`>=`: assigns the same value.
- people.rs:110:40 `&&`→`||`: unticked rows hold number 0, so the extra `taken` entries are 0.

## TIMEOUTs (plane.rs:54, `Plane::default_name`, diffs applied cleanly to f91d152, run under `timeout 240` on lane2, lane2 left clean)
- col 23 (delete `!`): no assertion fails; `find` loops forever when no refuge exists, so the first `add` hangs: 7 tests passed, about 23 test processes SIGTERMed at 230 s, exit 124 (`to23.txt`). Caught, but only by the hang. N-1: bound the loop (cap the search at the 8-refuge limit) so a regression fails fast instead of hanging CI.
- col 60 (`==`→`!=`): 30 passed, `s4_refuges_gate_order` FAILED in 0.217 s on an assertion at create_menu.rs:2924; other tests hang behind it (`to60.txt`). Caught by a clean assertion.

## Advisory (31 mr-gui `CrEdPart` field deletes in `editor_parts`)
New test `s2_editor_values_on_screen` (crates/mr-gui/tests/create_menu_behaviour.rs; passes on f91d152, 1 passed) checks the on-screen stepper limits, labels, Days pills, the field text, blank-state refusal, hint and the reopened field text against the model. Results (`gres.txt`): 28 killed, 3 survived at first. Those 28 include every kind, label, number, lo, hi, text, refusal, hint, pills, enabled and the id of each stepper that shows or sends a model value: all killed, so none is left as a wrong value on screen. 872:25 (`id: 1` on the "Keys needed after the wait" stepper) survived the first sequence and was killed after I extended the key-press sequence (re-run: FAIL at create_menu_behaviour.rs:594). 882:25 and 904:21 delete `id: 0`, which is the default: equivalent.

## Deferred-minor lines proposed (do not edit FOLLOWUPS)
- s4-build-s2-1: M-1 Back from step 4 stays enabled-by-rule when a date Not before has gone by (mod.rs:2667); test `s2_back_from_step_four_when_a_date_has_gone_by`.
- s4-build-s2-2: M-2 unchanged setters keep a Minted card; test `s2_unchanged_setters_keep_minted_card`.
- s4-build-s2-3: M-3 same preset again keeps the keys; test in create_round.rs.
- s4-build-s2-4: M-4 picker sanitising reason/remove_path; test `s2_picker_sanitising_reason_and_editor`.
- s4-build-s2-5: M-5 `template_text` numbering in a second refuge.
- s4-build-s2-6: N-1 bound `Plane::default_name`'s `find` loop (plane.rs:54).

Totals: hard 89 = 78 killed by new tests + 11 survived-by-original-tests, of which 3 re-opened and killed (consent.rs:44:21, path.rs:239:42, mod.rs:2667:43) and 8 equivalent. TIMEOUT 2 graded (2 caught, 1 Nit). Advisory 31 = 29 killed (28 + 872:25 on re-run) + 2 equivalent. Graded: 14 Important groups (I-1..I-14), 5 Minor groups (M-1..M-5; 12 mutants), 8 equivalent.

0 Critical / 14 Important / 5 Minor / 1 Nit
C / I / M / N = 0 / 14 / 5 / 1
