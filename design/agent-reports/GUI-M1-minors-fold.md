# GUI-M1 minors fold: the open Minors and Nits of R3 and R4

Branch `gui-minors` (worktree `/home/claude/wt/minors`), from `4b62ab1`/`a6707a1`. Sources: `GUI-M1-R3.md`, `GUI-M1-R4.md`. Not pushed.

## Items

| Item | What changed | Test |
|---|---|---|
| **R4-M1** consent/withdraw on the furthest step | `fixtures/wizard.rs:911` `StandInA9::change`: an edit on the furthest step reached (`reached` is none or `step >= reached`) answers no consequence and keeps `reached` and `resume_at`; plates are untouched. Doc added to `SafetyModel::change` (`view.rs`). | `wizard_model.rs:675` `a_consent_on_the_furthest_step_after_engraving_is_not_a_change_of_an_earlier_step` (the reviewer's probe: `resumed_draft` plus a consentable refusal on step 6; written first and seen red: "no plate dialog for this consent"). The existing revisited-step cost tests still pass. |
| **R3-M3** step-1 picks bypass A9 | New `Edit::Taproot(bool)` (`view.rs`). `machine.rs:530` `select_preset` and `:541` `set_taproot` now call `ask(...)` before step 1 is passed too (no-op if the pick is unchanged); `Pending::Edit` carries `taproot` (`:79`), `taproot()` reads a pending pick, `apply` sets it. | `wizard_model.rs:721` `step_1_picks_before_the_step_is_passed_go_through_a9` (a recording A9 sees `Edit::Preset` and `Edit::Taproot(true)` at step 1; a repeated pick asks nothing). `preset_and_taproot_at_step_1_only` and the after-engraving preset test pass unchanged. |
| **R3-M2** `state` vs `receive` | `dashboard/mod.rs:1028` `receive_view(state, r)`: `Compromised` shows `Stopped`, `Retired` shows `Retired`, whatever `receive` holds; `Live` shows `receive`. | `dashboard_model.rs` `a_setups_state_drives_its_receive_whatever_receive_says` (seen red first: a stale `Ready` rendered on a compromised setup). |
| **R3-M4** copy compared with a copy | `wizard_texts.rs`: `mr_checkout()` finds the pinned `mr-codec` checkout through `cargo metadata --locked --offline` (Windows JSON escapes folded), then three new tests compare the fixtures with mr's source: `preset_descriptions_are_the_pinned_mr_sources` (all six `TEMPLATE_PRESETS` rows, 18 literals), `preset_notes_are_the_pinned_mr_sources` (`PRESET_PRIVACY`, heir-1 duty), `the_to_deadline_alternative_is_the_pinned_mr_template_filled` (the `older_lines` warning template of `mr-codec/src/current.rs`, with its string continuation folded, filled with the sample values). They fail, never skip, if the checkout is missing. The literal pins stay. | the three tests above (green against `a63892c`). |
| **R3-M6** multi-line allow | `check-unwrap-deny.sh`: the awk now reads each attribute whole (`#[` to its matching `]`), so rustfmt's split forms and `cfg_attr(..., allow(\n...))` are caught; the cfg(test)-mod exemption works on whole attributes. New `self_test` plants 7 flagged and 2 accepted forms (single, multi, multi `expect`, `cfg_attr`, inner `#![allow(\n...)]`, group, cfg(test) on a fn; accepted: multi-line allow on a cfg(test) `mod`, unrelated allow). It runs on every invocation, and alone as `--self-test`. The old awk finds 0 hits on the multi-line form (checked). | the self-test; `ci.yml`'s `policy` job runs the script, so it runs there. |
| **R4-M2** Windows "stop leftovers" | `ci.yml:128`: moved before `actions/checkout`; checks `CARGO_TARGET_DIR` (documented as coming from the runner's own `.env`, and in the header's new Windows runner prerequisites) and, always, the workspace's `target\`; prints each directory checked and the count of matching processes (and says so when the variable is unset); `Stop-Process ... -ErrorAction SilentlyContinue` only on the stop, never on the listing; waits up to 10 s per process through `WaitForExit`. | YAML parses; not runnable here (no Windows). |
| **R4-M3** late box (R3-M5 refined) | `launcher_windows.rs:337`: one loop, one overall deadline (`TOTAL_WAIT_MS` = 90 s). It reads and closes the box whenever it appears, then keeps waiting for the exit within the same deadline. | Compiles under the Windows clippy gate; not runnable here. |
| **R4-M4** G-13 trap and evidence | `g13-repro.sh`: `cleanup()` (`:132`) runs `set +e`, attempts both wipes, preserves the original exit code; `wipe` made robust (`:110`); `INT` exits 130, `TERM` exits 143; header comments corrected. `save_evidence` (`:195`) runs on the not-reproducible path before the wipe: per differing output, each store's file list with per-file sha256 (symlinks as targets) and their diff into `target/g13/diff/`; `ci.yml`'s artifact upload now carries `target/g13/diff/**`. Stores are still wiped on every exit. | Trap checked in a harness (exit 0, 3 and TERM give 0, 3 and 143; stores wiped, read-only trees included); `save_evidence` run on fake stores (file lists and diff written, rc 0). The full G-13 (about 1.5 h) was not run. |
| **R4-N1** Roman numeral | `machine.rs` `earlier_refusal`: `<n>` is `s.number()` ("Step 2, People and roles, has a refusal standing: ..."), the way `STEP_SPOKEN` says a step. | `the_rail_and_continue_never_pass_a_standing_refusal` now asserts the "Step 2, People and roles," start. |
| **R4-N2** doc vs rail | `texts.rs` `EARLIER_REFUSAL` doc: no longer says it is the rail's reason (the rail shows none; it says why in Continue). | doc only. |
| **R4-N3** TERM code | in the G-13 trap item above (143). | harness. |
| **R4-N4** `ResumeThread` | `launcher_windows.rs:409`: `== u32::MAX` terminates the process and panics with the OS error. | Windows clippy. |
| **R3-N2** MinGW cache dir | `ci-windows-mingw.sh:74`: `RUNNER_TOOL_CACHE` (per runner, set by the runner) now wins over `REFUGIUM_CI_CACHE`; comments say the dir must never be shared with other users or jobs. | `bash -n`. |
| **R3-N1** Known Folder snapshot | **Not changed.** I cannot show it wrong without a Windows host: it compares size and mtime of files outside the test's own dirs, and the risk R3 names (a background writer touching `%LOCALAPPDATA%` during the run) is real but unmeasured. The no-write check is the G-5a requirement ("nothing is written"), and weakening or removing it without a measurement would drop a gate. It stays until the first runs on the Windows runner show whether it flakes (then it should be narrowed to what the launcher's own pids wrote, or retried once), which is the measurement R3 asks for (G-17). |

