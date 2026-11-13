# Build report: rw mr-codec pin bump to 3815bb4e

Source: design/FIX_mr_codec_pin_3815bb4e.md (head f5b3e53). Branch fix/mr-codec-pin-3815bb4e. Logs: /scratch/cache/rw-pin-3815bb4e/build-logs/.

## RED (commit 2ace056)
Both rows applied from red-row-1.diff and red-row-2.diff; both FAIL for the stated reason:
- `FAIL [   0.036s] (1/1) refugium-view::create_round step5_verify_line_glosses_seeds_you_hold`, panic create_round.rs:6516:5; `Summary [   0.036s] 1 test run: 0 passed, 1 failed, 124 skipped`
- `FAIL [   0.039s] (1/1) refugium-view::create_menu s4_advanced_classic_refuge_warns_repeated_rows`, panic create_menu.rs:7242:5, left: 0 right: 1; `Summary [   0.039s] 1 test run: 0 passed, 1 failed, 104 skipped`

## GREEN (commit 3ebb223)
Three Cargo.toml lines, `cargo update -p mr-codec` (removed 32dab049, added 3815bb4e, one package locked). `git diff --numstat`: `1 1 Cargo.lock`, `3 3 Cargo.toml`; the diff equals bump.patch (only the a/b versus i/w path-prefix header lines differ). Both rows PASS:
- `PASS [   0.045s] (1/1) refugium-view::create_round step5_verify_line_glosses_seeds_you_hold`, `Summary ... 1 passed, 124 skipped`
- `PASS [   0.038s] (1/1) refugium-view::create_menu s4_advanced_classic_refuge_warns_repeated_rows`, `Summary ... 1 passed, 104 skipped`
Section 7's eleven FOLLOWUPS entries appended (87 lines copied verbatim); the duplicate-heading check prints what it printed before (nothing). No rw production code changed.

## Gate (13 commands, on the GREEN head, each to its own file; script /scratch/cache/rw-pin-3815bb4e/build-gate.sh)
All 13 exit 0 (gate-rc.txt).
- 1 workspace nextest: `1086 tests run: 1086 passed (1 slow), 16 skipped`
- 2 mr-gui sitting nextest: `341 tests run: 341 passed (1 slow), 15 skipped`
- 3 doc tests, 4 and 5 clippy, 6 fmt, 7 to 10 codec-check and sitting-feature-check (with self-tests), 11 code-docs-check: rc 0
- 12 `regtest: Core 310100: 17 of 17 rows passed`
- 13 `regtest: Core 260000: 3 of 3 rows passed`
These match the document's section 6 figures. No bitcoind of mine is left running (the two present, /usr/bin/bitcoind and the signet daemon, predate this build).

## Left to CI
Windows (windows-gnu clippy and nextest), the xvfb job, cargo-deny, the Nix package builds.

## STOPs
None.

0 Critical, 0 Important, 0 Minor
