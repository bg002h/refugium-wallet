# Build report: rw-6, Create's on-screen fields follow the model (xhigh review s17 I-1, I-2, M-2, N-5)

Branch `fix/xr-create-fields-follow-model`, from e2f6c6213a46e7a5174bc98af55ca35292d54f7f
(`origin/fix/xr-gui-replace-consent`, rw PR #107; `origin/main` is still 940fe33f and does not contain it yet).
Only `crates/mr-gui` changed (plus this report). Source of decisions: coordinator `agent-reports/xr-grade-rw-2.md`.

## What was done
- RED commit: five rows appended, named without the `xr_s17_` / `xr_grade2_` prefixes
  (helpers renamed the same way; `type` became `type_key` because `type` is a keyword):
  `stop_8_bmo_editor_field_during_mint`, `bmo_name_fields_follow_their_rows`,
  `unit_switch_empties_typed_wait`, `refuge_name_fields_follow_their_rows` (all in `create_menu_behaviour.rs`, in the brief's order)
  and `preset_name_fields_follow_their_rows` (`create_round_behaviour.rs`). The "append to ..." header comments were dropped.
- GREEN commit: the three fix diffs as written (I-2 hunks at offset +18; M-2 hunks at offset +4/+7 with fuzz 1, as the grade report said), and N-5 (line 415 comment, "PROVISIONAL" dropped).

## RED (the printed command, on the base)
`cargo nextest run --locked -p mr-gui --features sitting -j 6 --no-fail-fast --test create_menu_behaviour --test create_round_behaviour -E 'test(/^(stop_8_bmo_editor_field_during_mint|bmo_name_fields_follow_their_rows|unit_switch_empties_typed_wait|refuge_name_fields_follow_their_rows|preset_name_fields_follow_their_rows)$/)'`
- `Summary [2.039s] 5 tests run: 0 passed, 5 failed, 51 skipped`
- Panic texts match the grade report: I-1 `after the Mint (Minted) the Wait field shows "3" while the model holds "12" (during the Mint: field enabled Some(true), showed "3", model "12")`; I-2 BMO `after removing Ann the Name fields show ["Ann", "Ben"], the people hold ["Ben", "Cy"]`; M-2 `after the Days pill the Wait field shows "12", the model holds ""`; the refuge-name and Preset rows fail with the same shape.

## GREEN
Same command: `Summary [2.207s] 5 tests run: 5 passed, 51 skipped`.

## Gate (CI jobs run locally on the GREEN head 9d6e820; this report commit is docs only), all exit 0
fmt --check; nextest workspace (1057 passed); nextest mr-gui `sitting` all-targets; doc tests; clippy workspace, `sitting`, and windows-gnu target;
deny self-test; codec-check and its self-test; sitting-feature-check and its self-test; check-unwrap-deny and its plant test;
run-decision test; code-docs check; xvfb-tests and w38-xvfb-diag; regtest.sh on Core 31.1 and 26.0; regtest clippy;
no-test-regtest-in-release-graph; no Cargo.toml dependency enabling test-regtest.

Not run locally: the `windows` job's nextest and doc tests on the windows-gnu target (needs the CI mingw runner; only its clippy was run). No mutation gate (not mine).

## Findings
None. No FOLLOWUPS entry added. No toolkit manual change (no flag or printed text).

Counts: Critical 0, Important 0, Minor 0, Nit 0.
