**⚠ STOPPED at step 2 (spec gate): nothing pushed, gate.sh not run, docs commit not made.**

Author: Claude Sonnet 5.5 (claude-sonnet-5-5). Worktree /scratch/cache/wt-rw-fix-reopen, branch fix/reopen-unengraved. Base origin/main still 02fa78a (not moved).

## Done
- Tests commit f093c5f (amended once to fix the trailer blank line; unpushed): s2-fix.patch applied exactly, no production change.
- RED proof (logs/s2-red.txt): unplanted 171/171 pass. Plants each fail one row, reverted each (git checkout):
  - (a) drop strings==0x0004 compare: FAIL sl5_continue_other_card_refused (170/171)
  - d1 `len() < REPLAY_LEN`: FAIL sl5_damaged_setup_opens_plates
  - d2 mask 0x20: FAIL sl5_damaged_setup_opens_plates
  - m1 `1 >> i` (replay.rs): FAIL s2_replay_bytes_each_consent
  - kab abandon_continue -> no-op (model.rs): FAIL s2_abandon_continue_restores_buttons

## STOP: spec gate fails on a non-count
After adding the two new trace rows (names `s2_replay_bytes_each_consent`, `s2_abandon_continue_restores_buttons`, the test names the brief fixes) to SPEC_gui_save_load_v0.md, the gate prints:
`FAIL trace: bad rule id 's2_replay_bytes_each_consent'` and the same for `s2_abandon_continue_restores_buttons`; `cites 88, trace rows 68, errata 35, tests-that-change 14, stops left 0, build-impact slugs 9: 2 failures`.
Cause: scripts/spec-saveload-gate.sh:102 requires rule ids to match `sl([1-7])_[a-z0-9_]+`. Not a count, so per the brief I stopped.
Question for the coordinator (a naming decision, not mine): (1) rename the two tests and rows to `sl5_...` names (e.g. sl5_replay_bytes_each_consent, sl5_abandon_continue_restores_buttons), or (2) widen the gate regex (scripts/, not ci/ or .github/). Also: the abandon row's "spec sentence" column needs a verbatim spec sentence; the spec has none on the worker-cannot-start path, so I reused the T12 sentence of sl5_continue_busy; confirm or give another.

## State left
Uncommitted in the worktree (docs, as I would commit them): SPEC and FIX leg-list edits and two new rows each, FIX coverage-map lines, FOLLOWUPS reopen-s2-m1/m2/n1. The two new rows are the part awaiting the decision.

Critical 0, Important 0, Minor 0, Nit 0 (STOP: 1)
