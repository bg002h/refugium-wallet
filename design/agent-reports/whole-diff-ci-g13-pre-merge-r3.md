# Fold review r3: ci-g13-pre-merge (coordinator fold 8b7fcfe5)

**0C / 0I / 0M / 0N**

Fold accounting: nothing found, so none from 8b7fcfe5 (authored by the
coordinator, Opus, medium effort). Reviewer: Opus. Read-only, nothing
committed.

Question: does 8b7fcfe5 close r2 I-1, I-2 and I-3 without adding a way for a
refugium-wallet PR to merge a head that has not passed G-13 (or CI), or a way
for these scripts to wrongly refuse a green PR?

Answer: yes. All three are closed. The fold adds no merge path and no wrong
refusal of a green PR. This holds both before and after PR #45 (the fold does
not touch g13-gate.sh or anything that depends on the trigger set).

## r2 findings

- **I-1 closed.** Both scripts now compute
  `D=$(dirname "$(readlink -f "$0")")` before `cd "$1"`, so a relative `$0`
  resolves against the caller's cwd (the coordinator dir, as printed). The new
  guard `[ -x "$D/g13-gate.sh" ] || { ...; exit 1; }` fails closed with a
  message that names the problem. The coordinator machine-checked that both
  invocation forms pass the guard (settled). `readlink -f` also follows a
  symlinked `$0` to the real dir.
- **I-2 closed.** Mode 100644 to 100755 in the diff. On disk all three files
  are `-rwxr-xr-x`.
- **I-3 closed.** In ci-merge-tail.sh, `[ ${#head} -eq 40 ]` comes right after
  `head=` (line 18), before the diff check (19), the G-13 gate (21) and the
  pinned merge (22). So an empty or partial head now refuses before any of the
  three fail-open steps in r2. `head` is from `$(...)`, which strips the
  trailing newline, so a real sha is exactly 40 characters and a green PR is
  not refused. GitHub repos use SHA-1, so 40 is the right length.

## New lines checked, not findings

- **ci-merge.sh `[ ${#FULL} -eq 40 ]`.** This is placed after the G-13 gate and
  before the `case`. When `gh pr view` fails, `R` is empty and FULL is empty,
  so the script refuses. The `case` already refused there, so this check only
  makes the message clearer. If `headRefOid` were null, jq's `null + " n=..."`
  gives `" n=..."`, so FULL is empty and the script refuses. A real head
  passes. Nothing changes on the merge path: FULL is still tied to `"$4"*` by
  the `case` and pinned by `--match-head-commit`.
- **Guard placement.** The guard runs before `cd`, `sleep` and any `gh` call,
  so a missing gate refuses before anything has side effects. `set -u` is
  unchanged.
- **r2's optional defence in depth** (g13-gate.sh refusing an H shorter than 7)
  was not taken. That is fine here: tail now always passes 7 characters, and
  ci-merge.sh's `$4` handling is unchanged by this fold (out of scope).
- **r1 M-1..M-4 and N-1:** this fold makes none of them worse.
