architect claude-opus-5-5: 2 answered; 0 prior rulings changed

# Architect rulings on W2 plan review r3: I-4 and I-6

Architect: Claude Opus 5.5 (claude-opus-5-5). Worktree /scratch/cache/wt-rw-w2-plan, head 9bf52db.
Inputs: design/agent-reports/review-w2-plan-r3.md:25-29 (I-4), :35-39 (I-6); spec §W2-7 item 4 (L279-283),
§W2-11 item 3 (L407), §W2-17 (L615, L632), §W2-21 row `w2_handback_refusals` (L766), §W2-26 (L1076-1082), L862-863;
plan L429-438 (class rule), L451-453 (Probe), L398 (L5), L402 (L9) (line numbers at 9bf52db).
Nothing here is Brian's product call: I-4 is process; I-6's fill words the brief gives to the architect, and they
go to the WORDING_REVIEW master list for his later pass (row text below).

Scratch: /scratch/cache/r3-fix-arch-git (a `git clone --shared` of the worktree at 9bf52db; the gate needs git for
its cites), with the reviewer's fix.py (I-1, I-2, I-3, I-5) applied first, then
/scratch/cache/r3-fix-arch-tools/arch_fix.py (these rulings; it asserts every old text occurs exactly once).
Combined diff: /scratch/cache/r3-fix-arch-tools/arch.diff. The spec keeps 1125 lines (no coverage line moves).

## I-4: source of the tests-that-change list

**Ruling: confirm the reviewer's spike, tightened.** Before A1's RED commit the implementer writes A1's model as an
uncommitted spike, runs both crates' suites once with `--no-fail-fast` to a file, takes exactly the existing tests
that fail as the list, restores the tree, and the RED commit quotes the run's Summary line.
**Reason:** only the real model shows which tests the model breaks; the class rule (not the list's source) is the
guard, and a spike that is too small or too large ends in a STOP, never in an edited test. The spike keeps the
rewrites in the RED commit, where they are seen to pass on today's code.
Two things the reviewer's text leaves open, fixed here: (a) nextest stops at the first failure by default (the
repository has no `.config/nextest.toml`), so a run without `--no-fail-fast` gives a short list that looks
complete; (b) a test that passes in the spike but fails at A1 GREEN is now named a STOP too.
Rejected: list from the GREEN run, committed in GREEN (the rewrites would never be seen passing on old code);
list from a grep for `fill_keys`/`type_key` users (misses tests that reach records another way).

Spec erratum (W2 spec itself, in place, same line count; not an E-W2 erratum of a shipped spec):

- File design/SPEC_w2_mr_gui_sitting.md, §W2-26 class rule (L1081). Old:
  `  lists each such test by name from a RED run of both suites; a test that changes outside`
  New:
  `  lists each such test by name from one run of both suites with A1's model in place, made before A1's RED commit (a RED stub fails none); a test that changes outside`
- Same file, "does not cover" list (L863). Old: `complete (the plan's RED run is).`
  New: `complete (the run before A1's RED commit is).`

Plan (file design/PLAN_w2_mr_gui_sitting.md):

- Class rule bullet (L432-436). Old (exact, five lines):
  ```
  **The list by name** is the output of one RED run of both
    suites, `design/PLAN_w2_mr_gui_sitting-changed-tests.tsv`, committed in the A1 RED commit: columns test, file,
    class (`records` or `letters`). The plan could not make that run (the defaults need the A1 model); the letters
    class was probed on a copy of main with the first free letter moved to B (section "Probe" below). A test that fails
    in that run and is in neither class is a STOP.
  ```
  New (exact):
  ```
  **The list by name** is
    `design/PLAN_w2_mr_gui_sitting-changed-tests.tsv`, committed in the A1 RED commit: columns test, file, class
    (`records` or `letters`). No RED stub run can make it: a RED stub keeps today's behaviour (row `w2_make_defaults`:
    `make` none), so it fails no records test. Before the RED commit the implementer writes A1's model as an
    uncommitted spike, runs `nix develop .# -c cargo nextest run --locked -p refugium-view -p mr-gui --no-fail-fast -j 8`
    once to a file (`--no-fail-fast`: a run that stops early gives a short list), takes exactly the existing tests that
    fail in it as the list, and restores the tree; the RED commit (the TSV, the helpers, the rewrites, the stubbed
    rows) quotes that run's Summary line in its message, and the GREEN writes the model again. The letters class was
    also probed on a copy of main with the first free letter moved to B (section "Probe" below). A test that fails in
    the spike run and is in neither class, or fails at the A1 GREEN and is not on the list, is a STOP.
  ```
  (The fence above is this report's only; the plan text carries none.)
- Probe section (L451-453). Old: `probed before the A1 model exists: the A1 RED run lists it, and the spec's rule decides it.`
  New: `probed before the A1 model exists: the spike run of the class rule above lists it, and the spec's rule decides it.`

