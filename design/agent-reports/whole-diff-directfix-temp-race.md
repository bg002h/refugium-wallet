# Whole-diff review: rw#81 launcher Windows real-Temp race (head 2f90137), Sonnet slice

No Critical, no Important. Verdict: the guard cannot report a false PASS for any launcher write that a launcher plausibly makes.

Method: the Windows-only file (`#![cfg(windows)]`) was checked from code. `cargo check --tests --target x86_64-pc-windows-gnu` failed to build in this environment (not investigated; CI run 42421458309 already covers Windows). I extracted lines 40-154 (filter, KnownFolders) and the two guard tests (721-774) into a standalone Linux test binary, 2 tests, with CARGO_TARGET_TMPDIR set. Unmutated: both pass. Scratch worktree removed.

## (1) Name filters
- `cc`: first path component only. It needs a 6-character alphanumeric stem and a suffix of exactly "", ".cdtor.c" or ".cdtor.o". `ccshort` (5 chars) is flagged. Matches the printed text.
- `rustc`: the first component must be `rustc` plus 6 alphanumerics, and everything below it is ignored (no `only`). Intended. A file named `rustcXXXXXX` directly under Temp also matches. Fine.
- `refugium-shapes-<digits>-<digits>.txt`: top level only, both parts digits. `refugium-shapes-x-0.txt` is flagged.
- A launcher write matches only if it deliberately uses one of these shapes. The launcher does not call `write_shapes`; it is used only by the create flow in refugium-view. The sandbox also sets TEMP and TMP (line 194-195). One residual blind spot: a launcher/child that ignored TEMP and ran the create flow would hit the `refugium-shapes` name and pass. It is not a launcher path, so it is not an issue.

## (2) Scope
`skipped` strips the prefix `<root>\Temp` for each root (LOCALAPPDATA, APPDATA) and calls the filter on the remainder. Elsewhere only the `skip` paths apply. The `shader-cache.bin` row in the guard test shows this.

## (3) Mutation (run on the extracted harness)
- A: skip everything under Temp (`.is_ok_and(foreign_temp_writer)` replaced by `.is_ok()`): `guard_still_flags_a_launcher_write_in_the_real_folders` FAILED, `left: 1, right: 5`.
- B: `foreign_temp_writer` always returns true: same test FAILED, `left: 1, right: 5`.
- C: length check removed from `six`: same test FAILED, `left: 4, right: 5`.
- D: `only` forced to true: both tests PASS, so the mutant survives (see M1).

## (4) Remaining race sources
- Real folders other than Temp (other subdirs of LOCALAPPDATA/APPDATA) are still unfiltered. A foreign writer there could still flake the test; this was not seen in the RED run.
- gcc's other scratch suffixes (`.s`, `.res`, `.ld`) are not matched, but the builds finish before tests run. Not reached by the evidence.
- No other test in the workspace writes to the real Temp (grep: only `write_shapes` uses `temp_dir()`).

## Minors
- M1: the `only` guard (nested `ccAbC123\x`, `refugium-shapes-1-2.txt\x`) is untested; mutant D survives. Fix: add the rows `Temp\ccAbC123\f` and `Temp\refugium-shapes-1-2.txt\f` to the "flags" test, and change the expected count to 7.
- M2: the `rustc` match ignores everything beneath it, so a launcher file under a directory named `rustcXXXXXX` would be ignored. Implausible.
- M3: the filter is case-sensitive, and Windows paths are case-insensitive. A writer using `CC...` would be flagged (fails safe).

C / I / M / N
0 / 0 / 3 / 0
