# Build report: FIX xr create entry shapes (rw-2 + rw-3)

Branch `fix/xr-create-entry-shapes`; merged origin/main b45fdf86 (contains rw PR #109 and 66afdcf7 content) first, merge commit cf8caef, no conflicts.

Commits after the merge: RED bcebfef (blocks R-a, R-b), GREEN aa7aa0b (D-a, D-a2, D-b, D-b2, spec S1 and S2), then the FOLLOWUPS commit (two section 10 entries appended; line numbers refreshed in `xr-2026-11-11-s7-m1` 807-809 to 820-822, `s7-n3-s10-n4` 2930-2937 to 2962-2969, run.rs:204 to 216, create_menu.rs:5967 to 6185, :4327-4330 to :4545-4548, and `s10-m7-secret` run.rs:80-105 to 80-111). Then this report.

## Results
- Gate `red` on the merged head (BASE = merged head): all blocks apply, `RESULT: 0 failure(s)`. Each row fails for its stated reason ("seat choices lost", "the Preset entry's seat binding changed without the holder choosing it", "a loaded Build my own draft gives the Preset seats letters", "the Build my own consent is offered on a preset", "a create call was made with no shapes file", "the path line blames a missing template", "a half-written shapes file was left behind"); the eighth row passes on the base ("1 passed"). Log: /scratch/cache/build-xr-create-entry/gate-red.log
- Gate `proof` on the merged head with all blocks, before code was committed: `GREEN the eight rows: 8 passed`, all plants fail their rows, misspelt-name check "2 failed", full CI inside it (fmt, nextest 1069 passed, nextest sitting, doc, clippy, clippy sitting, clippy windows, clippy regtest, deny self-test, codec-check and self-test, sitting-feature-check and self-test, unwrap-deny and plant, run-decision-test, code-docs-check): `RESULT: 0 failure(s)`. Log: gate-proof0.log. The production code of that tree equals the final head's.
- After S2 is in the spec file the text check (the gate's own python, run on the final tree): constant equals the spec quote, "S2 present". I ran that check alone instead of repeating the whole `proof` (about 1.5 h at load 200); the other proof stages are unaffected by spec and FOLLOWUPS edits.
- Final head also run: xvfb-tests (9 passed), w38-xvfb-diag (rc 0), regtest Core 31.1 (17 of 17) and 26.0 (3 of 3), clippy with test-regtest, `scripts/deny.sh` (rc 0). Logs under /scratch/cache/build-xr-create-entry/.
- Not run: the Windows nextest job (no Windows runner here; clippy for the Windows target did run); the self-test mode of the gate; the "No release graph enables test-regtest" cargo-tree and git-grep steps.

## STOPs
None. Every block applied after the merge (line offsets only).

PR: #111 (draft). Pushed head before this line: 84f4d9fda014efd0ee0011101fc6e2d6817642dc.
