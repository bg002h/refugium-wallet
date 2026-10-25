# Combine spec PRs #57 (D24-E35) and #58 (D24-E31), and the one-note ruling

Brief: `refugium-coordinator/coordinator/briefs/combine-57-58.md` (Brian 2026-10-25:
"Can 57 and 58 be combined? One note under last tip warning in each block").
Author: Opus agent, medium effort. Branch `spec/warnings-above-fold` (PR #57).

## 1. Merge (c6c1810)

`git merge --no-ff origin/spec/walk2-pr4` (c5baa73) into 2074f20. Two conflicts, both
in `design/SPEC_ui_refugium_wallet.md`, both a pure union; no STOP.

- Status line. #57: "D24-E1 to D24-E30 and D24-E32 to D24-E35 ... (D24-E31 is reserved
  for the last signet walk 2 fix PR and is not written yet)"; #58: "D24-E1 to D24-E34 ...
  (D24-E31, reserved for the last signet walk 2 fix PR, is that PR's: W-38)". Resolved:
  "Draft 24 stays frozen; D24-E1 to D24-E35 are its only changes, each marked in the text
  with its id (D24-E31, reserved for the last signet walk 2 fix PR, is that PR's: W-38):".
- Errata blocks, both appended before "> The fold table is §15". Both kept verbatim, in
  the order D24-E35 then D24-E31, so D24-E31's build impact stays last before "The fold
  table", where `spec-d24-e31-check.py` ends its split.
- Verified mechanically: merged spec vs #57's head removes only the 3 status-line lines;
  vs #58's head removes the status line plus 9 lines, every one of which #57's own side
  removed from the merge base (0 lines removed by neither). `design/FOLLOWUPS.md` merged
  cleanly.
- Both checks pinned their side's status line; updated in the merge commit to the merged
  line (`spec-d24-e35-check.py`: "D24-E1 to D24-E35 are its only changes" and "D24-E31,
  reserved ..., is that PR's: W-38"; `spec-d24-e31-check.py`: "D24-E1 to D24-E35").

## 2. Ruling fold (adab1cd, `spec: D24-E35 (c) one note per block (Brian 2026-10-25)`)

"Block" read as each place that shows warning lines outside a disclosure (places 1 to 5
and Minted's item 5): the note stands once there, directly under the last tip warning
line; with two tip warning lines, under the second, none under the first. Changed:
D24-E35 (c) (cites the ruling verbatim), §4.1.1 "The note under a tip warning", §8.3
Minted item 5, build impact item 7 (row renamed `create_tip_note_under_last_tip_warning`,
one-note case, mr-gui rows check one note under the last block), and FOLLOWUPS'
item 7 line and P-28 line. P-28 is left `owed-to-brian` (the check requires it and the
brief did not change it); the placement is now Brian's, so the coordinator may close it.

`spec-d24-e35-check.py` adds 8 one-note text checks, 8 refusals of two-note phrasings and
2 FOLLOWUPS checks. Two-note reading (the merge commit's spec and FOLLOWUPS, via
`SPEC=`): rc=1, 18 FAIL (every new check). This head: rc=0.

## 3. Checks (head adab1cd, one capture)

- `spec-d24-e35-check.py --followups design/FOLLOWUPS.md`: rc=0
- `spec-d24-e31-check.py --followups design/FOLLOWUPS.md`: rc=0 ("PASS: 0 failed")
- `spec-walk2-pr3-check.py --followups design/FOLLOWUPS.md`: rc=0
- `ci/code-docs-check.sh`: rc=0 ("ok (214 code files, 357 docs files, 21 listed as code)")
- `ci/run-decision-test.sh`: rc=0
- refugium-view `create_round` + `wizard_texts` (the tests that read the spec):
  109 run, 109 passed

## 4. PRs

Pushed. #57 retitled "spec: D24-E35 + D24-E31 (warnings above the fold; W-38 stuck
Shift)", body gains "Combines #58 (Brian 2026-10-25)"; OPEN, draft. #58 CLOSED with the
comment. `spec/walk2-pr4` kept (c5baa73).
