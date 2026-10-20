wd-d23-1: 0C/0I/4M/2N

# Whole-diff adversarial review: GUI lane D23, phase D23-1

Reviewer: Opus, medium (independent of the implementer). PR #24 (draft),
branch `build/d23-1`, head d3348a9e, base origin/main 9bfce070. Read-only
in the worktree; builds and mutations ran on a scratch clone with
`CARGO_TARGET_DIR=/scratch/code/shibboleth/review-d23-1-target` (both
removed at the end).

## The one question

Does the diff build exactly what D23-1 requires by the spec, and could any
test or gate in it pass when it should fail? **Yes, it builds what D23-1
requires; no test in the phase was found that cannot fail.** 0 Critical,
0 Important.

## What was checked

1. **Spec vs code.** `mr_panel` against UI §4.1.1 ("Calling convention",
   "The `Io`", "Showing an `Outcome`", "Where mr names a flag", the Minted
   `--seeds` line) and §12.1's Restore legend lines; `field_guard` against
   §4.6.1 "No other field takes a seed", PMD-7r and §12.1 "What each field
   accepts" (whitespace rule); `worker::mr_call` against "Calling
   convention" (STACK_BYTES thread, "mr is working. This can take a
   minute.", no Cancel, result on the UI thread). Every user-visible text
   (seed rule text, code 1 reason, code 2 text, working line, the six legend
   lines and their Minted and Restore variants, "What mr printed", "Copy
   all") matches the spec byte for byte, and the tests type the spec's text
   rather than importing the module's constants. Failure lines are shown in
   amber at the top (`ActionNotice`, `Theme.amber`) and in place; warning
   lines get the amber icon; lines are read-only (selectable) `TextInput`s.
   Slint 1.18.1's single-line `TextInput` turns a pasted `\n` into a space
   (`i-slint-core` `items/text.rs` L1962), so a one-word-per-line seed
   pasted into a one-line field still forms a run and is refused.
2. **RED/GREEN honesty.** All 17 planned rows exist by their exact plan
   names in the files the plan names (15 in
   `crates/refugium-view/tests/mr_panel.rs`, `mr_call_uses_stack_bytes` in
   `crates/mr-gui/tests/worker.rs`, `seed_rule_clears_clipboard_after_paste`
   in `crates/mr-gui/tests/round_fields.rs`), plus one added row
   (`panel_widget_copy_all_to_clipboard`). RED commit 288e37d holds only the
   three test files; `cargo build --tests --keep-going` at 288e37d fails to
   compile all three binaries for the missing items (`refugium_view::mr_panel`,
   `field_guard`, `mr_gui::worker::mr_call`, `mr_gui::clipboard`,
   `mr_gui::round_fields`, `ui::RoundPartsWindow`), which is the reason the
   rows name (the modules do not exist). The test files are byte-identical
   from RED to GREEN (`git diff 288e37d cdf177b -- crates/*/tests` empty). At
   d3348a9: `Starting 19 tests across 3 binaries`; `19 tests run: 19 passed`
   (the 18 rows and the existing `work_runs_off_the_ui_thread_and_returns_on_it`).
3. **False PASS.** One mutation per test, each applied alone on the scratch
   clone and run by exact name; **all 18 failed** (exit 100, `1 failed`):
   - `panel_lines_in_order`: Io stderr and outcome stderr swapped.
   - `panel_warning_lines_amber`: `starts_with` to `contains` for `warning: `.
   - `panel_failure_line_also_at_top`: `top()` skips its first line.
   - `panel_copy_all_text`: join by space, not line break.
   - `outcome_code0_success`: success gets a lead line.
   - `outcome_code1_refusal`: code 1 mapped to Usage.
   - `outcome_code2_usage`: Usage lead is the failure lines, not the usage text.
   - `outcome_other_code_as_2`: codes other than 0 to 2 mapped to Refused.
   - `legend_lines_only_for_flags_present`: presence filter removed.
   - `legend_minted_seeds_variant`: Minted `--seeds` arm disabled.
   - `legend_restore_variants`: Restore `--keys` arm moved to Minted.
   - `seed_rule_six_words_refused`: `SEED_RUN` 7.
   - `seed_rule_ms1_refused`: ms1 match case-sensitive.
   - `seed_rule_five_words_allowed`: run never resets on a non-list word.
   - `whitespace_rule_per_value`: tab not a rule space.
   - `mr_call_uses_stack_bytes`: working line text shortened (the
     implementer separately showed `STACK_BYTES / 2` and no `stack_size`
     abort it; the `deep(768)` 48 MiB probe also covers Windows, where the
     OS stack read is stubbed).
   - `seed_rule_clears_clipboard_after_paste`: paste detection by equality
     instead of containment (the second, completing paste then leaves the
     clipboard).
   - `panel_widget_copy_all_to_clipboard`: copied text joined by spaces.
4. **Pins.** `arboard = { version = "3.6.1", default-features = false }`;
   `Cargo.lock` has arboard 3.6.1 already (via `i-slint-backend-winit`), and
   the lock diff is the single `"arboard"` dependency line of mr-gui. No new
   crate. mr-codec stays at 922027fe.
5. **Advice lens.** The only new advice texts are the spec's (seed rule,
   code 1 reason, code 2 text, legend lines); each is shown verbatim in the
   case it belongs to. No printed command is added by this phase.
