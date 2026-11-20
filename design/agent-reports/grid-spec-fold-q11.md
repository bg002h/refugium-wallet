# Grid spec fold: Q-11 re-cite after rw#140

Model: Claude Sonnet 5.5 (claude-sonnet-5-5), implementer. Commit 0b6c3c8 on spec/grid, on 4c2c619.

## Cites changed
- SPEC_grid.md:73 (wait-member formula): `@38ad064:L125` -> `@5ce5f3a7:L78`.
- Q-11 (GR-19): cite -> `@5ce5f3a7:L78`; quote now the verbatim span of line 78 from "a block wait N at height h + N" to "h = blocks - c + 1)". Decision within the brief's allowance: one contiguous span was needed (the gate matches one line range), and the two supporting phrases are far apart on L78.
- Header lines 7 and 8 name `5ce5f3a7` as a cite commit (cite note, no meaning change).

## Other grid cites into hunks #140 changed (old-side lines 74-75, 107, 122-123, 125-126, 136, 141, 153, 166-167)
- L107 (Q-04; SPEC_grid lines 113, 140): quote still passes at 38ad064 and at origin/main; not re-cited.
- L137 (SPEC_grid line 121, no quote row; line unchanged by the hunks): not re-cited.
- No other grid cite falls in a changed hunk. The gate showed only Q-11 failing.

## Gate
- `bash scripts/spec-gate-grid.sh design/SPEC_grid.md`: `spec-gate-grid: 173 cites, 54 quote rows, 111 texts, 64 TRACE rows, 14 STOPs, 11 errata; PASS`
- `--self-test`: last line `self-test: every planted fault was caught` (24 plants; new `cite-line-5ce5f3a7` caught as `FAIL 2 Q-11: quote not in ...@5ce5f3a7:L79`).
- Gate extended: RW_COMMITS gains 5ce5f3a7; check 2's origin/main rule covers it; header comments updated.

## STOPs
None.

Counts: Critical 0, Important 0, Minor 0.
