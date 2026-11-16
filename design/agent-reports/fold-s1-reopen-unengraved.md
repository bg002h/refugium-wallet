Sonnet 5.5 (claude-sonnet-5-5), implementer: fold of whole-diff s1 I1 into fix/reopen-unengraved.

## Commits (on ce1f9e8)
- e152bbd test: RED legs, Continue refuses changed kit notes (s1 I1)
- 683e2c7 fix: Continue checks kit notes against 0x0009 (s1 I1)
- c617769 test: type alias for the I1 legs (clippy type_complexity): see "Gate" below.
- Base origin/main 02fa78a (fetched; not moved). Not rebased.

## RED / GREEN
- RED (logs/s1-red.txt): `sl5_continue_other_card_refused` failed on its first new leg, "tip blocks + 1000" (message None, not T31): `1 test run: 0 passed, 1 failed`.
- GREEN: save_file suite `169 tests run: 169 passed, 0 skipped` (logs/s1-green-savefile.txt); RED-2 `sl5_gui_reopen_question`: `1 test run: 1 passed` (logs/s1-green-gui.txt).
- Legs added to `sl5_continue_other_card_refused` (one loop, each: T31, `item_open()` false, Create's draft fresh, file bytes unchanged): tip blocks + 1000; tip time + 86400; consents byte 0x01; consents bits 1, 2, 3 each set; 0x0009 text edited. All the patch's I1 legs fit; its probes for bit 0 only (as byte 0x01), name edit, now+400d and bit 4 are not legs (the last three are accepted by design: M1/M2, and the replay clock is not checked).
- Code: `Continuation.kit_notes` (items.rs), passed to `replayed` (model.rs), `replayed` refuses unless `save_text()` equals it (replay.rs). Taken from the reviewer's patch, applied unchanged.
- This narrows what Continue accepts (correct results first); D3 and S4 sentences changed as the report gives them, in the FIX (D3, quoted spec sentence, row) and the spec (SL-11 sentence, row). The FIX coverage map and spec table row for the test list the new legs. replay.rs:1 cite now `design/SPEC_gui_save_load_v0.md §SL-11 "Continuing a minted setup"`.
- FOLLOWUPS: reopen-s1-m1..m7 and reopen-s1-n1..n2, `deferred-minor`, owning phase "mr-gui reopen-unengraved follow-ups". None fixed.

## Spec gate
`FOLLOWUPS_FILE=design/FOLLOWUPS.md SL_BASE_REV=9565dc06 bash scripts/spec-saveload-gate.sh design/SPEC_gui_save_load_v0.md`: cites 88, trace rows 66, errata 35, tests-that-change 14, stops left 0, build-impact slugs 9: 0 failures (same counts as the wording fold; without FOLLOWUPS_FILE the gate reports 10 FOLLOWUPS-lookup failures, as the wording fold did). `cargo fmt --all --check` rc=0 after one rustfmt of the new test; `bash ci/code-docs-check.sh` rc=0 ("ok (272 code files, 613 docs files, 26 listed as code)").

## Gate
First run on 683e2c7 (logs/gate-summary-s1-first.txt): rows 5 clippy-ws, 7 clippy-win and 21 clippy-regtest rc=101, one lint, `clippy::type_complexity` on my new test's `Vec<(&str, Box<dyn Fn(&mut Item)>)>`; every other row rc=0. I judged this a lint in my own new code, not an undecided point: added `type Edit` (c617769, test-only) and re-ran the whole gate once more on c617769 (logs/gate-summary-s1.txt): all 24 rows rc=0.
Rows: 1 fmt 0; 2 nextest-ws 0 (1123 passed); 3 nextest-sitting 0 (362 passed); 4 doc 0; 5 clippy-ws 0; 6 clippy-sitting 0; 7 clippy-win 0; 8 deny 0; 9 codec 0; 10 codec-st 0; 11 sitting 0; 12 sitting-st 0; 13 unwrap 0; 14 unwrap-plant 0; 15 decision 0; 16 codedocs 0; 17 xvfb 0 (13 passed); 18 w38 0 (6 passed); 19 regtest31 0; 20 regtest26 0; 21 clippy-regtest 0; 22 no-regtest-graph 0; 23 no-regtest-dep 0; 24 spec-gates 0. Windows left to CI.

## STOPs
none (the clippy re-run above is the one deviation from "gate once").

Counts: Critical 0, Important 0, Minor 0.
