# Build report: rw regtest harness port-race fix

PR: https://github.com/bg002h/refugium-wallet/pull/117 (draft)
Base: origin/main 15ee41aa6330dc33719688005d1f44efb8c7a407 (fetched twice, unmoved at the final gate; no merge needed).
Code head (gated): 43e4d407b46795b6c374386ee0928b50d5678b98. The head containing this report is one commit later (report only).
Head contains main commit 15ee41a (PR 115 merge). PR 116 had not landed on origin/main at the last fetch.

## RED / GREEN (same collbin wrapper, one forced collision per run)
- refugium-view, regtest_amount_strings_accepted, base: FAIL [1.011s] "Could not locate RPC credentials" (mod.rs:114).
- refugium-view, same row, fix.patch applied cleanly (git apply, no context shift): PASS [9.468s].
- refugium-node (twin, crates/refugium-node/tests/regtest_node.rs), row regtest_core31_checks_pass, base: FAIL [1.081s] "Could not locate RPC credentials".
- refugium-node, same row, twin fix: PASS [2.209s].
- Twin fix: start() retries up to 5 times with fresh dir and ports; try_launch waits for the cookie or an early child exit, then bitcoin-cli; launch() (the restart row) asserts try_launch. Same shape as the view patch; no new dependency.
- Logs: /scratch/cache/rw-regtest-port-race-logs/ (row-view.sh, row-node.sh, red-*/green-*.log).

## Gate on the code head (each captured once; gate-results.txt, gate.sh in the logs dir)
- fmt: exit 0
- scripts/regtest.sh Core 31.1: "regtest: Core 310100: 17 of 17 rows passed" (nextest 17 run, 17 passed, 23.2 s)
- scripts/regtest.sh Core 26.0: "regtest: Core 260000: 3 of 3 rows passed"
- clippy refugium-node/view with test-regtest: exit 0
- no release graph enables test-regtest (cargo tree): exit 0; Cargo.toml git-grep check: no match (pass)
- nextest --workspace --all-targets: 1097 run, 1097 passed (2 slow), 20 skipped
- nextest mr-gui --features sitting: 348 run, 348 passed (4 slow), 19 skipped
- doc tests: exit 0
- clippy workspace, mr-gui sitting, windows-gnu: all exit 0
- deny --self-test, codec-check, codec-check --self-test, sitting-feature-check (+self-test), check-unwrap-deny, plant-target test, run-decision-test, code-docs-check: all exit 0

## NOT RUN
- windows job (nextest on x86_64-pc-windows-gnu; runs on push to main, not on this PR) and real-windows xvfb job: need CI runners (wine/Xvfb); the windows-gnu clippy leg did run.
- g13 reproducibility workflow: workflow_dispatch only.
- Run-decision job: its test (ci/run-decision-test.sh) ran.

## Notes
- No FOLLOWUPS entry, no CHANGELOG entry (test code only; no repo check demanded one).
- Observation, not a decision: the ordinary-run evidence is one full run per Core (17 rows 23.2 s), not a repeated-load run; the triage's 36-run loaded series was the fixed-code stress evidence.
- No STOPs.

Critical 0, Important 0, Minor 0, Notes 2.
