# FIX: rw-6, `run.sh --visible-wallet-only` diagnostics (RW-24, RW-25)

Author: Claude Sonnet 5.5 (`claude-sonnet-5-5`), 2026-12-14. Track: small-fix, review class D (CI tooling). Branch for the build:
`fix/rw-daybreak-run-diagnostics` (this branch carries only this doc). Source rulings: `grade-daybreak-rw-1214.md` rows RW-24 (M) and RW-25
(N), Q5, PR-plan row 10; `triage-daybreak-rw-b-1214.md` rows RW-24, RW-25 and its hunk list (:49-50). Astra's text:
`rw-current.patch`, third `run.sh` hunk (the one in the `case` block).

## Base and order

- This doc's branch is cut from rw#308's head `96c379b41161f39c14c0573e2eac82ac4f211adf` (`fix/fresh-personal-kit-1214`, OPEN when written; rw
  main is `e20d6b2d`). All line numbers below are that head's `ci/fresh-recovery/wallet_surface/run.sh`.
- **The builder rebases on rw main after #308 merges** (`git rebase --onto origin/main 96c379b4`), re-cites the lines, and re-runs the RED rows.
  rw#308 edits only `run_personal_kits` (lines 113-130); this fix edits only the `--visible-wallet-only` branch (lines 132-140). The
  layer's hunk applies to #308's head with offset -1 (checked with `patch`).
- rw-6 lands **before** rw-7 (`fix/rw-daybreak-heir-payment`, RW-02/03). Both edit the `case ${1:-all} in` block, `run.sh` lines 131-144: this
  fix rewrites lines 133 (new tool check before `install_gui`) and 139 (the one-line `FAIL` becomes a block) of the `--visible-wallet-only`
  branch; rw-7 adds the new `--visible-wallet-mature-only` branch beside it (after line 140) and, near line 44-62, `wallet_features`. rw-7
  rebases on rw-6 and must not carry the layer's third `run.sh` hunk again.

## Reading of the grade (decided by the dispatch, flagged for the coordinator)

Grade Q5 (:238-239) says the layer's `run.sh` hunk (allowlisted traceback lines plus the signing-tool check) "goes in rw-7". The grade table
(rows RW-24, RW-25) and PR-plan row 10 put both hunks in rw-6, and the dispatch names rw-6 as carrying them. This doc follows the table, the plan row
and the dispatch: **rw-6 carries both hunks; rw-7 carries neither.** If the coordinator meant Q5 literally, move the two hunks to rw-7's doc and drop
rw-6; the hunks are the same text either way.

## The change (exact text; nothing else in `run.sh` changes)

In the `--visible-wallet-only)` branch (line 132), before `install_gui` (line 133), insert (RW-25):

    # kit_spend needs all three executables in its isolated signing process.
    # A missing dependency is a preparation failure, never a failed signature.
    for tool in MS MR MNEMONIC; do
        if [[ -z ${!tool:-} || ! -f ${!tool:-} || ! -x ${!tool:-} ]]; then
            echo "FAIL visible-wallet creation missing-signing-tool" >&2
            echo "Set $tool to the prepared executable before the GUI journey." >&2
            exit 2
        fi
    done

(indented 8 spaces as in the branch). Replace line 139, `if ((rc)); then echo 'FAIL visible wallet journey (preparation or indicated stage)' >&2; fi`
(RW-24), with:

    if ((rc)); then
        # Show only allowlisted script names and numeric traceback locations.
        # A raw exception or screen dump may include the practice seed.
        sed -nE 's@^  File "[^"]*/(offline-sitting-journey|offline_sitting_gui|visible_wallet_journey|terminal|kit_spend)\.py", line ([0-9]{1,5}), in .*$@stage \1.py line \2@p' "$scratch/visible.log" | tail -6 >&2
        echo 'FAIL visible wallet journey (preparation or indicated stage)' >&2
    fi

The sed pattern is the layer's (`[^"]*/` where the triage quote abbreviates the path with `...`). `exit "$rc" ;;` (line 140) is unchanged.
Both hunks together equal the layer's third `run.sh` hunk byte for byte (`patch` of it onto #308's head, then `cmp` against this text: identical).

Behaviour, all decided here:
- Tool check: a tool variable that is unset, empty, not a regular file (a directory, a missing path) or not executable stops the branch before
  `install_gui` and before the journey, exit 2, the two lines above on stderr, naming the first failing tool in the order MS, MR, MNEMONIC. A tool set
  to a symlink to an executable file passes (`-f`, `-x` follow links).
