# GUI-M1-R5 fold: Minors 1-3 and Nits 1-2

Branch gui-r5, from 60bbe83. Not pushed.

## Items
- **M1** scripts/check-unwrap-deny.sh. `scan_allows` now runs two passes: the attribute scan (unchanged) and a new whole-line pass `ALLOW_LINE_AWK` (line 91) that reports an allow/expect of unwrap_used/expect_used/restriction anywhere on a line, skipping comment-only lines and lines that begin with the attribute (the first pass judged those, cfg(test) mod rule included). Self-test: two new flagged cases `flag-mid-line` and `flag-expr-attr` (lines 114-115); all nine earlier cases keep their verdict. A mid-line allow inside a cfg(test) mod is flagged too (stricter than the old script, which judged it as an attribute).
- **M2** machine.rs `at_presets` (:532), `select_preset` (:554), `set_taproot` (:579). A pick is compared with the effective value (`preset()` / `taproot()`). A pending pick of the same kind no longer trips the idle guard: the pending value again is a no-op; any other value first withdraws the pending pick, then is judged against the committed value (equal: nothing pending afterwards; different: asked of A9, so a third value replaces rather than stacks). A pending confirmation of any other kind (abandon, an edit, a pick of the other kind) still returns `Pending`.
- **M3** machine.rs `ask` (:432). A9 is handed the draft with `reached` set to the model's furthest whenever the draft's is None, so the stand-in's `draft.reached.is_none_or(..)` rule (fixtures/wizard.rs:911, unchanged) sees the model's furthest and an earlier-step edit is never free. A draft with `reached` set is passed as is.
- **Nit 1** .github/workflows/g13.yml:15-16: push only for [main, master] (comment explains; pull_request and workflow_dispatch unchanged, job unchanged).
- **Nit 2** .github/workflows/ci.yml:129: comment says CARGO_TARGET_DIR must be an absolute path.

## Tests (crates/refugium-view/tests/wizard_model.rs), written before the fix; all three failed against the old src
- `repicking_the_committed_preset_withdraws_a_pending_step_1_pick` (:744), ScriptedA9 leaves the pick pending.
- `repicking_the_committed_taproot_withdraws_a_pending_step_1_pick` (:772), also checks a pending taproot pick is not silently replaced by a preset pick.
- `the_stand_in_keys_its_furthest_rule_off_the_models_furthest` (:794), stand-in with `reached` None and a started card plate.

## Gates (each once after the last code change; logs in /home/claude/target/r5fold-logs/)
- cargo fmt --all --check: rc 0
- clippy workspace all-targets -D warnings: rc 0 (a first run caught a collapsible_if in my own change; fixed and rerun)
- nextest workspace all-targets --no-fail-fast: 177 run, 177 passed, 4 skipped (was 174; +3)
- check-unwrap-deny.sh: rc 0 (self-test, planted cases, unplanted tree)
- bash -n scripts/*.sh: clean; ci.yml (linux, windows, policy, xvfb) and g13.yml (g13) load as YAML
- Windows-gnu clippy via nix develop: rc 0, 0 warnings
- Linux target deleted before the Windows run; the Windows target deleted at the end.
