# #57 combined spec r2 fold record

Author: Opus, medium effort, 2026-10-25. Brief `coordinator/briefs/combined-spec-r2-fold.md`
(Brian 2026-10-25: fix M-1/N-1). Folds `design/agent-reports/combined-spec-r2.md` in
d457d25 (base b302551).

## Applied

- M-1: spec item 8's "and the comments that name 922027fe to that commit" is now "and the
  two comments in `Cargo.toml` (L44 and L47) that name 922027fe". Checked: Cargo.toml L44
  ("master 922027fe (PR 104 ...)") and L47 ("workspace (922027fe)") are the two comments.
  FOLLOWUPS item 8 does not carry the phrase; unchanged.
- N-1: `scripts/spec-d24-e35-check.py` pins in the spec the header's "items P-25 to P-27;
  P-28 is ratified)", §4.1.1's "(Brian 2026-10-25; ratified 2026-10-25, Brian: ...", the
  test-chain parenthesis, item 8's "the two comments ... runs `cargo update -p mr-codec` (in
  `Cargo.lock` only mr-codec's `source` line changes)", item 8's "refugium-wallet has no
  `vendor/`; nothing is vendored (Brian 2026-10-25).", and the old M-1 wording's absence.
  Docstring updated to name them.

Note (not a STOP): with "to that commit" dropped as the fix words it, item 8 reads "sets
`rev` to <merge commit> ... and the two comments ... that name 922027fe"; the target for
the comments is carried by the shared "sets ... to", not restated.

## Checks (each run once, captured)

- e35 `--followups design/FOLLOWUPS.md`: rc=0, 133 ok, 0 FAIL.
- e31 `--followups design/FOLLOWUPS.md`: "PASS: 0 failed".
- spec-walk2-pr3 `--followups design/FOLLOWUPS.md`: rc=0, 0 FAIL.
- `ci/code-docs-check.sh`: "code-docs check: ok (214 code files, 361 docs files, 21 listed as code)".
- `ci/run-decision-test.sh`: "run-decision tests: 75 passed, 0 failed".

## Each revert alone fails e35 (SPEC= a mutated copy of the folded spec)

```
header back to P-25 to P-28: rc=1, 1 FAIL: FAIL spec text, r2 fold header P-28 ratified
§4.1.1 'ratified 2026-10-25, ' removed: rc=1, 1 FAIL: FAIL spec text, r2 fold §4.1.1 note ratified
M-1 parenthesis removed: rc=1, 1 FAIL: FAIL spec text, r2 fold §4.1.1 M-1 parenthesis
item 8 cargo update -> cargo vendor: rc=1, 1 FAIL: FAIL spec text, r2 fold item 8 the two comments
item 8 no-vendoring sentence removed: rc=1, 1 FAIL: FAIL spec text, r2 fold item 8 no vendoring
item 8 M-1 wording reverted: rc=1, 2 FAIL: FAIL spec text, r2 fold item 8 the two comments; FAIL spec text, r2 fold: item 8 does not retarget every comment naming 922027fe
```
