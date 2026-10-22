C/I/M/N = 0/0/0/1

# Whole-diff review: refugium-wallet PR #47, fix/ratification-batch (6a4ab2c6..46433614)

Reviewer: independent adversarial (Opus). Question: does the PR do exactly what
the 2026-10-21 ratification ruling and the three STOP rulings say, correctly,
with tests that can fail? Answer: yes. No Critical, Important or Minor finding.

## (1) Strings, byte for byte; errata numbers

- Mechanical check (Python, Rust `\`-continuations collapsed): each of the four
  quoted strings in the recs file's "Changes" section occurs verbatim in the
  code (`crates/refugium-view/src/restore/texts.rs`, `create/texts.rs`, with
  `<pid>`/`<host>` as `{}`) and in the spec (`design/SPEC_ui_refugium_wallet.md`,
  line breaks and `> ` folded). 4/4 code, 4/4 spec.
- Item 15: `lock_wait_lines` `Liveness::NotRunning` arm; spec D24-E10 amended
  and "Two Refugium processes" body updated.
- Item 29: `CHECK_WAITS_CARD` in `check_gate`'s `None` arm; D24-E11 plus a
  journey row in §12.1.
- Item 34: `SAVE_WAITS_CONSENT_GUIDED` in `save_gate` (Guided) and, per the
  STOP 2 ruling, in `SaveResult::Waits` (`crates/mr-gui/src/create_round.rs:518`);
  D24-E12 plus §8.3 text.
- Item 36: `NOT_TIED_TEXT`; D24-E8 amended plus the §12.1 step 5 table row.
- Errata: base 6a4ab2c had D24-E1..E10 only (0 hits for E11+). E11 and E12 are
  the next free numbers. `gh pr list` shows no other open PR, and origin/main has
  not moved past 6a4ab2c. The header now reads "D24-E1 to D24-E12".

## (2) Do the tests fail on revert? (mutated locally, then restored; `git status` clean at 4643361)

Mutation run 1, which inverted the dialog's level test and reverted the
item 29 arm to `reason: None`:
- `ratify_item_29_check_waits_for_card` failed.
- `stop_3_check_disabled_while_refused` failed.
- `ratify_item_34_save_dialog_waits_guided_text` failed.

Mutation run 2, which inverted `save_gate`'s level test and reverted the
item 15 and item 36 texts:
- `ratify_item_34_guided_consent_text` failed.
- `stop_2_untick_keeps_card_save_waits` failed.
- `ratify_item_15_lock_holder_gone_text` failed.
- `lock_diag_liveness_other_host` failed.
- `ratify_item_36_not_tied_warns_receive` failed.
- `check_s5_2_not_every_seat_tied` failed.

All mutants were killed. Each of the 5 new rows, and each re-pinned old row,
fails when its change is reverted. Both item 34 rows also check the other
level's text, so a swapped condition is caught.

## (3) FOLLOWUPS

At base, exactly 7 lines held owed-to-brian (FU:730, 745, 758, 882, 1025, 1059,
1108). All 7 are flipped. At head, `grep owed-to-brian` gives 0. Coverage by item:

| Items | Entry |
|---|---|
| 1-8 | `rescan-offer-provisional` (item 6 also has its r1 M1 annotated) |
| 9 | `walk1-nits-provisional` STOP 1 |
| 10-26 | `pr-d-lock-diag-provisional` (item 15 changed; its r1 M1 closed) |
| 27-29 | `gui-d23-4-provisional-stops` (29 switched to B) |
| 30 | `gui-d23-6-provisional-stops` |
| 31-33 | `gui-d23-7-provisional-stops` (with M-2 annotated) |
| 34 | `fix-d23-rulings-whole-diff-deferred-minors` M-1 |
| 35 | `gui-d23-2-whole-diff-deferred-minors` M-5 |
| 36 | `gui-d23-6-whole-diff-deferred-minors` M5 |

The batch file attributes item 36's FU:944 to `gui-d23-3-whole-diff-deferred-minors`.
At base, FU:944 is in `gui-d23-6-whole-diff-deferred-minors`, and the PR closes
the right entry. `gui-d23-6-stop-1-spec-text` is updated and left open, per the
STOP 3 ruling. No extra entry is flipped.

## (4) Advice lens

- **Item 15.** The waiter could not take the lock, so some process holds it. When the
  named pid+start is dead, "another process holds the lock now" is true. The old
  text was the false one.
- **Item 29.** `inputs()` is `None` with `first_refusal()` `None` only when
  `card_values()` is empty and no card line is refused. That means the field is
  empty, holds only blank lines, or was emptied by the seed rule. "type or paste
  its strings at step 2" is followable in each case: step 2 is Card strings. The
  synced-node and job gates still come first.
- **Item 34, Guided.** The round's header has a "Guided" / "Advanced" `ModeTab`
  (`crates/mr-gui/ui/round/create.slint:269`). After a switch, the consent tick
  shows again, because `named[]` is never reset (`create/mod.rs:351,1150,1235`).
  If the drop to Guided was also a step 1 change (a `-tr` preset or slot
  `classic`), the Minted card is cleared and no wait text shows.
  - The tab is disabled only while a Mint job runs (STOP 8), which is transient.
  - In the dialog-open state the text is still true; the holder closes the
    dialog to switch.
  - In Advanced the tick is present, as before.
- **Item 36.** "Receive can refuse" is hedged and true (api::address refuses
  filled-only seats). The rest of the text is unchanged and ratified.

## (5) No behaviour beyond the switches

Code changes, besides comments and tests:
- `save_gate` (34) and `SaveResult::Waits` (34, STOP 2).
- `check_gate` None arm (29).
- Two text constants (15, 36).
- `SAVE_WAITS_CONSENT_GUIDED` added to `CreateModel::texts` (used only by the
  CHIPID text scan).

`ac808f7` (STOP 1) is comment-only: every changed `-`/`+` line of
`git diff -U0` is a `//` comment. D23-2, D23-3 and D23-8 PROVISIONAL markers
are untouched, correctly, since those items are not in this batch. The spec is
changed only in `4b2e329`.

## Findings

### N1 (Nit): flipped doc comments run past the wrapping width

The STOP 1 flip lengthened several doc-comment lines in place and did not
rewrap them. Examples:
- `crates/refugium-view/src/restore/run.rs:51-52`
- `crates/refugium-view/tests/restore_check.rs:875,884`
- `crates/refugium-view/tests/send.rs:1646,1690,1777`
- `crates/refugium-view/src/restore/texts.rs:146`

This is cosmetic only. rustfmt does not wrap comments, so the gate is green.

Fix: rewrap the comments in any later comment-touching commit. Do not fix in
this PR.
