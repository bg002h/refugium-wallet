# Fold of architect-preset-g8 into rw#87 (build-preset): STOP, no commit

**⚠ STOP: fold applied to the worktree, but not committed or pushed. The cross-check against `/scratch/cache/arch-preset-g8` is not empty, and the green gate has three non-G6 failures.**

Head: `2291f2c` (unchanged; no commit made, no push, no undraft, no merge).

## 1. Fold applied (uncommitted)

Applied by `/tmp/claude-1000/-scratch-code-shibboleth-refugium-coordinator-coordinator/25dc2945-3cca-40bf-917f-d4b27bb8eff3/scratchpad/apply-g8.py`, which copies exact texts from `design/agent-reports/architect-preset-g8.md` by line number. Dry run on a scratch copy first, then one application to the worktree.

Modified by the fold (on top of the implementer's uncommitted G8 edits, which are kept):
- `scripts/plan-preset-gate.sh`: Q1 FOLLOWUPS-copy red proofs and reopened-entry control (Edit 1).
- `design/PLAN_preset_multi_role.md`: Gates (Edit 2), G8 Housekeeping (Edit 3), Kill rows (Edit 5), Dispositions (Edit 7).
- `design/FOLLOWUPS.md`: `s4-mut-gui-focus-survivors` status line (Edit 4).
- `design/FIX_w14s2_s4_close.md`: "A plant is a one-line edit..." sentence removed (Edit 6).

Uncommitted implementer edits also present and untouched by the fold: `design/FOLLOWUPS.md`, `design/PLAN_preset_multi_role.md`, `design/FIX_w14s2_s4_close.md`, `scripts/s4-spec-gate.sh`.

Report-text note for the reviewer: the report writes `\`` inside code spans. The apply script treats this as a literal backtick (Edits 3 and 4).

## 2. Cross-check against `/scratch/cache/arch-preset-g8`

Only one difference, in `design/PLAN_preset_multi_role.md`, line 238 (the G8 Housekeeping sentence):
- Worktree: one line, `... red proofs (architect-preset-g8 Q1).`
- Architect scratch: the same sentence wrapped after `red proofs` onto a second line.

Per the brief, this is reported and not resolved. Nothing was committed. Other touched files match the architect scratch.

## 3. Gates

Static (`nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh static`):
- Before fold: `/scratch/cache/build-preset-logs/fold-g8-static-before.log` gave `RESULT: 2 failure(s)` (two red-proof rc checks; rc=0 where rc=1 was expected). This is the expected red.
- After fold: `/scratch/cache/build-preset-logs/fold-g8-static.log` gives `RESULT: 0 failure(s)`.

Green (full mode, same script): `/scratch/cache/build-preset-logs/fold-g8-green2.log` gives `RESULT: 5 failure(s)`, exit 1. The first run (`fold-g8-green.log`) was killed by my own timeout and is incomplete; it is not used.

Failing rows:
- G6 (expected, G6 not done):
  - `FILTER G6 lists 0 of 1`
  - `GREEN G6: expected '1 test run: 1 passed'`
- Not G6 (three rows; these make the green run STOP):
  1. `s4-spec-gate does not say 'no cites' for a citeless file`. Cause: `scripts/plan-preset-gate.sh` line 22 sets `set -uo pipefail`. Line 166 pipes `scripts/s4-spec-gate.sh "$f"` into `grep -qi "no cites"`. The checker exits 1 on a citeless file, so the pipeline returns 1 even though `no cites` is printed. This is at HEAD and outside the fold. It needs an owner decision or a gate fix; the brief does not cover it.
  2. `ci: clippy` and 3. `ci: clippy-windows`: `error: deref which would be done by auto-deref` at `crates/mr-gui/tests/create_round_behaviour.rs:1359:76` (the `*role` in `common::role_index(if role.is_empty() { "creator" } else { *role })`; Windows log shows the same at lines 302/312). `crates/mr-gui` has no uncommitted changes, and the file was last changed in `a88037d`, which is an ancestor of HEAD `2291f2c`. So this lint is in HEAD code, not from the fold. I did not run clippy on `2291f2c` itself to confirm.

Logs: `/scratch/cache/plan-preset-gate.pEBS/ci-clippy.txt`, `/scratch/cache/plan-preset-gate.pEBS/ci-clippy-windows.txt`.

xvfb: not run. No `xvfb-run` or `Xvfb` on PATH. `scripts/xvfb-tests.sh` runs `--test xvfb`, which has no matching target (no `tests/xvfb.rs`). The plan names `w38_xvfb` (`crates/mr-gui/tests/w38_xvfb.rs`) and says the xvfb jobs run in CI only. Would need `nix develop .#xvfb`.

## 4. Decision needed before commit

1. Accept the line-238 wrap difference (the worktree text is the report text; the architect scratch is wrapped), or have the architect re-issue the text.
2. Decide the citeless `pipefail` gate failure (fix the gate, or change the check).
3. Decide whether the clippy lint at HEAD is a pre-existing failure to fix in this fold or a separate fix.

Counts: Critical 0; Important 3 (cross-check difference; citeless pipefail; clippy lint at `create_round_behaviour.rs:1359`, which fails two CI jobs); G6 green rows 2 (expected); Minor 0; Nit 0.

## Finish (fresh implementer)

- Committed the fold as-is (f981598). Rulings 1-3 applied.
- Ruling 2 RED: old row under `set -uo pipefail` printed BAD; new form prints GOOD.
- Ruling 3: `*role` -> `role` at create_round_behaviour.rs:1359; native, windows-gnu and regtest clippy all clean (no other hits).
- Green gate (/scratch/cache/build-preset-logs/fold-g8-green3.log): `RESULT: 2 failure(s)`, only the G6 rows (FILTER G6 lists 0 of 1; GREEN G6). 'no cites' row ok; all ci rows ok; nextest 823 passed.
- xvfb job: left to CI (the `xvfb` dev shell exists but was not run).
- Pushed; not undrafted or merged.
