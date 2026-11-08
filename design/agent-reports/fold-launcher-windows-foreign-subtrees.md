# Fold: launcher_windows foreign subtrees (S5, rw#83)

Worktree /scratch/cache/build-w14s2-s5, branch build/w14s2-s5. Applied the architect
ruling (Exact change items 1-5) to crates/mr-gui/tests/launcher_windows.rs verbatim;
test-only. No undecided point; no STOP.

## Commits
- 7f545ee scratch plant: Temp\refugium-shapes-4000000-0.txt and
  Microsoft\PowerShell\refugium-plant-<pid>.txt written before each `Sandbox::run`,
  removed after the real-folder diff in `assert_nothing_written` (so the shared VM
  profile is left clean even when the assert fails).
- 8bcdb8c GREEN fix + FOLLOWUP `launcher-windows-real-temp-race` set to closed.
- 23258e7 revert of 7f545ee (plants dropped). Net diff vs a307c0e = the fix + FOLLOWUP only.

## Runs (workflow_dispatch, Windows job)
- RED, 43f9831 + plants (7f545ee): run 42447206811, job 128631996655: 4 failed,
  each listing `...\ServiceProfiles\NetworkService\AppData\Local\Microsoft\PowerShell\refugium-plant-<pid>.txt`;
  `foreign_shapes_filter_is_exact` PASS. The fifth test
  (`diagnostic_from_a_terminal_and_from_explorer`) PASSED because it spawns via
  `Sandbox::command`, not `run`, so the plant never fired there; this is a plant
  coverage gap, not a fix gap. (Ruling expected 5 failures; 4 observed, reason above.)
- GREEN, fix + plants (8bcdb8c): run 42451122056, job 128643969662: 788 passed, 0 failed;
  all 5 launcher_windows tests and `foreign_subtrees_are_exact` PASS.
- FINAL, no plant (23258e7): run 42455537564, job 128653957474: success; all 5 launcher_windows tests and `foreign_subtrees_are_exact` PASS (all CI jobs green).

## Linux gates (on the fix tree, before the plant revert)
cargo fmt --check ok; clippy --locked -p mr-gui --all-targets -D warnings ok;
nextest --locked --workspace: 802 passed, 15 skipped.

## Notes
- Closures: FOLLOWUP closed in 8bcdb8c. Coordinator closes deferred-minor #5.
- Not run locally: the Windows clippy (CI job covers it).