6. **Readings** (build report, "Readings taken"):
   1. ms1 at token start, either case: a defensible reading of "the prefix
      `ms1`"; see M-3 for what it lets through (secret handling, not gating).
   2. Rule on the field's whole text: consistent with §4.6.1 (the rule binds
      the field) and equivalent to §12.1's per-value order, since both split
      on whitespace.
   3. Rule text stays until the next edit, cleared by an accepted edit:
      consistent with the spec's "says what already happened" and PMD-7j's
      pattern.
   4. "After a paste" detected as "the field's text holds the clipboard's
      text, under the whitespace rule": correct for every paste path on the
      Slint 1.18.1 `TextInput` (newline to space on one-line fields,
      CRLF/tab handled by `value`); it may also clear the clipboard on a
      typed refusal whose text happens to contain it, which only over-clears.
   5. Code 2 and other codes keep "Continue" disabled with no reason line:
      the spec gives a reason only for code 1 and makes only code 0 the
      success state; correct.
   No wrong reading.

## Findings

No Critical. No Important.

Minor:
- M-1 [build] `RoundBridge.guard`'s default (when `round_fields::install` was not called) returns `FieldEdit { refused: false, .. }`, so an uninstalled window's `GuardedField` passes seed words through silently; D23-1 leaves the install to "the phase that adds the first field" (`crates/mr-gui/src/round_fields.rs`, build report notes). Secret-handling class (never C/I); fix by making the default fail closed (e.g. an `accepted` flag) or installing in `shell::install` in D23-2, with a seed-rule assertion on a real round field.
- M-2 [build] The seed rule misses common seed layouts: a numbered list (`1. bacon 2. flag …`, `1 bacon 2 flag …`) or comma-separated words (`bacon,flag,…`) never forms a run of 6 under PMD-7r's whitespace split (`crates/refugium-view/src/field_guard.rs` `check`). Literal reading of PMD-7r; secret-handling class; a ruling could add digits/punctuation as separators.
- M-3 [build] `ms1` is matched only at a whitespace token's start, so `@0=ms1…`, a quoted `"ms1…"`, or `share:ms1…` pass (reading 1). mr1, mk1 and bech32 data parts cannot contain `1` after the separator, so a substring check would not refuse any valid input this round. Secret-handling class.
- M-4 [plan] No D23-1 row exercises the `MrPanel` widget's rendering of the failure lines at the top in amber, the warning icon, or per-line selectability; those are tested in the model only (the added row covers "Copy all" and one legend line). The widget does render them now (read in `ui/round/parts.slint`), but a regression there passes every D23-1 row; later screen rows should assert them.

Nit:
- N-1 [build] `RoundPartsWindow` (the parts' test window) is exported from `ui/app.slint` and compiled into the shipping binary; nothing opens it.
- N-2 [build] `legend` uses `text.contains(flag)`, so mr's `--keys-file` would show the `--keys` line; unreachable this round (no request sets `keys_file`), and it is the spec's literal "contains".

## Settled, not re-derived

CI green on cdf177b (5 jobs), the implementer's gate output and row counts,
no STOPs, the rulings as the spec records them.