Printed command run (on unmodified code, archive copy /scratch/cache/r3-fix-arch, exactly as printed):
`cargo nextest run --locked -p refugium-view -p mr-gui --no-fail-fast` inside `nix develop .# -c` (without `-j 8`;
log /scratch/cache/r3-fix-arch-spike-run.txt): `Summary [ 281.283s] 1080 tests run: 1080 passed (8 slow), 20 skipped`,
rc=0. So the command runs as printed and today's suites are green; this is the baseline the spike's failures are
read against. The spike itself (A1's model) cannot be run before A1 exists; that is the implementer's.

## I-6: the `<what differs>` fills of W2-HB-04 and W2-L-02, and legs L5 and L9

**Ruling:** each fill is a short clause that names the one part that differs, in §W2-7 item 4's order, taken
from the plan bytes and the hand-back alone (not from the draft, which the holder can have changed since export,
so a draft seed title could name the wrong seed). Keys are named `key <L>` with the plan's letter (the spec row
already says "key C's role"; the holder knows letters from the plates `SEED <L>`); a brought key (`key ?` in the
plan) takes the hand-back's letter, the one W2-S-07 showed. "phone wallet" replaces "hot block" (holder
vocabulary, W2-H-*). The count is "its number of keys is <n>" so a count of 1 reads right.
**Reason:** the reviewer's fills are nouns (`the root block`, `a hot block`) that say where, not what is wrong, use
file words a holder never saw, and do not say which way a root block differs; these name it exactly. No
may/maybe/might in any fill.
Rejected: the reviewer's noun list (above); naming keys by the draft's seed titles (wrong seed after a draft edit).

Spec (design/SPEC_w2_mr_gui_sitting.md):

- §W2-17, L615. Old: ``| W2-HB-04 | warning | `The hand-back <path> does not answer the plan exported last: <what differs>. Export the plan again and run a new sitting.` |``
  New: ``| W2-HB-04 | warning | `The hand-back <path> does not answer the plan exported last: <what differs>. Export the plan again and run a new sitting.` (`<what differs>`: the first of §W2-7 item 4, in this order: root 1, the number of keys, then each key in the plan's order by person, role and letter, then each key's seats: `it has no root 1`, `it has a root 1, and the plan has none`, `root 1's letters differ`, `its number of keys is <n>, and the plan's is <m>`, `key <L>'s person differs`, `key <L>'s role differs`, `key <L>'s letter differs`, `two keys have letter <L>`, `key <L>'s seats or their paths differ` or `it has a phone wallet, and the plan has none`; `<L>`: the plan key's letter, or for a brought key (`key ?`) the hand-back's) |``
- §W2-17, L632. Old: ``| W2-L-02 | warning | `Adding the label changed the card, so it was not added: <what differs>. The card stays as it was.` |``
  New: ``| W2-L-02 | warning | `Adding the label changed the card, so it was not added: <what differs>. The card stays as it was.` (`<what differs>`: `the set id differs`, else `card string <n> differs`, `<n>` the first place, from 1, in step 4's list where the two runs' strings differ, a string one run lacks counting as different) |``
- §W2-21 row `w2_handback_refusals`, L766. Old: `(4) W2-HB-04 naming key C's role;` New: ``(4) W2-HB-04 with `key C's role differs`;``

Plan (design/PLAN_w2_mr_gui_sitting.md), the first four cells of each leg (the last two cells unchanged):

