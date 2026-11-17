Claude Sonnet 5.5 (claude-sonnet-5-5), implementer, 2026-11-16

# Build: Build my own step 4 scroll height and overlapping texts

Branch fix/bmo-step4-scroll, base origin/main 2658f40, code commit 6a1b560e988de561cd899e5a6e8429fe98a0b7ea.
Architect report: /scratch/code/shibboleth/refugium-coordinator/coordinator/agent-reports/architect-bmo-tick-scroll.md.

## RED (only fix.diff's test hunks applied; log logs/red.log; 4 run, 0 passed, 4 failed)
- bmo_step4_tick_reachable_normal_window: create_menu_behaviour.rs:2062:37
- bmo_step4_tick_by_keyboard_normal_window: create_menu_behaviour.rs:2120:9
- bmo_step4_texts_do_not_overlap: create_menu_behaviour.rs:2156:5
- bmo_every_step_last_control_reachable: create_menu_behaviour.rs:2200:5
All four at the architect's lines.

## GREEN
Slint hunks applied; the diff vs origin/main equals fix.diff (compared as sorted line multisets with `index`, `diff --git`,
`---`, `+++` lines removed, since fix.diff lists the files in another order and uses i/ w/ prefixes). Six rows (the four plus
create_every_step_last_control_reachable, restore_every_step_last_control_reachable): 6 run, 6 passed.

## Install
`OK: mr-gui 0.1.0-alpha.1 (6a1b560e)` as mr-gui-bmo, sha 6a1b560e988de561cd899e5a6e8429fe98a0b7ea (logs/install.txt).
Done after commit and push of the branch (the install script fetches origin), so the commit message carries RED/GREEN but not
the gate rows; they are here and in the PR body.

## Gate (head 6a1b560e; logs in /scratch/cache/rw-bmo-scroll-build/logs/)
- cargo fmt --all --check: ok
- nextest --workspace --all-targets: 1131 passed, 20 skipped
- nextest -p mr-gui --features sitting --all-targets: 368 passed, 19 skipped
- cargo test --workspace --doc: ok
- clippy -D warnings: workspace all targets, mr-gui sitting, workspace x86_64-pc-windows-gnu: all ok
- ci/code-docs-check.sh, ci/run-decision-test.sh: ok
- ci.yml policy job: sitting-feature-check (+ --self-test), check-unwrap-deny, codec-check: ok. NOT run: deny.sh
  --self-test, codec-check --self-test, check-unwrap-deny-plant-target-test.sh.
- ci.yml regtest job: the "no release graph enables test-regtest" cargo tree check: ok. NOT run: the Core regtest runs.
- ci.yml xvfb job: scripts/xvfb-tests.sh: 13 passed. NOT run: w38-xvfb-diag.sh.
- NOT run: ci.yml windows job (native Windows), g13.yml (reproducibility build), and the other job steps above.
First attempt of six rows exited 127 (my wrapper ran `nice` on a shell function); rerun with nice inside nix, all rc=0.
Goldens: no screenshot golden failed, none changed (REFUGIUM_UPDATE_GOLDENS not used).

## Review class
review-class.sh prints D (tests/docs/evidence), "one scoped Sonnet review", because it does not count crates/mr-gui/ui/*.slint
as production code. The change alters layout of a holder-facing page (no text changes), so I suggest overriding upward by judgement.

## STOPs
None.

Counts: Critical 0, Important 0, Minor 0.
