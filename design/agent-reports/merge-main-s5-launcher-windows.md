# Merge origin/main into build/w14s2-s5 (rw#83): launcher_windows conflict

Merge commit 1ea098ca2fa8a3eab14baefac5829114e86451b2 (pushed). No STOP.

## Resolution
- crates/mr-gui/tests/launcher_windows.rs: took this branch's whole file (architect ruling). Main's
  by-name filter (`foreign_temp_writer`, the `KnownFolders` struct with roots/skip/files, `snapshot_of`,
  `fake_root` and the two `guard_*` tests) is dropped. gcc `cc*`, rustc `rustc*` and
  `write_shapes` all write under the real %LOCALAPPDATA%\Temp (Windows temp dir), which the ruling skips
  by whole component, so the filter is subsumed; main's two tests assert that a write at
  `Temp\launcher-cache.bin` etc. is flagged, which the ruling makes false, so they were not kept.
  Main's filter also applied under `<APPDATA>\Temp`; no named writer uses that path, and the ruling's
  `foreign_subtrees_are_exact` asserts it is not skipped.
- design/FOLLOWUPS.md: markers removed, both sides' entries kept verbatim. Main did not close
  `launcher-windows-real-temp-race`, so no merged Status was needed. Note: main's
  `tempfix-wd-m1-only-untested`, `-m2-rustc-subtree`, `-m3-case-sensitive` (deferred-minor) now refer to
  the removed filter and are moot; kept per the rule, for the coordinator to close.

## Gates
- cargo fmt --check: clean. clippy -p mr-gui --all-targets -D warnings (nix develop): clean.
- nextest --workspace --locked -j 8 (nix develop): 802 run, 802 passed, 15 skipped.

## CI (workflow_dispatch run 42458988869, head 1ea098ca): success
- run decision: success
- real windows (Xvfb): success
- deny, codec check, unwrap deny: success
- windows (nextest, clippy; x86_64-pc-windows-gnu): success
- linux (nextest, clippy, clippy windows-gnu, fmt): success
- regtest (Core 31.1 and 26.0): success

0 Critical, 0 Important, 0 Minor
