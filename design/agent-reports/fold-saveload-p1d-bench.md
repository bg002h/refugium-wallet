fold saveload-p1d-bench: applied the architect's Q1 fold texts (architect-saveload-p1d-bench.md); 0C/0I/1M

Worktree /scratch/cache/build-saveload-p1, branch build/saveload-p1. Fold commit 3f941fc22f1537b4a6324e282a8bf19483cdc262
("fold: P1d bench move to kdf_benchmark.rs (architect-saveload-p1d-bench)"). Not pushed.

## What was applied
- save_file.rs: deleted lines 2691-2770 of the da2cd20 copy (the blank line plus loadavg_first and slp1_kdf_benchmark).
  Post-change sha256 f01f1417637b651cc1ae29f222eadd9e0be3784498fe7861fb9a971ac74dccc8, matches the report.
- kdf_benchmark.rs (new): header = the report's 24-line fence (lines 51-74), then one blank line, then da2cd20
  save_file.rs lines 2692-2770, with the four exact replacements and the cfg line after "/// The first field of /proc/loadavg."
  removed. After cargo fmt --all: 108 lines, sha256 f138d4800ea5cceb7732d2593586741c8a50fb252ed1d83c56e06d04b30da70c, matches.
  The blank line is the report's fence line 75. Without it the hash does not match, so the blank line is part of the text.
- Plan edits: all five old strings matched exactly once each (L59, L150-151, L352 twice, L747). Applied as given.
- cargo fmt --all --check: exit 0.

## Gate
- `cargo nextest list --locked --cargo-profile release -p refugium-view --test kdf_benchmark`: exit 0. The printed command
  lists nothing (the bench is #[ignore]; the list omits ignored tests). With `--run-ignored only` it lists
  `refugium-view::kdf_benchmark slp1_kdf_benchmark`. The benchmark was not run.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0, no warnings.
- `SL_BASE_REV=9565dc06a13cf1f9da5b21ab5122ffc4d93305b1 FOLLOWUPS=design/FOLLOWUPS.md python3 scripts/plan-saveload-check.py --after P1d`:
  exit 0, `RESULT: 0 failure(s)`. The report gave the base rev as `9565dc06…`; the full sha is the one other reports cite.
- `cargo nextest run --locked -p refugium-view`: 405 passed, 1 failed, 1 skipped (534 total). The one failure is
  slp1_kdf_frozen_values, panicking with "KDF_FROZEN is still pending (the benchmark has not been run and frozen)", as expected until the bench runs.

## Findings
- Minor 1: the brief's list command, without `--run-ignored only`, exits 0 and prints nothing. The report's verified form includes
  `--run-ignored only`. The printed command is unchanged here, so flagging only as a note for the controller.

counts: Critical 0, Important 0, Minor 1
