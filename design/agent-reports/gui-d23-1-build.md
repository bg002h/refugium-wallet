# GUI D23-1 build report: calling mr and showing what it printed

Implementer: Opus, high effort, one implementer (plan lane D23, "Implementer
protocol"). Branch `build/d23-1` off `origin/main` 9bfce070 (D23-0 PR #23
merge), worktree `/scratch/code/shibboleth/rw-build-d23-1`, target dir
`/scratch/code/shibboleth/rw-build-d23-1-target`. Draft PR #24.

## Outcome

All 17 planned RED rows written, failing at RED (none compiles), passing at
GREEN; one row added. Every gate job green, local and all five CI checks on
the head `cdf177b` (windows and G-13 included). No STOP. FOLLOWUPS
`gui-d23-0-whole-diff-deferred-minors` M-1 closed in the GREEN commit.

Pin check: mnemonic-refugium `origin/master` is 922027fe itself, the pin
the plan names (`merge-base --is-ancestor 922027fe origin/master` exits 0).

## Rows: planned vs written vs added

| Row | File | Planned | RED | GREEN |
|---|---|---|---|---|
| `panel_lines_in_order` | `crates/refugium-view/tests/mr_panel.rs` | yes | does not compile | pass |
| `panel_warning_lines_amber` | same | yes | does not compile | pass |
| `panel_failure_line_also_at_top` | same | yes | does not compile | pass |
| `panel_copy_all_text` | same | yes | does not compile | pass |
| `outcome_code0_success` | same | yes | does not compile | pass |
| `outcome_code1_refusal` | same | yes | does not compile | pass |
| `outcome_code2_usage` | same | yes | does not compile | pass |
| `outcome_other_code_as_2` | same | yes | does not compile | pass |
| `legend_lines_only_for_flags_present` | same | yes | does not compile | pass |
| `legend_minted_seeds_variant` | same | yes | does not compile | pass |
| `legend_restore_variants` | same | yes | does not compile | pass |
| `seed_rule_six_words_refused` | same | yes | does not compile | pass |
| `seed_rule_ms1_refused` | same | yes | does not compile | pass |
| `seed_rule_five_words_allowed` | same | yes | does not compile | pass |
| `whitespace_rule_per_value` | same | yes | does not compile | pass |
| `mr_call_uses_stack_bytes` | `crates/mr-gui/tests/worker.rs` | yes | does not compile | pass |
| `seed_rule_clears_clipboard_after_paste` | `crates/mr-gui/tests/round_fields.rs` | yes | does not compile | pass |
| `panel_widget_copy_all_to_clipboard` | `crates/mr-gui/tests/round_fields.rs` | **added** | does not compile | pass |

Planned 17, written 17, added 1. No row passed at RED. RED errors
(`cargo build --tests --keep-going`): `unresolved import
refugium_view::mr_panel` / `refugium_view::field_guard`; `cannot find
function mr_call in module mr_gui::worker`; `unresolved import
mr_gui::clipboard`, `mr_gui::ui::RoundPartsWindow`; `could not find
round_fields in mr_gui`. The existing `work_runs_off_the_ui_thread_and_returns_on_it`
shares `worker.rs`'s binary, so it did not build at RED either.

Mutation checks run on GREEN (then reverted): the worker's stack at
`STACK_BYTES / 2`, and with no `stack_size`, each abort
`mr_call_uses_stack_bytes` ("has overflowed its stack", SIGABRT); dropping
the clipboard clear fails `seed_rule_clears_clipboard_after_paste` at its
"clipboard is left empty" assertion.

## What GREEN built

- `crates/refugium-view/src/mr_panel.rs`: `Panel` (stdout, then `io.stderr()`,
  then `outcome.stderr()`, one line per line, marks `Warning` / `Failure`),
  `top()`, `copy_all()`, `legend(LegendContext)` with the Default, Minted and
  Restore lines; `CallState::of_code` (0, 1, anything else as 2); `Shown`
  (lead lines, panel, `continue_enabled`, `continue_reason`); `CallScreen`
  (inputs stay as typed); the texts `TITLE`, `WORKING`, `REFUSED_REASON`,
  `USAGE_TEXT`, `COPY_ALL`.
- `crates/refugium-view/src/field_guard.rs`: `check` (the seed rule),
  `value` and `line_values` (the whitespace rule), `GuardedText`,
  `SEED_RULE_TEXT`. The word list is `mr_codec::seeds::SeedLanguage::English.words()`
  (no new crate).
- `crates/mr-gui/ui/round/parts.slint`: `GuardedField` (the one shared
  field; one line or several), `MrPanel` (selectable lines, amber icon,
  failure lines at the top, "Copy all", the legend under it), `MrWorking`,
  and the `RoundBridge` global; `ui/round/harness.slint`: `RoundPartsWindow`,
  the parts' own window for tests (no round screen exists yet; the app never
  opens it).
