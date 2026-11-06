**⚠** r3: 0C/3I/3M/1N

# Review r3 (final) of the S4 plan, head 90efcebf (Sonnet reviewer, medium)

## Run-what-you-print (so far; appended as run)
| Command | Printed at | Expected | Actual | ok |
|---|---|---|---|---|
| gate `static` in nix form | plan 88-89, 490 | RESULT 0 | RESULT: 0 failure(s) (11 s) | ok |
| spec-gate after G9's pointer insert + perl re-point (scratch worktree) | plan 268-275 | failures 0 | `cites 24, W 16, U 12, mr rows 34, failures 0`; perl moved exactly 16 cites | ok (note M-1: plan says "32 mr rows") |
| `nextest ... --test create_round -E 'test(=create_page_heads)'` (1 test) | plan 241-243 form | `1 tests run: 1 passed` | `1 test run: 1 passed, 104 skipped` | FINDING I-1 |
| existing 6 gui tests incl. 3 goldens, in nix | gate part 5 | `6 tests run: 6 passed` | `6 tests run: 6 passed, 240 skipped` | ok |
| `cargo nextest run --locked -p mr-gui --test screenshots -j 8`, OUTSIDE nix, own target dir | plan 257-261 (golden form) | `3 tests run: 3 passed` | `3 tests run: 3 passed, 0 skipped` (goldens do not depend on nix) | ok |
| existing view `create_page_heads` filter | plan 267 form | `1 test run: 1 passed` | `1 test run: 1 passed` | ok (this is the singular form the plan itself uses at 267) |
| G9 perl re-point + pointer-line insert, then spec gate | plan 268-275 | failures 0 | 16 lines changed; `failures 0` | ok |
| `red G6` (3 stub rows, original gate) | plan 241-243 | `3 tests run: 0 passed, 3 failed` | `ok RED G6: 3 rows run, all fail` | ok |
| `red G3a` (1 stub row, original gate) | plan 241-243, gate `run_group` | `1 tests run: 0 passed, 1 failed` | `FAIL RED G3a: expected '1 tests run: 0 passed, 1 failed'` (nextest prints `1 test run: 0 passed, 1 failed`) | FINDING I-1 |
| `red G3a` with the I-1 fix | (fix) | ok | `ok   RED G3a: 1 rows run, all fail` | fix runs |
| clippy `-D warnings` with a new support file mounted as the natural way (`mod support;` + new file in `support/`) | plan 100-105 | clean | `error: constant RECORDS is never used` (+ REC0, REC1, CARD, PLATE0 ... never used) | FINDING I-2 |
| clippy with the I-2 mount | (fix) | clean | `Finished` | fix runs |
| `bash ci/code-docs-check.sh` | plan 74-75 | "fails on this tree today" | `code-docs check: ok (225 code files, 389 docs files, 24 listed as code)` | stale; already filed as `s4-plan-r1-m1-step-p-stale`, not re-reported |
| `scripts/deny.sh --self-test`, `codec-check.sh`, `codec-check.sh --self-test`, `check-unwrap-deny.sh`, `ci/run-decision-test.sh` (nix) | plan 515-517 | pass | all rc=0 | ok |
| not run | | | `cargo nextest run --workspace` and both clippy targets, `fmt`, `--doc` (full CI on an unbuilt head is the build's job); xvfb, regtest, Windows (gate says CI) | n/a |

Also checked: mr's refusal of a 21-person multi ("invalid threshold 11-of-21; maximum size is 20") is pre-empted (a multi needs one seed per seat, gate item 10 caps seeds at 16); names `a<U+200B>b` and `a<U+2028>b` mint through `mr create`, `a<U+0085>b` is refused as a control character (matches E10's legs); an outer-NBSP name is trimmed by `str::trim` (item 3).

## Findings

### I-1 [pre-existing] G3a's RED/GREEN proof cannot pass as printed: nextest prints "1 test run" for one row
Where: plan 241-243 ("`<n> tests run: 0 passed, <n> failed`", "`<n> tests run: <n> passed`") and `scripts/plan-w14s2-s4-gate.sh` `run_group` (the two `grep -q "$want tests run:` lines). G3a has exactly one row (`s4_refuge_name_refusals`), so n = 1. Run: nextest prints `Summary ... 1 test run: 0 passed, 1 failed` and `1 test run: 1 passed`; the gate's `red G3a` printed `FAIL RED G3a: expected '1 tests run: 0 passed, 1 failed'` and `green` would fail the same way at its G3a step, so the full-CI gate can never be green. The plan itself uses the singular at line 268 (`1 test run: 1 passed`).
Fix 1, plan line 242, replace "RED expects `<n> tests run: 0 passed, <n> failed`; GREEN expects `<n> tests run: <n> passed`." with: "RED expects `<n> tests run: 0 passed, <n> failed`; GREEN expects `<n> tests run: <n> passed`; for the one-row group G3a nextest prints `1 test run:` (singular) in both."
Fix 2, gate `run_group`: after `want=$(wc -w <<<"$names")` add `local runs="$want tests"; [ "$want" = 1 ] && runs="1 test"   # nextest prints "1 test run:" for one test`; replace `grep -q "$want tests run: 0 passed, $want failed" "$log"` with `grep -q "$runs run: 0 passed, $want failed" "$log"` and `grep -q "$want tests run: $want passed" "$log"` with `grep -q "$runs run: $want passed" "$log"` (leave the `bad` message strings as they are). Diff saved at /scratch/cache/w14s2-s4-r3/gate-fix.diff. Run: `red G3a` -> `ok   RED G3a: 1 rows run, all fail`; `red G6` -> `ok   RED G6: 3 rows run, all fail`. (GREEN branch uses the same variable; its grep text was checked against a real `1 test run: 1 passed` log.)

