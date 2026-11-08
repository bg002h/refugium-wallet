**⚠ 0 Critical, 2 Important: fold before the build starts.**

# Review: Preset multi-role slim plan r3 (final), PR #82 head 3c8c1609 (Sonnet reviewer, medium)

Scratch: /scratch/cache/rvr3 (git archive of 3c8c1609, own CARGO_TARGET_DIR). Run: `plan-preset-gate.sh static` = 0 failures (matches the controller). The G0 grep was run; every function it hits is a CHANGE name or on a VIA line. Fix texts below were run in the scratch copy.

## Important

**I-1 [pre-existing] The Preset step 2 instruction is a string literal in create.slint; no group edits it, and a test not in any CHANGE line breaks.**
Location: plan G1 (`PEOPLE_INSTRUCTION` takes PT-6), G7, "Tests that change". `crates/mr-gui/ui/round/create.slint:1185` hard-codes "Add each person who keeps a seed, starting with yourself. Pick their role and type their name." (the Preset page's Text after `GlanceCard`; only Build my own binds `people-instruction`). `crates/mr-gui/tests/create_round_behaviour.rs:1413` (`create_step2_page_order`) looks the drawn text up with `top_of_text(&app, create::PEOPLE_INSTRUCTION)`.
Failure (run): with the constant changed to PT-6 and the slint untouched, `nextest run -p mr-gui --test create_round_behaviour -E 'test(=create_step2_page_order)'` gives "1 test run: 0 passed, 1 failed" (`not on step 2: ["the people"]`). The test is in no CHANGE/CHANGE+ line, so the plan's rule is STOP at a GREEN; the plan names no edit, and the implementer must decide (bind the property, or edit the literal). `pmp_texts_in_spec_ui` and `create_texts_are_the_specs` pass anyway, so the card shows the old, wrong instruction unless a gui test catches it.
Fix text (run: with it the same command gives "1 test run: 1 passed"): add to G1 GREEN, after "change `PEOPLE_INSTRUCTION`'s value to PT-6": "and in `crates/mr-gui/ui/round/create.slint` replace, in the Preset page's Text (the literal after `GlanceCard { }`), the words `Pick their role and type their name.` by `Tick their roles and type their name.` (a literal edit, same commit; `create_step2_page_order` is the test that proves it)." Add `crates/mr-gui/ui/round/create.slint` to G1's file list in "What the build changes" (it already lists the file for G7). Run `green-group G1` plus `nextest -p mr-gui --test create_round_behaviour -E 'test(=create_step2_page_order)'` at G1 GREEN.

**I-2 [pre-existing, in the r2 I-1 area] N-1's "the line that holds (the run declares no helper role)" has two hits in SPEC_ui; the implementer must choose.**
Location: plan D-1 (line 56-58) and G1 ("correct the mr quote (N-1)"). `grep -n 'the run declares no helper role' design/SPEC_ui_refugium_wallet.md` gives line 767 (a wrapped quote: "...names no helper" at 766, "role (the run declares no helper role)", run at mr 922027fe)" at 767, in the D24-E33 (8) history) and line 4546 (the §8.3 sentence). FOLLOWUPS `preset-spec-ui-executor-quote` says only "SPEC_ui D24-E33 (8) quotes...". A G1 implementer edits one, both or the wrong one; leaving the other stale contradicts the installed mr (93643997).
Fix text, run in scratch (line count unchanged at 7441, so no cite shifts; `scripts/preset-spec-gate.sh` then prints "failures 0"): in G1, replace "correct the mr quote (N-1)" and in D-1 replace "the one-sentence mr quote at the line that holds ..." by: "edit the mr quote at both places: at line 4546, replace `the executor names no helper role (the run declares no helper role)" (run at mr 922027fe)` by `the executor names no helper role and no executor role without letters (the run declares no helper role and no executor role without letters)" (run at mr 93643997)`; and at lines 766-767 replace `role (the run declares no helper role)", run at mr 922027fe)` by `role and no executor role without letters (the run declares no helper role and no executor role without letters)", run at mr 93643997)`. Insert no line." `pmp_texts_in_spec_ui`'s mr-quote leg should assert both places.

## Minor (one line each)
- M-1 [fold 3c8c1609, Opus-coordinator] `DISP preset-plan-r2-m4 ... G1 leaves create_texts_are_the_specs alone` is wrong: G1 changes that test (CHANGE G1, table gains PT-1..PT-6, AT-ITEM4). The entry's point is only that G1 does not delete the retired item 4 text. Reword: "G1 does not remove the retired item 4 text from the table; G5 deletes it from WALK2_PR3_SPEC".
- M-2 [pre-existing] "Every RED reason is panics `not implemented`" is untrue for G4, G5 (no new items to stub; rows fail on the G3 port's assertions) and G2's `pm_s4_classic_needs_lock`; the gate only needs failure, so no harm.
- M-3 [pre-existing] G5: `summary.rs::kits_sentence(k, bmo)` already picks `menu::mint::SUMMARY_KITS` (= AT-ITEM4) when `bmo`; after G5 both branches are the same text. The plan does not say to drop the `bmo` argument/branch (clippy-clean, so a choice, not a gate failure).
- M-4 [pre-existing] G2 `picker_reason_lines`: "labels joined" omits the joiner; the S4 spec (line 290) says ", " with " and " before the last (the spec row 555 example "Primary heir and Secondary heir" agrees). Add the pointer.
- M-5 [pre-existing] G3 "only through the compile-forced callers" in `mr-gui/src/create_round.rs` does not say what `set-role`/`toggle-letter` map to (`tick_row_role`, which role for `kit_letters`); gui tests are not run before G7, so any port passes; say "role = the first ticked role; set-role ticks it".
- M-6 [pre-existing] `picker_reason_lines` is a new public item whose signature is in G2's text, not in "Names", yet STOP rule 3 says stubs come from "Names".

## Nits
- N-1 [pre-existing] Phases table says "G5 ... row-title lists" (already filed as preset-plan-r2-m1; not re-counted).

## Checks done
Create-input table: the printed commands (`nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh red|green-group|green|static`, the G0 grep, `cargo nextest run --locked --workspace --all-targets -j 8`) parse; `static` ran; `red` prints "RED <G>: n rows run, all fail" per script text. The `build`/`red`/`green` modes were not run (pre-S5 tree, S5 not landed). Advice lens: A16 "untick Creator for <row title>" gives a reachable fix (item 4 fires before 5; unticking leaves the item 2 role prompt); PT-4/PT-5 name the role; no wrong-card or unrunnable path found. DISP lines other than M-1 match their entries. The seen-fail RED reasons for G3 (stubs), G4 (`pm_heir_union` Heir-set-only port) and G5 (port assertions) hold.

Fold accounting: from 74bf5cb/3c8c1609 (controller, Opus-coordinator, by script): 0 C / 0 I / 1 M / 0 N. All else pre-existing.

0 C / 2 I / 6 M / 1 N
