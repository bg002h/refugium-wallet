**⚠ First agent STOPPED at step 2 (spec gate rule-id form); a new agent took over after the coordinator's rulings, see "Continuation". Gate row 24 needed its count pin fixed (below).**

Author: Claude Sonnet 5.5 (claude-sonnet-5-5). Worktree /scratch/cache/wt-rw-fix-reopen, branch fix/reopen-unengraved. Base origin/main still 02fa78a (not moved).

## Done
- Tests commit f093c5f (amended once to fix the trailer blank line; unpushed): s2-fix.patch applied exactly, no production change.
- RED proof (logs/s2-red.txt): unplanted 171/171 pass. Plants each fail one row, reverted each (git checkout):
  - (a) drop strings==0x0004 compare: FAIL sl5_continue_other_card_refused (170/171)
  - d1 `len() < REPLAY_LEN`: FAIL sl5_damaged_setup_opens_plates
  - d2 mask 0x20: FAIL sl5_damaged_setup_opens_plates
  - m1 `1 >> i` (replay.rs): FAIL sl5_replay_bytes_each_consent
  - kab abandon_continue -> no-op (model.rs): FAIL sl5_abandon_continue_restores_buttons

## STOP: spec gate fails on a non-count
After adding the two new trace rows (names `sl5_replay_bytes_each_consent`, `sl5_abandon_continue_restores_buttons`, the test names the brief fixes) to SPEC_gui_save_load_v0.md, the gate prints:
`FAIL trace: bad rule id 'sl5_replay_bytes_each_consent'` and the same for `sl5_abandon_continue_restores_buttons`; `cites 88, trace rows 68, errata 35, tests-that-change 14, stops left 0, build-impact slugs 9: 2 failures`.
Cause: scripts/spec-saveload-gate.sh:102 requires rule ids to match `sl([1-7])_[a-z0-9_]+`. Not a count, so per the brief I stopped.
Question for the coordinator (a naming decision, not mine): (1) rename the two tests and rows to `sl5_...` names (e.g. sl5_replay_bytes_each_consent, sl5_abandon_continue_restores_buttons), or (2) widen the gate regex (scripts/, not ci/ or .github/). Also: the abandon row's "spec sentence" column needs a verbatim spec sentence; the spec has none on the worker-cannot-start path, so I reused the T12 sentence of sl5_continue_busy; confirm or give another.

## State left
Uncommitted in the worktree (docs, as I would commit them): SPEC and FIX leg-list edits and two new rows each, FIX coverage-map lines, FOLLOWUPS reopen-s2-m1/m2/n1. The two new rows are the part awaiting the decision.

## Continuation (new agent: Claude Sonnet 5.5, claude-sonnet-5-5)
Coordinator rulings applied: (1) tests and trace rows renamed `sl5_replay_bytes_each_consent`, `sl5_abandon_continue_restores_buttons` (the RED lines above name them `s2_...`, their old names); (2) abandon row cites the new spec sentence "If that call cannot start, the question's three buttons are enabled again, its message line is empty, and a press of "Continue at <step>" tries again.", inserted in SPEC §SL-11 "Continuing a minted setup" after the "Continue at <step>" T12 sentence, and the same in the FIX's quote of it (line 44; D6's decision row left as is).
Commits: 548b194 test rename; 8ad3992 docs (spec, FIX, FOLLOWUPS reopen-s2-m1/m2/n1); 7075a35 `cargo fmt` of the MintReplay literal in the s2 test (fmt --check failed on the patch's code; own new test).
Checks before the full gate: save_file 171/171; spec gate `cites 88, trace rows 68, errata 35, tests-that-change 14, stops left 0, build-impact slugs 9: 0 failures`; codedocs ok; clippy refugium-view tests rc=0; fmt rc=0 after 7075a35.
Full CI (logs/gate-summary-s2.txt): rows 1-23 rc=0 (nextest-ws 1125 passed, sitting 362 passed, xvfb 13, w38 6). Row 24 spec-gates rc=1 first run: gate.sh (my build script, outside the repo) pinned `trace rows 66`; the gate names 68 after the two new rows; pin fixed, row re-run alone rc=0 (the other three spec gates keep base counts 17, 2, 27). No repo file edited for this.
STOPs: none (the first agent's STOP is resolved).

Critical 0, Important 0, Minor 0, Nit 0 (STOP: 0)
