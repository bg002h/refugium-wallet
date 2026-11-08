**⚠ STOPPED: fix is GREEN for the named race but Windows is not green; a second foreign writer needs a decision.**

# fix-launcher-windows-temp-race (S5, rw#83)

## Done
- Fix commit b544286f26dc0557a7bbc579e698b8c1c5229244 (crates/mr-gui/tests/launcher_windows.rs): `KnownFolders::changed_since` now drops files whose name is exactly `refugium-shapes-<digits>-<digits>.txt` (fn `is_foreign_shapes_file`), plus unit test `foreign_shapes_filter_is_exact` (PASS on Windows, run 42442917360). Every caller goes through `assert_nothing_written` -> `changed_since`, so all 5 tests are covered. Guarantee kept: the child runs with TEMP/TMP redirected into the watched tree, so a shapes file it wrote would land there and be caught by `walk`; any other new/changed file in the real folders still fails.
- RED, natural: run 42436237840 (unmodified bff972e8) failed with `...NetworkService\AppData\Local\Temp\refugium-shapes-22124-139.txt` (controller).
- RED, planted: scratch commit d6c7a4b writes `%LOCALAPPDATA%\Temp\refugium-shapes-4000000-0.txt` before each child run; run 42436579419 failed all 5 launcher_windows tests listing `refugium-shapes-14520-142.txt` and `refugium-shapes-4000000-0.txt`.
- GREEN (shapes part): run 42442917360 (fix + plant): no refugium-shapes file appears in any failure message; filter test passes.
- Linux: fmt clean; clippy -p mr-gui --all-targets -D warnings clean; full nextest -j 8 in nix develop: 802 passed, 15 skipped (/scratch/cache/nextest-s5-temp.log). Windows-target clippy not runnable locally (no mingw); CI windows job compiled it.

## Blocker (STOP, decision needed)
Run 42442917360 windows job still FAILS 5 launcher_windows tests, now with a different foreign file:
`C:\WINDOWS\ServiceProfiles\NetworkService\AppData\Local\Microsoft\PowerShell\StartupProfileData-NonInteractive`
(written ~04:23:54, at the same instant for all five tests). Neither mr-gui nor refugium-view references PowerShell (grep), only ci.yml does; this is another process on the shared self-hosted runner (a concurrent job/step using powershell) running as NetworkService. Same race class, different name. Options for the coordinator: (a) also ignore `Microsoft\PowerShell\StartupProfileData-*` under the real folders (narrow, but a new named exclusion); (b) add a general rule (e.g. ignore files whose mtime is outside the window the child ran, but that needs the child's start/end times and weakens detection of a slow writer); (c) run launcher_windows with the concurrent jobs serialized. I did not choose; this is a product/test-policy point.

## State
- Branch head after dropping the plant: see final sha below (test file equals fix commit minus plant). FOLLOWUP left `deferred-minor` (not closed, since Windows is not green).
- No green Windows run yet.

Counts: 0 Critical, 1 Important, 0 Minor