- Stage lines: on a non-zero journey exit, up to the last 6 traceback frames in `visible.log` that name one of the five allowlisted scripts print as
  `stage <script>.py line <N>` (N is 1 to 5 digits) on stderr, oldest first, then the unchanged FAIL line. A frame in any other file prints nothing.
  The exception line and every other log line stay in RAM. The exit code is still the journey's (`exit "$rc"`).
- A passing journey prints what it printed before; the FAIL line and stage lines appear only when `rc` is non-zero.
- Exit code 2 is new for this branch; its only caller, `fresh-run.sh:43` (`gui-journey`), maps any non-zero exit to `FAIL fresh-gui-journey`.
  `ci-fresh.sh` passes the environment through; `prepare.sh` already exports MS, MR, MNEMONIC (triage RW-25), so a prepared run never hits the new check.

No spec, manual, mr/md-cli flag or helper change: no toolkit manual lockstep. No holder text: every added line is CI log output of the fresh-recovery
driver, not a wallet screen (no WORDING_REVIEW rows; the secret-safety of the stage lines is by the sed allowlist, tested below).

## Holder-visible and journey surfaces (lessons 452, 460)

Holder-visible screens or texts added or changed: none. Greps on this branch (`96c379b4`) for the changed strings
(`visible wallet journey`, `missing-signing-tool`, `fresh-gui-journey`, `stage .*\.py line`) over the whole tree outside `.git` and `target`:
the only hit for the old FAIL line is `run.sh:139` itself; `fresh-gui-journey` is printed by `fresh-run.sh` from the exit status and is not matched by
any driver. The drivers `scripts/offline-sitting-journey.py`, `scripts/offline_sitting_gui.py`, `scripts/visible_wallet_journey.py`, the regtest
drill scripts and `ci/fresh-recovery/` do not read the new lines. Expected driver result: unchanged on a passing run (journey stdout and exit code
identical); on a failing run, extra `stage ...` lines on stderr before the unchanged FAIL line.
`run.sh` **is** the fresh-recovery driver, so the PR's landing needs **one fresh-recovery run on its head** (below).

## Tests (new file; the only test change)

New file `ci/fresh-recovery/tests/visible-wallet-diag-test.sh` (text in the appendix; the builder commits it as printed, same style as
`alert-test.sh`). It cuts the `--visible-wallet-only` branch out of `run.sh` by its label and its closing `exit "$rc" ;;`, and runs it with a stub
`install_gui` and a stub `offline-sitting-journey.py`; nothing is built. No existing test changes. Row names (the function names in the file):

| Row | Stub | Expected on the fix |
|---|---|---|
| `visible_wallet_diag_prints_stage` | journey raises `RuntimeError("CANARY-SEED abandon abandon about")` from `f()` at module line 3 | rc 1; lines `stage offline-sitting-journey.py line 3` and `line 2`, then the FAIL line; no `CANARY`, no `abandon` anywhere |
| `visible_wallet_diag_stage_allowlist_and_tail` | prints 8 `kit_spend.py` frames (lines 10..80) and one `other.py` frame, exit 1 | rc 1; `kit_spend.py` lines 30..80 print, line 20 does not; no `other.py` line; FAIL line |
| `visible_wallet_tools_check_unset_MS` / `_MR` / `_MNEMONIC` | each tool empty in turn, journey stub would write a marker file | rc 2; the missing-signing-tool line and `Set <tool> to the prepared executable before the GUI journey.`; marker absent (journey never ran) |
| `visible_wallet_tools_check_missing_file` | `MS` = nonexistent path | rc 2, `Set MS ...`, marker absent |
| `visible_wallet_tools_check_not_executable` | `MR` = a mode-600 regular file | rc 2, `Set MR ...`, marker absent |
| `visible_wallet_tools_check_directory` | `MNEMONIC` = a directory | rc 2, `Set MNEMONIC ...`, marker absent |
| `visible_wallet_diag_pass_through` | all tools present; journey prints `PASS visible-wallet creation made-up-stage` | rc 0; that line; no FAIL (control: green before and after) |

The tests run only the branch text, so they do not prove the real journey; the fresh-recovery run below does.
rw-7 rewrites this branch into a shared function and must keep this test green or re-cut it.

### RED on today's code (run on `96c379b4`; the draft file of the appendix, `run.sh` unchanged)

Command (from the worktree root; the builder runs it as printed after creating the test file):

    bash ci/fresh-recovery/tests/visible-wallet-diag-test.sh ci/fresh-recovery/wallet_surface/run.sh; echo rc=$?

