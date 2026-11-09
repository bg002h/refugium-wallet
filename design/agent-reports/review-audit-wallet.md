**⚠** 0C/1I/2M/1N

# Review: audit-wallet #7/#9 (PR 91, f804262), Sonnet medium

## #7 deletions: clean
- 19 files deleted = exactly the brief's list (walk2 seven; d23 gate + six plan-d23-*.py; d24 gate + check + measure.rs + two spec-d24 checks). plan-w14s2-s4-gate.sh kept.
- `git grep` in refugium-wallet, refugium-coordinator, mnemonic-{refugium,toolkit,gui,key,secret,engrave,transaction}, descriptor-mnemonic, shibboleth-wallet: no live caller (only briefs/agent-reports/FOLLOWUPS history, comments, and design docs that describe the tools). No Makefile; no workflow or run-decision.sh caller.
- Ran `bash ci/code-docs-check.sh`: ok (235 code, 479 docs, 23 listed). Ran `bash ci/run-decision-test.sh`: 77 passed, 0 failed, rc 0. Path decisions stay correct: the removed walk2/d24 docs are no longer read by any code file.

## #9 spec-gates.sh
Wrapper logic is sound: planted, in scratch copies, each of the 5 gates as exit 1, missing file, and kill -9 (15 cases): every one exits 1 and names exactly that gate; all-pass exits 0. No false PASS.

### I-1 spec-gates.sh:15,18 -- spec-saveload-gate can never pass when spec-gates.sh is run on its own
The old loop ran 4 gates; the new list adds spec-saveload-gate, which needs env the wrapper does not set: `FOLLOWUPS_FILE` (required, spec-saveload-gate.sh:28,139-143) and `SL_BASE_REV` (:29,64-69, pins the `@origin/main` cites). Run as `scripts/spec-gates.sh` it prints 'followups: set FOLLOWUPS_FILE ... (got '')', 9 'no ## saveload-... in' lines, and ~15 `@origin/main` cite FAILs. Once #86 lands these cites read the new text at origin/main, so it still fails after #86: the "fails until #86/#87 land" in the PR body is wrong for this gate. Run with `FOLLOWUPS_FILE=design/FOLLOWUPS.md SL_BASE_REV=9565dc06a13cf1f9da5b21ab5122ffc4d93305b1` the gate gives 0 FAIL, rc 0 (ran it). Only the plan-saveload-gate.sh caller works, because it exports both (plan-saveload-gate.sh:33,36). The header claim "each gate runs ... with its own default spec" is false for this gate.
Fix: in spec-gates.sh after the `cd`, add
`export FOLLOWUPS_FILE=${FOLLOWUPS_FILE:-design/FOLLOWUPS.md}`
`export SL_BASE_REV=${SL_BASE_REV:-9565dc06a13cf1f9da5b21ab5122ffc4d93305b1}`
and say in the header that these two feed spec-saveload-gate (or take spec-saveload-gate out of GATES and keep the old four until the pin is settled). Fix the PR body: only preset-spec-gate fails for #87.

### M-1 scripts/plan-saveload-gate.sh (P1d line): the failure message no longer names the failing gate
Old: one `bad` per gate. New: one line "spec gates fail (...; spec-gates.txt)". Add `; tail -3 "$out/spec-gates.txt"` to the bad branch (the summary line names the gates).
### M-2 coordinator/scripts/catalog/refugium-wallet.tsv, INDEX.md, README.md still list the 19 deleted scripts and have no spec-gates.sh row (coordinator side; owed after merge).
### N-1 crates/mr-gui/tests/round_screens.rs:4930 comment cites deleted `scripts/plan-d23-timers.py`; design/IMPLEMENTATION_PLAN_mr_gui_v1.md:3085-3252,3885,3956 still instruct running the deleted tools (historic plan, left as is).

0 / 1 / 2 / 1