- L5 (L398). Old: ``| L5 | w2_handback_refusals | five hand-edited copies of `handback-example.txt`: root block removed; `letters` changed; one key removed; a `record` seat path changed; a `hot` block added | each: W2-HB-04 whose `<what differs>` holds `root`, `letters`, `key`, `record` or `hot` |``
  New: ``| L5 | w2_handback_refusals | five hand-edited copies of `handback-example.txt`: root block removed; root 1's `letters` changed; key C's block removed; a path in key D's `record` line changed; a `hot` block added | each, in that order: W2-HB-04 whose `<what differs>` is `it has no root 1`, `root 1's letters differ`, `its number of keys is 2, and the plan's is 3`, `key D's seats or their paths differ`, `it has a phone wallet, and the plan has none` |``
  (Key C is removed, not D, so root 1's `letters B,D` still match and the count check is the first that fails.)
- L9 (L402). Old: ``| L9 | w2_label_offer | Cancel at T24's warning; a fake api returning another card; a hand-back with no `root` block | no second run; W2-L-02 and the first card stays; no offer |``
  New: ``| L9 | w2_label_offer | Cancel at T24's warning; a fake api returning the same set id and another card string 1; a hand-back with no `root` block | no second run; W2-L-02 with `card string 1 differs`, and the first card stays; no offer |``

WORDING_REVIEW.md rows (master list, mnemonic-refugium design/WORDING_REVIEW.md; the controller appends; one line each,
in the format of the BD-W rows):

```
### W2 hand-back and label fills (architect r3 I-6, Claude Opus 5.5 claude-opus-5-5, 2026-11-17; 12 wordings, W2-HB-04-F1 to F10, W2-L-02-F1 to F2; one line each)
- **W2-HB-04-F1** (mr-gui, W2-HB-04 `<what differs>`: the plan has root 1, the hand-back has no root block; SPEC_w2 §W2-17): > it has no root 1
- **W2-HB-04-F2** (mr-gui, W2-HB-04 `<what differs>`: the hand-back has a root block, the plan none; SPEC_w2 §W2-17): > it has a root 1, and the plan has none
- **W2-HB-04-F3** (mr-gui, W2-HB-04 `<what differs>`: root 1's `letters`; SPEC_w2 §W2-17): > root 1's letters differ
- **W2-HB-04-F4** (mr-gui, W2-HB-04 `<what differs>`: key count; SPEC_w2 §W2-17): > its number of keys is <n>, and the plan's is <m>
- **W2-HB-04-F5** (mr-gui, W2-HB-04 `<what differs>`: a key's person; SPEC_w2 §W2-17): > key <L>'s person differs
- **W2-HB-04-F6** (mr-gui, W2-HB-04 `<what differs>`: a key's role; SPEC_w2 §W2-17): > key <L>'s role differs
- **W2-HB-04-F7** (mr-gui, W2-HB-04 `<what differs>`: a lettered key's letter; SPEC_w2 §W2-17): > key <L>'s letter differs
- **W2-HB-04-F8** (mr-gui, W2-HB-04 `<what differs>`: a brought key read with another key's letter; SPEC_w2 §W2-17): > two keys have letter <L>
- **W2-HB-04-F9** (mr-gui, W2-HB-04 `<what differs>`: a key's record seats or paths; SPEC_w2 §W2-17): > key <L>'s seats or their paths differ
- **W2-HB-04-F10** (mr-gui, W2-HB-04 `<what differs>`: a hot block the plan lacks; SPEC_w2 §W2-17): > it has a phone wallet, and the plan has none
- **W2-L-02-F1** (mr-gui, W2-L-02 `<what differs>`: the label run's set id; SPEC_w2 §W2-17): > the set id differs
- **W2-L-02-F2** (mr-gui, W2-L-02 `<what differs>`: the first differing card string, from 1; SPEC_w2 §W2-17): > card string <n> differs
```

## Gate (both rulings and I-1, I-2, I-3, I-5 applied; /scratch/cache/r3-fix-arch-git)

`PLAN=design/PLAN_w2_mr_gui_sitting.md SPEC=design/SPEC_w2_mr_gui_sitting.md COV=design/PLAN_w2_mr_gui_sitting-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-w2-gate.sh static`
(full output /scratch/cache/r3-fix-arch-gate2.txt):
```
ok   spec gate: spec-gate-w2: cites 58, quotes 22, symbols 28, file keys and flags 63, texts 70, trace rows 48, stops 12, build impact 19; 0 failure(s)
ok   spec gate self-test
ok   plan-w2-check.py: RESULT ok
ok   ci/code-docs-check.sh
RESULT ok (static)
```
The static gate does not check whether a fill is what §W2-7 means (its header, "does not cover"); the fills are
checked here by hand against §W2-7 item 4 and §W2-11 item 3, and the fill strings are pinned at build by
`w2_texts_unique` and legs L5, L9.

## Fold notes

- Transcription: apply fix.py (reviewer) then arch_fix.py, or the old -> new texts above; arch_fix.py asserts each
  old text once, so a fold against a moved text fails loudly. The fold commit's message carries the gate output above.
- Not a fold item: the WORDING_REVIEW rows (controller, direct-to-master record in mnemonic-refugium).

## Essential files

- /scratch/cache/r3-fix-arch-tools/arch_fix.py:1-55 (the exact fix texts, executable)
- /scratch/cache/wt-rw-w2-plan/design/SPEC_w2_mr_gui_sitting.md:279-283, 407, 615, 632, 766, 862-863, 1076-1082
- /scratch/cache/wt-rw-w2-plan/design/PLAN_w2_mr_gui_sitting.md:398, 402, 429-438, 451-453

Counts: 0 Critical, 0 Important, 0 Minor, 0 Nit; 2 rulings (I-4 confirmed with two tightenings, I-6 new wording);
0 STOPs for Brian.
