Author: Claude Sonnet 5.5 (claude-sonnet-5-5), implementer, medium. Brief: coordinator/briefs/build-gui-rename.md.

**⚠ Two gate rows are not rc=0 as the gate script scores them (rows 18 and 24); row 18 fixed here, row 24 is a pinned-count line in the gate script (see Gate).**

# Build: GUI-wide rename (branch fix/gui-rename, base 6a641ee = #121 head)

## Commits (all Co-Authored-By Claude Sonnet 5.5, Model-Id claude-sonnet-5-5)
- 9315631 test: RED (39 test files, the two specs' text blocks, launcher.rs unit-test pin line 647; one erratum row per spec: D24-E36 in SPEC_ui, SL-E35 in SPEC_gui_save_load)
- afadd2a text: GUI holder words (code, 166 literals = 164 table rows + saveload T11, T13; plus the Back-button change). `cargo fmt --all` was run before this commit and also reformatted some test files, so ~10 test files carry fmt-only changes in this commit.
- d3693d7 test: GREEN (108 goldens regenerated, hand fixes of test literals, 'Refugium minted' spec line, TRACE quote, fmt)
- 2777b8f test: w38 xvfb pin (found by gate row 18)
- the report commit (last)

## Install
`OK: mr-gui 0.1.0-alpha.1 (afadd2a3)` at afadd2a360121e4686eb4710406d27f67eeacbd0, written to /scratch/cache/rw-rename-build/installed.txt BEFORE any test ran. No src/ or ui/ file changed after afadd2a (`git diff afadd2a HEAD -- crates/*/src crates/*/ui` is empty), so the install is of the final code.

## RED (detached 9315631, tests and specs new, code old; logs/red.txt)
- R1 create_texts_are_the_specs: FAIL "not in the spec:" (the 20 texts).
- R2 slp1_texts_match_spec: FAIL `T3: code "...restore every setup.", spec "... every Refugium."`.
- R3 check_2a_starting: FAIL, expected "Refugium Wallet cannot reach Bitcoin Core: ...".
- R4 start_actions_need_no_profile: FAIL `no element labelled "Open a Refugium from its plates"`.
- create_pr3_texts_are_the_specs and pmp_texts_in_spec_ui: FAIL (PT-1 "This setup has no keys for co-signers." vs new; "not in the spec:").
- mut_p5_texts_match_spec: FAIL (T23 "Not saved yet: after Mint, Refugium Wallet offers to save this Refugium.").
## GREEN
- R5 screenshots (goldens regenerated with REFUGIUM_UPDATE_GOLDENS=1, then rerun without): 3 passed.
- Workspace nextest at the head: 1123 run, 1123 passed (6 slow), 20 skipped (gate row 2). First GREEN run had 57 failures: all test literals (see "Hand fixes").
- `-p mr-gui --features sitting --all-targets`: 362 passed, 19 skipped.
- Spec gate (`FOLLOWUPS_FILE=design/FOLLOWUPS.md SL_BASE_REV=9565dc06 bash scripts/spec-saveload-gate.sh design/SPEC_gui_save_load_v0.md`): `cites 89, trace rows 66, errata 36, tests-that-change 14, stops left 0, build-impact slugs 9: 0 failures` (it first failed on the TRACE row sl1_reserved_name_refused, whose quoted sentence is T6's; the quote was updated).
- `bash ci/code-docs-check.sh` rc=0; `cargo fmt --all --check` rc=0.

## Gate (bash /scratch/cache/rw-rename-build/gate.sh; logs/gate-summary.txt, run at d3693d7)
Rows 1-17 rc=0 (fmt, nextest-ws 1123 passed, nextest-sitting 362 passed, doc, clippy-ws, clippy-sitting, clippy-win, deny, codec, codec-st, sitting, sitting-st, unwrap, unwrap-plant, decision, codedocs, xvfb), 19-23 rc=0 (regtest31, regtest26, clippy-regtest, no-regtest-graph, no-regtest-dep).
- Row 18 w38 rc=100 at d3693d7: two tests pinned "Step 1, Setup, reached, done" (w38_xvfb.rs:469), my own change (step 1 title is now "Start"). Fixed in 2777b8f; rerun of `nix develop .#xvfb -c scripts/w38-xvfb-diag.sh`: 6 passed, rc=0.
- Row 24 spec-gates rc=1: the row's `grep -qx` pins the saveload line `cites 88, ... errata 35`; the real output is now `cites 89, trace rows 66, errata 36, ... 0 failures` because the brief requires one erratum row (SL-E35, one cite). The other four lines match their pins (s4, s5 and preset gates print their known failure counts, same as the pins). So the row's rc=1 comes only from the pin being one erratum behind; the gate script is the coordinator's, not edited here. Row 24 was not rerun.
Not run: Windows (left to CI).

## Method (tools in /scratch/cache/rw-rename-build/tools/, not committed)
- r3.tsv = the architect's r2.tsv with step 1 title rows 75 and 103 set to "Start" (S4 c) plus saveload T11, T13 (G11). apply_code.py found each literal by text (nearest line, not by line number), 166 edited, 0 unmatched. "Finished setup" (items.rs) and "Setup {}" were found at moved lines (reopen fix).
- Tests: applytext3.py (architect's applytext with "Setup" skipped and "Back to Setup" -> "Back to step 1: Start"). Specs: applyspec.py, only for the rows from create/texts.rs and create/menu/mint.rs in SPEC_ui and from saveload/texts.rs in SPEC_gui_save_load (the constants the five spec tests read), full-literal matches only, not inside a walk-journey quote ("journeys/" within 60 chars before). 47 + 14 occurrences. Not changed: any prose that quotes short labels (L1310, L4867-4873 except the one 'Refugium minted' line L4850, L5577-5646), `("Setup", "People and roles", ...)` at SPEC_ui L4342 and "Back to Setup" at L4359 (no test read them).
- S4: new `BACK_TO_STEP_ONE` and `back_to()` in create/texts.rs, used by the Preset and Build-my-own Back texts (create/mod.rs bar_labels and action_bar, create/menu/mod.rs back_label). "Back to start" untouched.
- Hand fixes of test literals (about 70 lines): split literals, "\nRefugium needs", phrase pieces ("Refugium cannot ...", "card" in menu tests), the PT-1 pins (kept "This Refugium has no keys", which is the object), "Step 1, Start" pins. Kept as identifiers/stand-ins: the scan-records config folder "Refugium" (rescan_offer.rs 555, 1830), wallet-name asserts (restore_watch.rs 57, 99), xvfb.rs 591, behaviour.rs:238 (stand-in route text "Open a setup from its plates"), wizard tests, "Setup" in wizard_model.rs.

## Spec rule applied (Task 3)
Text blocks the five tests read, in lockstep (T-texts, WALK2/PR3/PT constants incl. "Refugium minted" L4850), plus D24-E36 and SL-E35 (and the count "D24-E1 to D24-E36" in the Draft 24 paragraph). No other spec prose.

## Not changed (per brief)
S3 md1 rows (6), O1 "shape", O2 "Plates" step title, the parsed mr words (create/kits.rs:366, restore/texts.rs CARD_DIGEST_PREFIX), identifiers and folder names, stand-in routes.

## STOPs: none.
Review notes for the whole-diff reviewer: (1) the "Wallet" word sed over test files was too wide once ("Refugium has no keys", "this Refugium needs" were wrongly changed and then reverted by hand); the green suite pins them. (2) Spec edits unwrap lines where a literal spanned a wrapped line.

Counts: Critical 0, Important 0; rows not rc=0: 2 (row 18 fixed, row 24 pin).