### I-2 [pre-existing] How the support records file is mounted is left to the implementer, and the natural choice fails clippy `-D warnings`
Where: plan 100-107 ("one support file `crates/refugium-view/tests/support/menu_records.rs`") and the gate's records check. The file sits in `tests/support/`, whose `mod.rs` is shared by `create_round.rs` (mounted with `#[allow(dead_code)]`), `mr_api_smoke.rs` and `restore_check.rs` (mounted bare). Mounting it from `support/mod.rs` (`pub mod menu_records;`) or via `mod support;` in `create_menu.rs` without `#[allow(dead_code)]` makes `cargo clippy --locked --workspace --all-targets -- -D warnings` fail with `constant ... is never used` (run: errors for `RECORDS`, `REC0`, `REC1`, `CARD`, `PLATE0` ...). Both choices look right to a Sonnet implementer; the failure shows only at the final CI gate (G9).
Fix, plan line 107 after "...unless a row gives its own.": add "The records file is mounted by `create_menu.rs` alone, directly under its crate header: `#[allow(dead_code)]`, then `#[path = \"support/menu_records.rs\"]`, then `mod menu_records;`. `support/mod.rs` is not edited and `create_menu.rs` does not declare `mod support;`." Run in a scratch tree (a `//!` header on `create_menu.rs`, stub file with one entry): `cargo clippy --locked -p refugium-view --all-targets -- -D warnings` -> `Finished`. The records file keeps the `("<word>", <j>, "<record>"),` entry form; the gate regex reads it either way.

### I-3 [pre-existing] G9 names a "mutation gate" nowhere defined
Where: plan 68 (phase table, G9: "SPEC_ui pointer line, FOLLOWUPS closure, mutation gate, full CI"). Nothing else in the plan, the gate or `ci/` defines it (no command, scope or pass rule; this repo's CI has no cargo-mutants; part 5 lists only the `--self-test` runs; the per-GREEN planted mutants are a separate, defined step). The build does change production Rust, and a prior wallet build report (whole-diff-wallet68-s2) cites "the mutation gate's 0 missed" from cargo-mutants, so an implementer may run `cargo mutants` with a scope and threshold of their own choosing, or skip it. Design question (needs the coordinator's choice, then exact text): either (a) delete ", mutation gate" from line 68 (the planted mutants of "Implementer protocol" and part 5's self-tests are the plan's mutation coverage), or (b) print the command, the scope (crates and files) and the pass rule for G9.

### M-1 [pre-existing] stale count: plan 15-16 says `32 mr rows`; the spec now has rows S4-M22 and S4-M22b and the gate prints `mr rows 34` (checked: `cites 24, W 16, U 12, mr rows 34, failures 0`). Fix: "34 mr rows".
### M-2 [pre-existing] `CHANGELOG.md:8` says the wallet links mr-codec at `d954848b`; S0 makes it false and the "What the build changes" list (plan 22-28) does not name the CHANGELOG. Fix: add to S0 "and `CHANGELOG.md` line 8 (`d954848b` -> `93643997`)", or file it as parked.
### M-3 [pre-existing] RED commits already edit `create/mod.rs` (the `mod menu;` line and the `entry` stub) above line 1006, so the spec's `mod.rs:1006 "fn token"` cite breaks at the RED commit; the plan re-points only "each such GREEN" (plan 272-275). Fails closed at the next gate run. Fix: "Each RED or GREEN that moves ..." .

### N-1 [pre-existing] The printed RED command (plan 241) has no `--no-fail-fast`, the gate's has; with 24 threads and stub panics all rows still finish (6 of 6 observed), so only a loaded machine could differ. Add `--no-fail-fast` to the printed command.

## Not findings (checked)
Gate item 13 fixture (M22/M22b arithmetic 7+7+7+7+5 = 33, 7+7+7+7+4 = 32, the 4,321-block second refuge = 28 seats, no item 11); Secondary-heir date fixture (clock 1,788,264,000 = 2026-09-01 12:00 UTC, +457 d = 2027-12-02, 2028-01-01 = 1,830,297,600, 39,321,000 s offsets); FILTER counts sum 47 = 42 + 5; golden form passes inside and outside nix; `static` red proofs all pass; the E1-E11 old texts all present. Step order: each RED row reaches a stub of its own group's items (the earlier group supplies what it reads); no row fails at RED for a later group's missing fixture. The mr refusals reachable from the create request (4,096 paths, equal shapes, 32 seats, short delay, 20-key multi, same seed in one multi, names, 455 days) are each pre-empted by a gate item or a pinned row. Row 2's E5 sentence and the E6/E9/E11 texts are coherent in every case they reach (E5's no-letter-to-pick case is filed as `s4-plan-r1-m12-e5-leg-fixture`).

Design concerns (ungraded): the plan's RED proof cannot see the panic text (filed `s4-plan-r1-m5-red-reason`); "mutation gate" scope as in I-3.

Fold accounting: all 3 I and 3 M from the r1 fold's (eada18f, Haiku folder applying Opus analyst medium architect's edits) surroundings are untouched code or text from the original draft; 0 of this round's C/I/M/N come from the r2 filing commit 90efcebf (FOLLOWUPS lines only) and 0 from the fold's new edits. All [pre-existing] (Sonnet author, medium).

r3: 0C/3I/3M/1N
