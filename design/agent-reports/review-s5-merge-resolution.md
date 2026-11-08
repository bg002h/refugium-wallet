# Review: S5 main-merge resolution 1ea098c (Sonnet reviewer, medium)

Scope: `git show --cc 1ea098c`, diffs vs both parents, 39c1e13 closes. Not re-reviewed: the S5 fix.

## Findings

No Critical, no Important.

### What I checked
- `git show --cc 1ea098c -- crates` prints no combined hunks: no textual conflict was resolved in any crates file except by taking a whole side.
- Against the merge base 9edc220, main (^2) changed only 3 non-design files outside scripts: .github/workflows/ci.yml, ci/run-decision.sh, crates/mr-gui/tests/launcher_windows.rs. The merge result is byte-identical to main for ci.yml, ci/run-decision.sh and all scripts/*. Only launcher_windows.rs differs. Nothing from main was lost or reverted outside it.
- design/: the four files that differ from main (FOLLOWUPS.md, SPEC_ui_refugium_wallet.md, SPEC_w14s2_s4_create.md, SPEC_w14s2_s5_seeds.md) are S5-branch edits. FOLLOWUPS.md has every `## ` heading and every distinct line of both parents (comm -23 of each parent against the merge is empty); no duplicate headings.
- rw#81 coverage. Its filter ran only inside `<root>\Temp`, roots = LOCALAPPDATA and APPDATA. Writers it named: gcc `cc*` and rustc `rustc*` (both take the temp dir from TMP/TEMP, as the architect report lines 26-44 cite GetTempPath2W) and `write_shapes` (crates/refugium-view/src/create/run.rs:74-86, `std::env::temp_dir().join("refugium-shapes-<pid>-<n>.txt")`). All three write under `temp_dir()`. That is the real `%LOCALAPPDATA%\Temp` on the runner, which the merged file skips whole (`FOREIGN_SUBTREES`, launcher_windows.rs:111, applied at :56-61), and if TMP points elsewhere the pre-existing `starts_with(temp_dir())` skip (:57) covers it. So none of the three is newly uncaught.
- The merged file: the S5 `KnownFolders(BTreeMap)` shape, `skipped(p)` as an associated fn, and `foreign_subtrees_are_exact` (:693-708) are consistent; no remnant of `foreign_temp_writer`, `snapshot_of`, `fake_root` or the two guard tests (grep confirmed only FOREIGN_SUBTREES items). No half-merged code.
- 39c1e13: the three closes (tempfix-wd-m1..m3) describe only the by-name filter (`only` check, rustc subtree, case sensitivity). All three are moot after the removal; the wording is correct. m3 is in fact better than moot (FOREIGN_SUBTREES is case-insensitive). No other FOLLOWUPS entry references the filter or rw#81's helpers.

## Minor
- M1: The rule also lost what rw#81 still caught: a launcher write to a non-writer-named file in `%LOCALAPPDATA%\Temp` (and `%APPDATA%\Temp`, now flagged rather than filtered, which is stricter, fine). The launcher's own temp is redirected (TMP/TEMP/USERPROFILE into `watched`), so such a write needs an explicit Known Folder call; the architect accepted this. No fix; record only. Can a test false-PASS here? Only for that explicit-Known-Folder-into-Temp case, by ruling.
- M2: The `Temp` plant (d6c7a4b) and PowerShell plant RED procedure from the architect report was not re-run for the merged file; CI 42458988869 is green with no plant, which shows no false FAIL, not that the guard can fail. The unchanged S5 review covered the PowerShell plant; not re-reviewed per brief.

## Nit
- N1: The merge message says the rw#81 unit tests were dropped; they went with the filter. The two guard tests' intent ("still flags a launcher write in the real folders") has no replacement for the non-skipped roots (e.g. a write to `localappdata\shader-cache.bin`); `foreign_subtrees_are_exact` pins the skip predicate's negative cases but nothing exercises `changed_since` flagging. Optional follow-up.

C / I / M / N: 0 / 0 / 2 / 1
