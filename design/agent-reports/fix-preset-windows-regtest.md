# Fix report: PR #87 Windows tests and regtest failure (CI run 42545642476, head 629ed8f4)

## 1. Windows: confirmed CRLF checkout, fixed (test-only)

Hypothesis verified. RED on Linux with the three input files converted to CRLF (`sed -i 's/$/\r/'` on
`crates/mr-gui/ui/round/create.slint`, `design/SPEC_ui_refugium_wallet.md`, `design/SPEC_preset_multi_role.md`):

- `mr-gui::create_round_behaviour pm_step2_multi_role_on_screen`: FAIL, panicked at create_round_behaviour.rs:3152:52 (same line as CI).
- `refugium-view::create_round pmp_texts_in_spec_ui`: FAIL, `PT-1: not a text block of SPEC_ui` (same as CI).
- `refugium-view::create_round pm_request_values` (reads SPEC_preset_multi_role.md): PASS under CRLF (`lines()` and `trim()` absorb `\r`; the `"\n```"` search still matches). Unchanged.

GREEN (same CRLF inputs) after `.replace("\r\n", "\n")` on the read string in the first two readers: all three pass.
CRLF files then restored with `git checkout`; only the two test files changed.

Other Preset-added readers (`git diff origin/main...HEAD -- crates`, read_to_string): exactly three, the ones above
(create_round_behaviour.rs create.slint reader; create_round.rs SPEC_ui reader in pmp_texts_in_spec_ui; create_round.rs pm_mr_row).
Only the first two were fixed. The pre-existing `spec_folded` (line ~2537) folds whitespace and is CRLF-safe.

## 2. regtest: not a Preset defect (flaky runner/environment)

- Local `scripts/regtest.sh` on Core 31.1.0 (bin from ~/.cache/bitcoin-core, tarball fetched earlier by get-core.sh, not the signet service):
  `regtest: Core 310100: 16 of 16 rows passed`, no FAIL lines. Signet bitcoind untouched.
- Same sha 629ed8f4, earlier run 42544899094 (01:18): regtest passed, 16 of 16 and 3 of 3. Run 42545642476 (01:27) failed in 41 s.
  Only change between them: the merge base (main moved to 87597167 by a doc-only PR) and the PR merge commit.
- The same job also failed on unrelated heads: main push 42528153615 (2c5f8c75, 40 s), PR run 42536203681 (plan/w14s4-pe2, 44 s);
  all three failures on runner refugium-wallet-ci-linux-3, each in about 40 s, with the windows job running at the same time.
- The log output shows only `nextest exited 101` with no `FAIL` line, so the log (kept on the runner) is needed for the cause.
  Unproven hypothesis: `free_port()` in crates/refugium-node/tests/regtest_node.rs binds port 0 then releases it (TOCTOU), and
  the runner runs other jobs at once. Not verified. CI not changed.
- Suggested follow-up for the coordinator: re-run the regtest job; read `target/regtest-310100.log` on the runner if it fails again.

## Gate (local, PATH=$HOME/.cargo/bin first, --locked)

- cargo fmt --all --check: pass
- cargo nextest run --workspace --all-targets --no-fail-fast: 838 passed, 15 skipped
- cargo clippy --workspace --all-targets -D warnings: pass
- clippy for x86_64-pc-windows-gnu: NOT run locally (no mingw gcc here; the change is two `.replace` calls in tests, no platform code). The Windows CI job covers it.

Counts: Critical 0, Important 0, Minor 1 (regtest flake cause unproven).