Result when written: `visible-wallet-diag-test: 1 passed, 8 failed`, rc 1. Eight RED (`visible_wallet_diag_prints_stage`,
`visible_wallet_diag_stage_allowlist_and_tail`, the three `_unset_` rows, `_missing_file`, `_not_executable`, `_directory`; the unset/file rows show rc 0 because the journey
ran), `visible_wallet_diag_pass_through` PASS (control).

### GREEN with the change (the two hunks applied to a copy of `run.sh`)

Same command on the changed copy: nine `PASS` lines, `visible-wallet-diag-test: 9 passed, 0 failed`, rc 0.

## Build gate and review

- Gate: `C/scripts/build-gate.sh <worktree> origin/main` with the `[refugium-wallet]` section of `build-gate.conf` (rw cargo inside `nix develop .# -c`).
  The change touches no Rust, so the cargo steps are the unchanged baseline; the receipt (`receipt = full`) still needs the full run on the exact head.
  Also run, once each: `bash ci/fresh-recovery/tests/visible-wallet-diag-test.sh` (9 passed), `bash ci/fresh-recovery/tests/alert-test.sh`,
  `bash ci/fresh-recovery/tests/bin-cache-test.sh` (neighbours, unchanged), and `bash -n ci/fresh-recovery/wallet_surface/run.sh`. The new test is not in
  `build-gate.conf` nor in any workflow (same gap as `rw-alert-test-not-in-ci`); the builder runs it by hand, and the FOLLOWUPS line below records the gap.
- Fresh-recovery run on the head (required, row 10): from the rw worktree root,
  `DRILL_SOURCE_PROJECT=refugium-wallet DRILL_SOURCE_TREE="$PWD" nix develop .#fresh-recovery -c ci/fresh-recovery/ci-fresh.sh nightly gui-journey`
  (the `gui-backup-journey.yml` step; `README.md` :19-21), expecting `PASS fresh-gui-journey`; the report names the head sha and pastes the PASS line.
  The planted-failure evidence is the unit rows `visible_wallet_tools_check_unset_MS` and `visible_wallet_diag_prints_stage` (RED on 96c379b4, GREEN on the hunks; both run above); a planted run through `ci-fresh.sh` is not possible because the prepared manifest re-exports MS, MR and MNEMONIC.
- Review class (run on a temporary commit of the two files, then reset): `review-class.sh` printed `D tests/docs/evidence (2 files)` (`ci/fresh-recovery/tests/visible-wallet-diag-test.sh`,
  `ci/fresh-recovery/wallet_surface/run.sh`) and `REVIEW: one scoped Sonnet review of the diff (no production code changed).` The grade's direct-fix
  suggestion (row 10) allows direct-fix; this doc is the small-fix form. The reviewer reads the sed allowlist against the secret rule (no raw
  exception text reaches CI) and that the FAIL line still prints when the log has no matching frame.
- Secrets: `SECRET none` (NON-SECRET tooling per the triage; the canary seed words appear only in the test stub and are asserted absent from output).

## Proposed FOLLOWUPS lines (list only; direct-pushed after the merge, never appended inside the PR)

    - [rw-visible-wallet-diag-and-tools-check] status=closed@<merge-sha> grade=N kind=tooling owner=none filed=2026-12-14 src=agent-reports/triage-daybreak-rw-b-1214.md repo=rw :: run.sh --visible-wallet-only now prints allowlisted stage lines on a journey error and checks MS, MR, MNEMONIC before the journey (RW-24, RW-25; rw-6).
    - [rw-visible-wallet-diag-test-not-in-ci] status=open grade=N kind=test owner=none filed=2026-12-14 src=design/FIX_rw_daybreak_run_diagnostics.md refs=rw-alert-test-not-in-ci repo=rw :: ci/fresh-recovery/tests/visible-wallet-diag-test.sh is run by hand only; no build-gate.conf extra or workflow runs it.

## Appendix: `ci/fresh-recovery/tests/visible-wallet-diag-test.sh` (the file run for RED and GREEN above)

