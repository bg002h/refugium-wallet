**⚠ STOP: the benchmark cannot be run as the plan prints it, so there is no `BENCH due` line yet.** Details under "STOP".

## P1d (builder)

Head of code commits: `2d64e133356e70f74d7bd6a10799c4f1ced6b7e0` (the report commit follows it). Branch build/saveload-p1, pushed after every commit.

BENCH line: none. `slp1_kdf_benchmark` is written and committed (2d64e13) and compiles in the test profile
(`cargo nextest list --run-ignored only` lists it), but the plan's run command (`--cargo-profile release`) does not
compile `tests/save_file.rs`, see STOP. `KDF_FROZEN` stays `pending`; `slp1_kdf_frozen_values` stays RED.

### STOP: release build of tests/save_file.rs fails
`cargo nextest list --locked --cargo-profile release -p refugium-view --test save_file --run-ignored only` fails:
`E0432 unresolved import refugium_node::fake` at tests/save_file.rs:1210 (a P1b row's `use refugium_node::fake::ScriptedCore;`).
`refugium-node/src/lib.rs` gates `pub mod fake` with `#[cfg(debug_assertions)]`, and the release profile has none.
So the plan's step-4 command cannot run from this file. Options for the architect (I chose none): (a) gate the P1b rows that
use `fake` with `#[cfg(debug_assertions)]` (changes existing tests, not in "Tests that change"); (b) move the benchmark
to its own test file (the plan fixes `tests/save_file.rs`, the BENCH line and checker name that file); (c) run the release
profile with `debug-assertions = true` for this one run (changes the shipped-profile measurement; the plan says release, the shipped profile).

### Steps
1. RED d12e994: `slp1_kdf_frozen_values`; gate output: `ok   RED P1d-save_file: 1 rows run, all fail`, `RESULT: 0 failure(s)`.
2. d48abc6: SPEC_ui (SL-18-1 pointer in 10.3, E5, E6, E7, E8, E9 without the last-save-path clause, E10, E11 without the card clause, E12, E13, E15, D-14 sentence) and mr-gui v1 plan (E1, E2, E3, E4, E16) edits; FOLLOWUPS: closed saveload-spec-ui-pointer, saveload-residual-writes; errata-fold gets a "P1d part closed" line (stays owed for P2, P4, P5); saveload-windows-home "Owning phase: end of save/load cycle".
   Re-pointed cites (a script moved each failing cite to the nearest line holding its anchor; 17 in S4, 2 in S5, 25 in Preset, S6 none; the failures at the P1c head were already there before my edits: S4 1, Preset 26): s4, s5, s6, preset spec gates each `failures 0`.
3. 49d7813: `fuzz/` (outside the workspace, root `exclude`), target `save_body`, 531 seeds from the P1a corpus (trailing zeros dropped; the target zero-pads to the body size; the all-0xff full-size body is kept as 64 bytes of 0xff). `fuzz/Cargo.lock` is the root lock; `fuzz/Cargo.toml` repeats the root `[patch.crates-io]`. `cargo +nightly fuzz build save_body`: exit 0. Not run.
4. 2d64e13: `slp1_kdf_benchmark`, not run.

### Gate and CI results (nix develop, SL_BASE_REV and FOLLOWUPS set)
- `green-group P1d`: all ok (change rows, checker --after P1d, four spec gates still pass) except `FAIL GREEN P1d-save_file` (the frozen row); `RESULT: 1 failure(s)`.
- fmt --check: exit 0. clippy --all-targets --locked -D warnings: exit 0. `ci/code-docs-check.sh`: ok.
- nextest --workspace --locked -j 8 --no-fail-fast: 873 run, 872 passed (2 slow), 1 failed (`slp1_kdf_frozen_values`), 16 skipped.
- GitHub CI not dispatched (the frozen row is RED by design until the bench).

### Choices to confirm (the plan gives content, not verbatim text)
- D-14 sentence, E8, E9, E10, E11, E12, E13, E15 and the plan A5/§3a rewording are my wording of the errata text (E5, E6, E7, E1, E16, the pointer are verbatim EDIT quotes). The `§3a` KDF row also lost "raised until one unlock takes at least 1 s on the slowest supported machine" (contradicts E16).
- The 10.3 pointer is a new bullet after the first bullet.
- Benchmark prints integer ms (`as_millis`) and the raw first field of /proc/loadavg; the machine is the first `model name` of /proc/cpuinfo.
- Left alone: plan dependency rows "A4 | M0b, A1, A5" and "U1 | G, A5, ...", and the history row at line ~4910 that says "A5 names the slowest machine".
- Secret-handling follow-ups: none found.

counts: Critical 0, Important 1 (STOP: release build of the bench file), Minor 0

## Reference-machine benchmark (controller, 2026-11-08 22:59)

Command: `cargo nextest run --locked --cargo-profile release -p refugium-view --test kdf_benchmark --run-ignored only --no-capture slp1_kdf_benchmark` at 3beffbb.

```
passes=3 min of 5 323 ms
passes=4 min of 5 415 ms
passes=5 min of 5 506 ms
passes=6 min of 5 598 ms
passes=7 min of 5 685 ms
passes=8 min of 5 763 ms
passes=9 min of 5 852 ms
passes=10 min of 5 948 ms
passes=11 min of 5 1026 ms
KDF_FROZEN m_kib=262144 passes=11 lanes=1 machine=13th Gen Intel(R) Core(TM) i7-13700K, Linux x86_64, release profile; min of 5 1026 ms; load 0.68/1.52
```
