# fix/ci-skip-redundant-runs: merge origin/main (PR 33)

Implementer: Sonnet. Result: merge done and pushed, but the code-docs check
still fails (2 lines, one cause). **STOPPED per brief step 6; question below.**

## Conflicts

- `.github/workflows/g13.yml`: took main's version whole (`--theirs`).
- `design/FOLLOWUPS.md`: kept both sections whole, ours first, one blank line
  between, no markers (`grep` for markers: 0).
- No other conflicts (ci.yml auto-merged).

## Files changed outside the merge

- `ci/code-docs-check.sh`: workflow loop now ci.yml only; header and rule 4
  wording say ci.yml only.
- `ci/run-decision-test.sh`: copies ci.yml only into the throwaway repo; the
  case "g13.yml's path filter drops a listed file" (and its setup) removed.
  The ci.yml path-filter case stays. Its purpose was g13-only, so this is the
  one removal beyond pure edits; it asserted nothing about ci.yml.
- Comments only (no code): `crates/refugium-view/tests/receive.rs` (2, as
  briefed), `crates/mr-gui/tests/round_screens.rs` (2: gui-d23-8-stop-1.md,
  gui-d23-8-stops-decided.md), `Cargo.toml` line 53 (walk1-im-stop-1.md).
  The last three were flagged by the check beyond the brief's two; reworded
  the same way (STOP id instead of path).
- Not touched: stale mentions of g13.yml in comments of `ci/run-decision.sh`
  (lines 3, 30) and the test's comment; harmless.

## Gate (logs in /scratch/code/shibboleth/rw-fix-ci-skip-logs/)

- `bash ci/run-decision-test.sh`: "run-decision tests: 63 passed, 0 failed"
  (run-decision-test.log; exit 0).
- `bash ci/code-docs-check.sh` (the policy job's command, ci.yml line 334):
  FAILS, "code-docs check: 2 failure(s)" (code-docs-2.log). First run was 7
  failures (code-docs-1.log): 4 comment hits fixed above, 2 below, plus
  README.md.
- `actionlint .github/workflows/*.yml`: installed, exit 0, no output.
- `cargo check --locked -p refugium-view --tests`: Finished, exit 0.
- `git diff --check`: clean.

## STOP (question for the coordinator)

The remaining two failures are one line:
`third_party/accesskit_atspi_common/Cargo.toml:25: readme = "README.md"`.
The check reads it as naming `README.md` (basename) and
`third_party/accesskit_atspi_common/README.md`, both unlisted docs files.
This is a manifest field, not a comment, so brief step 6 says STOP rather
than reword or add to CODE_DOCS. Facts: the file exists in that directory;
the third_party crate came in with PR 4c9b537 (walk1), so this is a real
interaction between PR 33's check and main. A normal `cargo build` does not
read the readme file (only `cargo package`/publish does), so it is likely a
false positive. Options for the coordinator to decide: (a) the check ignores
a TOML `readme = "..."` key; (b) delete the `readme` line from the vendored
manifest (diverges from upstream); (c) list the two paths in CODE_DOCS (also
needs the ci.yml path-filter entries). Nothing done on any of these.

## Heads

Head before this report: 3e0ba20 (merge 084b485, ci edits 86bd574, comments
3e0ba20). The report commit is the branch tip; read it with `git rev-parse`.
PR not merged, not marked ready.

## STOP decision (a)

Coordinator chose option (a): `ci/code-docs-check.sh` rule 1 skips a hit only
when the file is `*.toml` and the line matches
`^[[:space:]]*readme[[:space:]]*=[[:space:]]*"[^"]*"[[:space:]]*$`; every other
.toml line is still checked. Commit d6ffd80. The vendored Cargo.toml and CODE_DOCS
are untouched. The test harness for the script is the code-docs section of
`ci/run-decision-test.sh`; two cases added (a .toml readme key is not flagged,
exit 0; a .toml comment naming the same unlisted .md is flagged, exit 1).

Gate (logs in /scratch/code/shibboleth/rw-fix-ci-skip-logs/):

- `bash ci/run-decision-test.sh`: "run-decision tests: 65 passed, 0 failed"
  (run-decision-test-2.log).
- `bash ci/code-docs-check.sh`: "code-docs check: ok (193 code files, 294 docs
  files, 11 listed as code)" (code-docs-3.log).
- `actionlint .github/workflows/*.yml`: exit 0, no output.
- `cargo check --locked -p refugium-view --tests`: exit 0.
- `git diff --check`: clean. (shellcheck is not installed; `bash -n` passes.)

Check-change commit: d6ffd80. The report commit that follows is the branch tip.