Also kept as the R3 text says: **R3-M5** is covered by the bounded waits plus R4-M3.

## Deferred

- **R3-M1** (a registration on step 8 should make the setup live in-session, a `SafetyModel`/controller hook): deferred to the A3b/A9 work, left as is.

## Proposals for the owner (nothing decided here)

1. UI §8.2 says "a change after the first plate is engraved" costs plates. The stand-in now reads that as "a change of an earlier step than the furthest reached" (R4-M1). If the spec means a change to any step, including the furthest, say so and the stand-in changes back.
2. A step-1 pick (preset, `-tr`) now goes through `SafetyModel::change` as `Edit::Preset`/`Edit::Taproot`, so a real A9 can price or refuse it. Whether `-tr` is a change of the plan with a cost once plates exist is the owner's decision (today `set_taproot` is still refused after step 1).
3. `REVISITING` (`texts.rs`, also composed text) still names the step with a Roman numeral ("You are back at step II"); R4-N1 asked only about `EARLIER_REFUSAL`. If it is announced too, it should say the Arabic number like `STEP_SPOKEN`; that is a wording choice (`wizard.rs:455` passes `step.numeral()`).
4. A rail item that cannot be taken in the defence-in-depth case still shows no reason (R4-N2's other option was to append `forward_verdict`'s reason to its spoken label and tooltip). I took the doc fix; the UI change is a design call.

## Gate results (each run once, logs in `/home/claude/target/minors-logs/`)

| Gate | Result |
|---|---|
| `cargo fmt --all --check` | rc 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | rc 0, 0 warnings |
| `cargo nextest run --locked --workspace --all-targets --no-fail-fast` | **174 run, 174 passed, 4 skipped** (R4: 168/168/4; +6 new tests) |
| `bash scripts/check-unwrap-deny.sh` | rc 0: static checks, the new self-test, both planted unwraps fail clippy, the unplanted tree passes |
| `bash scripts/check-unwrap-deny.sh --self-test` | passes |
| `bash -n scripts/*.sh` | clean |
| `yaml.safe_load(ci.yml)` | ok |
| `nix develop path:/home/claude/wt/minors# -c cargo clippy ... --target x86_64-pc-windows-gnu -- -D warnings` | rc 0, 0 warnings (the Linux target dir was deleted first: it had filled the disk) |

Not run: the native Windows job, the Windows-only tests, G-13, the Xvfb tests (no change to what they cover).
