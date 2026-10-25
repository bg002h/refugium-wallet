# D24-E35 spec review r1 fold

Fold author: Opus, medium effort, 2026-10-25. Branch `spec/warnings-above-fold` (PR #57),
from 9b1e941. Fold commit 37e8e3d. Brief:
`refugium-coordinator/coordinator/briefs/warnings-above-fold-spec-r1-fold.md`, plus two
coordinator messages relaying Brian's rulings of 2026-10-25 (M-4 folded, not deferred; mr's
missing "days" fixed upstream).

## What was folded

| Finding | Change |
|---|---|
| M-1 | D24-E35 (a): "The path call's warning lines are those of the call as made, at the tip its panel's `tip =` line names" (the call is not made again when the session tip moves). Verified that the path call's panel holds a `tip = ` line (`create_round.rs` `step3_path_line_panel`, `lines[2]`). |
| M-2 | Build impact item 4's parenthetical is now the review's sentence. |
| M-3 | New items 5 (`create_step3_other_warnings_on_screen`, place 2) and 6 (`create_usage_warnings_on_screen`, place 4), with FOLLOWUPS lines. Item 1's constructed code 1 panel is now stated to be `PathLine::Other` (its failure line is not mr's path line). Note: mr-gui uses only `RealApi` (`create_round.rs` L81), so both rows need a scripted result; the items say the plan names that seam. |
| M-4 | **Folded at the owner's word** (Brian 2026-10-25), not deferred. New part D24-E35 (c) and §4.1.1 paragraph "The note under a tip warning": under each of mr's tip warning lines shown outside a disclosure on Create (places 1 to 5 and Minted item 5) stands Brian's fixed note, in the hint role (§5.2 [D24-E19]), with no icon, not a selectable block (§5.5 [D24-E30], [D24-E32 (10)]), not in the panel or "Copy all". PROVISIONAL P-28 (FOLLOWUPS `walk2-fix-provisional`). Build impact item 7 (`create_tip_note_under_each_tip_warning`, plus look checks in the mr-gui rows of items 1, 2, 3, 5 and 6). A tip warning line is defined by its three prefixes (`warning: tip height `, `warning: the tip's time is `, `warning: this release's anchor is `), from mr-codec 922027fe `tip.rs` L236-269, `error.rs` L4218-4222, `app/create.rs` L1928-1929. Verified on 5699e02 before writing: the Node screen's button label is "Connect" (`node.slint` L330) and the session tip comes from `getblockchaininfo`'s `blocks` and `mediantime` (`checks.rs` `tip_checks`, set at Connect and by a job that sets the session tip, `job.rs`). |
| N-1 | The letter table's disclosure (`LetterTableDisclosure`, fixed `letter_table()`, no call) added to "No other disclosure holds one". |
| N-2 | "already shows its lines but the set-end line (item 5; P-15, P-27)"; the sentence also says (c) adds a note there. |
| Design concern | Per Brian's later ruling, not `deferred-minor`: build impact item 8 (owed-to-build, cross-repo, owner mnemonic-refugium) bumps mr-codec to the rev from `fix/tip-warning-days`, re-vendors and updates tests quoting the line. No spec text quotes the line's end ("more than 180"); the check script now fails if one does without "days". |

The `warnings-above-fold-spec-r1-deferred-minors` section was not written: with M-4 folded
and the design concern made a build item, it would be empty.

## Readings for the reviewer

- "Directly under each tip warning" is read literally: two tip warning lines get two
  notes. P-28 lists "one note under the last tip warning of a result" as the alternative.
- Scope is Create only, as relayed; Restore, Balance, Receive and Send are stated unchanged.
- The note tells the holder to "press Connect again", which is the Node screen's button
  (not on Create). That is Brian's text; flagged only so the advice lens can check it.

## Checks (captured once, grepped)

- `python3 scripts/spec-d24-e35-check.py --followups design/FOLLOWUPS.md`: exit 0, 108 ok,
  0 FAIL. Against the pre-fold spec (`SPEC=` HEAD copy): 12 FAIL.
- `python3 scripts/spec-walk2-pr3-check.py --followups design/FOLLOWUPS.md`: exit 0, 0 FAIL.
- `bash ci/code-docs-check.sh`: exit 0. `bash ci/run-decision-test.sh`: exit 0, 0 FAIL.