```bash
#!/usr/bin/env bash
# Tests for the --visible-wallet-only branch of ci/fresh-recovery/wallet_surface/run.sh. The branch text is
# cut out of run.sh and run with a stub install_gui and a stub offline-sitting-journey.py; nothing is built.
# Exits nonzero, naming the case, on any failure.
# usage: bash ci/fresh-recovery/tests/visible-wallet-diag-test.sh [path/to/run.sh]
set -uo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
runsh=${1:-$here/../wallet_surface/run.sh}
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir -p "$work/wallet/scripts" "$work/bin" "$work/scratch"
# The branch: the lines after the "--visible-wallet-only)" label up to its closing ";;".
sed -n '/^    --visible-wallet-only)$/,/^        exit "\$rc" ;;$/p' "$runsh" | sed '1d; s/ ;;$//' > "$work/branch.sh"
[[ -s $work/branch.sh ]] || { echo "visible-wallet-diag-test: no --visible-wallet-only branch in $runsh" >&2; exit 1; }
printf '#!/bin/sh\nexit 0\n' > "$work/ok-tool"; chmod 700 "$work/ok-tool"
printf 'x\n' > "$work/plain-file"; chmod 600 "$work/plain-file"
passed=0; fails=0
# runbranch STUB_BODY [VAR=value ...]: stub journey = python body; sets OUT (stdout+stderr) and RC.
runbranch() {
    local body=$1; shift
    printf '%s\n' "$body" > "$work/wallet/scripts/offline-sitting-journey.py"
    rm -f "$work/ran"
    OUT=$(env MS="$work/ok-tool" MR="$work/ok-tool" MNEMONIC="$work/ok-tool" "$@" \
        bash -c 'set -euo pipefail; install_gui() { :; }; wallet=$1; bin=$2; scratch=$3; source "$4"' _ \
        "$work/wallet" "$work/bin" "$work/scratch" "$work/branch.sh" 2>&1); RC=$?
}
has() { grep -qxF -- "$1" <<<"$OUT"; }   # has LINE: OUT holds exactly that line
# check NAME CONDITION...: passes when the condition command succeeds
check() {
    local name=$1; shift
    if "$@"; then passed=$((passed+1)); echo "PASS $name"; else fails=$((fails+1)); echo "FAIL $name" >&2; printf 'rc=%s\n%s\n' "$RC" "$OUT" | sed 's/^/    /' >&2; fi
}
fail_line='FAIL visible wallet journey (preparation or indicated stage)'
canary_stub=$'def f():\n    raise RuntimeError("CANARY-SEED abandon abandon about")\nf()'
marker_stub='open("'"$work"'/ran", "w").close()'

# RW-24: a journey error prints the stage (script name and line) and never the exception text.
runbranch "$canary_stub"
t1() { [[ $RC == 1 ]] && has 'stage offline-sitting-journey.py line 3' && has 'stage offline-sitting-journey.py line 2' && has "$fail_line" && [[ $OUT != *CANARY* && $OUT != *abandon* ]]; }
check visible_wallet_diag_prints_stage t1

# RW-24: only allowlisted script names print, and at most the last six frames.
fake=$'import sys\nfor n in range(1, 9):\n    print(\'  File "/w/scripts/kit_spend.py", line %d, in g\' % (n * 10))\nprint(\'  File "/w/scripts/other.py", line 77, in h\')\nsys.exit(1)'
runbranch "$fake"
t2() { [[ $RC == 1 ]] && ! has 'stage other.py line 77' && has 'stage kit_spend.py line 80' && has 'stage kit_spend.py line 30' && ! has 'stage kit_spend.py line 20' && has "$fail_line"; }
check visible_wallet_diag_stage_allowlist_and_tail t2

# RW-25: a missing, empty, non-file or non-executable signing tool refuses before the journey starts.
for tool in MS MR MNEMONIC; do
    runbranch "$marker_stub" "$tool="
    t3() { [[ $RC == 2 ]] && has 'FAIL visible-wallet creation missing-signing-tool' && has "Set $tool to the prepared executable before the GUI journey." && [[ ! -e $work/ran ]]; }
    check "visible_wallet_tools_check_unset_$tool" t3
done
runbranch "$marker_stub" "MS=$work/nonexistent"
t4() { [[ $RC == 2 ]] && has 'Set MS to the prepared executable before the GUI journey.' && [[ ! -e $work/ran ]]; }
check visible_wallet_tools_check_missing_file t4
runbranch "$marker_stub" "MR=$work/plain-file"
t5() { [[ $RC == 2 ]] && has 'Set MR to the prepared executable before the GUI journey.' && [[ ! -e $work/ran ]]; }
check visible_wallet_tools_check_not_executable t5
runbranch "$marker_stub" "MNEMONIC=$work"
t6() { [[ $RC == 2 ]] && has 'Set MNEMONIC to the prepared executable before the GUI journey.' && [[ ! -e $work/ran ]]; }
check visible_wallet_tools_check_directory t6

# Control: all three tools present and a passing journey prints its stage line and exits 0.
runbranch 'print("PASS visible-wallet creation made-up-stage")'
t7() { [[ $RC == 0 ]] && has 'PASS visible-wallet creation made-up-stage' && [[ $OUT != *FAIL* ]]; }
check visible_wallet_diag_pass_through t7

echo "visible-wallet-diag-test: $passed passed, $fails failed"
(( fails == 0 ))
```
