# Whole-diff review r5: fix-ci-skip after the merge of origin/main

- Head reviewed: 17bd2b6308ec64e32fd53af85d001340b89656a2 (branch fix/ci-skip-redundant-runs, PR 33)
- Scope: 5fc52eb..HEAD minus main-side content: the merge 084b485's resolutions, 86bd574, 3e0ba20, d6ffd80.
- Counts: **0 C / 0 I / 3 M / 1 N**
- Verdict: correct to merge.

## What I checked

- Merge resolution of ci.yml: the +/- lines of `git diff 5fc52eb HEAD -- ci.yml` are identical to those
  of `git diff <merge-base> origin/main -- ci.yml` (32 lines, `diff` reports same). So the merge applied
  exactly main's changes and dropped nothing of PR 33's.
- (1) g13.yml assumptions: no code path in ci.yml, run-decision.sh, run-decision-test.sh or
  code-docs-check.sh still depends on g13.yml's triggers or a g13 run-decision job. ci.yml's decide job
  passes `RD_WORKFLOW_FILE: ci.yml`; run-decision.sh has no g13-specific logic (g13 appears only in
  comments, M2). Check 4 now loops over ci.yml only, which still has both push and pull_request path
  lists, so `want` (each listed file twice) is still correct and the check does not pass vacuously; the
  test case "ci.yml's path filter re-includes an unlisted file" still exercises it. The removed g13 test
  case tested a file that no longer has path filters, so its removal loses no coverage.
- (2) readme skip: the regex skips only a whole line `readme = "<no quotes>"` in a `*.toml` file;
  `package.readme = ...`, `readme.workspace = true`, a trailing comment, or anything else is still
  flagged (fail closed). The only tracked match is third_party/accesskit_atspi_common/Cargo.toml:25.
  No `.rs` file uses `include_str!`, `include_bytes!` or `CARGO_PKG_README` (git grep: none), and no CI
  script checksums third_party/, so the skipped key hides no read today.
  Test strength: case 1 relies on docs/guide/GUIDE.md being a tracked docs file (it is, set up at
  run-decision-test.sh:257), so removing the skip makes the basename grep hit `readme = "GUIDE.md"` and
  case 1 fails. Widening the skip to every .toml line hides `# see GUIDE.md` and case 2 fails (its
  expected text is the comment line). Both tests can fail. Narrower widenings are not pinned (M3).
- (3) Reworded comments (3e0ba20): each still names the STOP and its decision (walk1 IM STOP 1; D23-6
  STOP 1 option A; D23-6 STOP 2 option A; D23-8 STOP 1 and the D23-8 STOPs decision). No meaning lost;
  one id is now ambiguous (N1).
- (4) Docs-push skip: the only new skip surface is that a bare `.toml` readme key no longer forces its
  .md onto CODE_DOCS. A docs-only change to third_party/accesskit_atspi_common/README.md skips CI; cargo
  build/check/clippy/nextest and cargo-deny do not read it, and CI runs no package/publish. No path that
  lets a change to a CI-relevant (non-docs) file skip was introduced: run-decision.sh's docs test and
  the path filters are unchanged by these commits.

## Critical

None.

## Important

None.

## Minor

- M1 .github/workflows/ci.yml:145-147: the decide job's (PR 33's own) "Remove read-only G-13 stores"
  step keeps the old comment ("The Linux jobs share this runner's workspace, and a stopped G-13 run can
  leave ... (see g13.yml)"), while the merge took main's new wording for the other four jobs. Comment
  only; stale since G-13 has its own runner.
- M2 ci/run-decision.sh:2-3,30: header still says "a CI or G-13 run", "ci.yml and g13.yml call it from
  their 'run decision' job" and "RD_WORKFLOW_FILE (ci.yml or g13.yml)"; g13.yml no longer calls it.
  Comment only, no behaviour.
- M3 ci/run-decision-test.sh:303-311: the two new cases do not pin the `*.toml` file condition or the
  line anchor: a skip widened to any file type, or to a commented `# readme = "X.md"`, passes both. The
  mutations the brief names (remove skip; skip every .toml line) are caught.

## Nit

- N1 crates/mr-gui/tests/round_screens.rs:1056: "(D23-8 STOP 1)" replaced a path to
  gui-d23-8-stop-1.md, but D23-8 also has a fold STOP 1 (gui-d23-8-fold-stop-1.md); the id alone is
  ambiguous.
