# Review: S5 launcher_windows fix (bff972e..2e8f63f), Sonnet reviewer, medium

Answer: yes. All 5 tests still fail on a child write anywhere outside the redirected tree, except the two skipped subtrees.
Not run: Windows tests (argued from code). Fix is test-only; first-party mr-gui/src has no PowerShell reference and no temp_dir/LOCALAPPDATA use (grep).

Checks (launcher_windows.rs):
- Whole-component match: `under_foreign_subtree` (l.115-126) uses strip_prefix + components + zip over whole components; `Tempest`, `PowerShellX`, `Microsoft\x` rejected (test l.704-706). Not a string prefix.
- Case: ASCII-insensitive on three ASCII names; NTFS folding cannot make a differently named dir equal them. Over-skip impossible.
- `..`: paths come from read_dir joins, never contain ParentDir. Not reachable.
- Symlink/junction: scan (l.65-82) uses symlink_metadata; reparse points are not is_dir, so not followed. A skipped name that is a junction is skipped anyway; the child cannot gain write reach through it that it lacks otherwise.
- Skip applies to LOCALAPPDATA only (APPDATA still fully watched); `Temp\x` under another dir and `Roaming\Temp` are not skipped (l.707,708).
- Skipped subtree child could write: Temp: child TEMP/TMP/USERPROFILE are redirected (Sandbox::command l.146-170), so a GetTempPath2W write lands in `watched` and is caught by walk. Only an explicit Known-Folder join to LOCALAPPDATA\Temp escapes; no such code in mr-gui/src. PowerShell: not started (grep).
- RED gap: `diagnostic_from_a_terminal_and_from_explorer` calls `term.assert_nothing_written()` (l.686) and `explorer.assert_nothing_written()` (l.690). Both go through the same `KnownFolders::skipped`/`changed_since` filter and the watched walk. spawn_without_handles forwards the Command's envs (get_envs, l.390) and cwd, so the redirection holds. The plant did not fire there only because the plant was written by the test process/outside the child's reach, not because the check is absent; the filter is shared code, covered by the other 4 tests' RED/GREEN runs.
- `foreign_subtrees_are_exact` asserts enough for the matcher (positive: dir, below, case, PowerShell; negative: sibling prefixes, wrong parent, wrong root, direct file).

Findings
Critical: none. Important: none.
Minor
- M1: `foreign_subtrees_are_exact` omits `y(".../Local")` and `y(".../Local/Microsoft")` (rel shorter than entry; expected false for Microsoft, and for the root); add as asserts.
- M2: `skipped` re-reads LOCALAPPDATA and `temp_dir()` per directory entry; hoist once per snapshot (perf only).
- M3: pre-existing `p.starts_with(std::env::temp_dir())` skip is the test process's real Temp; if TEMP is not under LOCALAPPDATA\Temp (custom TEMP) it hides a different tree, which is harness-intended. Note only.
- M4 (secret handling, non-gating): none found.
Nit
- N1: the RED plant could not cover the explorer/terminal test; a comment there saying it shares `assert_nothing_written` would pre-empt the question.

Commits from the previous round's fix: this is the first review of these commits (author: Sonnet implementer, medium per brief); C0 I0 M3 N1 attributable to them.

0 C / 0 I / 3 M / 1 N