- `crates/mr-gui/src/round_fields.rs` (`install`, `guard`, `panel_view`),
  `src/clipboard.rs` (`Clipboard` trait; `SystemClipboard` on arboard 3.6.1,
  already in the graph through Slint's winit backend, `default-features =
  false`; `Cargo.lock` gains only mr-gui's `"arboard"` dependency line),
  `src/worker.rs` `mr_call` (a thread with `mr_codec::par::STACK_BYTES`,
  the working line while it runs, no Cancel, the result on the UI thread).
- No `.github/` change; no golden changed, so no re-bless commit.

## Readings taken (for the reviewer; not STOPs)

Each is a reading of spec text the phase needs, not a choice among
behaviours the spec leaves open; the reviewer may judge otherwise.

1. **ms1.** §4.6.1 "text holding … the prefix `ms1`, whatever the checksum":
   refused when any whitespace-separated token of the field's text begins
   `ms1` in either case (BIP-93 writes a codex32 string all upper or all
   lower case). `mr1qqms1qq` and `tb1qms1` are not refused; `@0=ms1…` is not
   either (its token begins `@0=`).
2. **Whole text.** The rule runs on the field's whole text, so a run of 6
   split over a multi-line field's lines is refused (§4.6.1 binds the field;
   PMD-7r splits words on whitespace, line breaks included). §12.1's "the
   rule then runs on" each value is covered by it.
3. **The rule's text** stays under the field until its next edit; an
   accepted edit clears it.
4. **"After a paste."** A refused edit clears the clipboard when the
   field's text holds the clipboard's text (both under the whitespace rule).
   So a paste that completes a run (3 typed words, 3 pasted) clears it too.
5. **Code 2 and other codes**: "Continue" disabled (only the success state
   enables it), with the usage text before the panel and no reason line;
   code 1's lead lines are the panel's `mr: ` lines.

## Notes for later phases and the review

- `round_fields::install(window, clipboard)` is not yet called from
  `shell::install`: `AppWindow` has no guarded field until D23-2. The phase
  that adds the first field installs it there with `SystemClipboard`; a test
  calls `install` again after `shell::install` with its own clipboard (the
  handlers are replaced). The plan's `shell::install` parameters (node
  factory, clock) are unchanged by this.
- Possible Minor (secret handling, never gates): on Linux a middle-click
  paste reads the PRIMARY selection, which `SystemClipboard::clear` does not
  clear.
- `RoundPartsWindow` is compiled into the binary (Slint compiles every
  exported component) but nothing opens it.

## STOPs

None.

## Follow-up items for D23-1

- `r4 restore M2` (whitespace rule per line): Assigned; built:
  `whitespace_rule_per_value` (per value; each card line a value).
- `gui-d23-0-whole-diff-deferred-minors` M-1: closed in GREEN `cdf177b`
  (`mr_call_uses_stack_bytes` runs on `mr_gui::worker::mr_call`).

## Gate (phase close; each run captured once to a file)

Local, inside `nix develop .#` (xvfb inside `nix develop .#xvfb`), never
`--release`, on GREEN's tree:

| Job | Step | Result |
|---|---|---|
| D23-1 rows | `python3 scripts/plan-d23-coverage.py … --filters D23-1` printed `default 17: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(mr_panel) & (…15 rows…)) \| (binary(worker) & (test(=mr_call_uses_stack_bytes))) \| (binary(round_fields) & (test(=seed_rule_clears_clipboard_after_paste)))'` | `Starting 17 tests across 3 binaries (2 tests and 27 binaries skipped)`; `17 tests run: 17 passed, 2 skipped` (17 of 17 planned) |
| linux | `cargo fmt --all --check` | ok |
| linux | `cargo nextest run --locked --workspace --all-targets --no-fail-fast` | `Starting 214 tests across 30 binaries (4 tests skipped)`; `214 tests run: 214 passed, 4 skipped` |
| linux | `cargo test --locked --workspace --doc` | ok (0 doc tests) |
| linux | `cargo clippy --locked --workspace --all-targets -- -D warnings` | ok |
| linux | the same with `--target x86_64-pc-windows-gnu` | ok |
| policy | `bash scripts/deny.sh --self-test` | `advisories ok, bans ok, sources ok`; `self-test passed` |
| policy | `bash scripts/codec-check.sh`; `--self-test` | ok (one mr-codec 922027fe, md-codec 0.48.4, mk-codec 0.5.0); ok |
| policy | `bash scripts/check-unwrap-deny.sh` | ok (planted unwraps in `shell.rs` and `app.rs` fail; unplanted tree passes) |
| xvfb | `scripts/xvfb-tests.sh` | `Starting 4 tests across 1 binary`; `4 tests run: 4 passed, 0 skipped` |
| regtest | (new in D23-2) | not in this phase |

CI on the head `cdf177b`: all five checks pass. CI run 39374428595 (linux
1m49s; windows x86_64-pc-windows-gnu 2m45s; policy 46s; real windows Xvfb
34s) and G-13 run 39374428563 (G-13 reproducibility + G-8, 20m48s).

## Measurement points

| Measure | D23-1 |
|---|---|
| Commits | 2 before this report: RED `288e37d`, GREEN `cdf177b`; no fold, no re-bless |
| RED rows | planned 17, written 17, added 1 (`panel_widget_copy_all_to_clipboard`); 0 passed at RED |
| STOPs | 0 |
| Gate failures before first green | rows: 1 (my shell extraction of the printed command mis-quoted it; the command itself, run as printed, passed); policy `check-unwrap-deny.sh`: 1 (run before GREEN was committed: its planted copy takes tracked files only, so the new modules were missing, E0583; passed once committed). No test or lint failed. |
| Size | `git diff --stat 9bfce07..cdf177b`: 16 files, 1469 insertions, 3 deletions (tests: `mr_panel.rs` +378, `round_fields.rs` +124, `worker.rs` +99; code: `mr_panel.rs` +297, `field_guard.rs` +135, `parts.slint` +179, `round_fields.rs` +87, `clipboard.rs` +65, `worker.rs` +58 / -1, `harness.slint` +29; `Cargo.lock` +1) |
| Tests added | 18 (17 planned, 1 added) |
| Time | branch created 2026-10-19 22:04:57 -0700; RED 22:11:44; GREEN 22:19:06; local gate green by about 22:26; CI green 22:42; merge pending (whole-diff review not yet run) |
