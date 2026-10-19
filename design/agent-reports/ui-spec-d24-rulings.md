# UI spec draft 24, Brian's MD24 rulings (2026-10-19), record

Author: Opus, high effort. Brief: `refugium-coordinator/coordinator/briefs/gui-ui-spec-d24-rulings.md`.
Branch `spec/ui-d24-simplify` (PR #22), from 0df4955. Commit 0305470 (spec +
FOLLOWUPS). Line numbers are `design/SPEC_ui_refugium_wallet.md` at 0305470.

## Rulings

| Ruling | Contradicts spec text? | What changed, lines |
|---|---|---|
| MD24-2 local elapsed-time display | yes: recommendation (a) had no display ("a fixed text and waits"), and item 6's text "This can take hours; Refugium waits until it ends." | New §12.1 paragraph "Elapsed-time display" (L3571-3589): text "Core is scanning; this can take hours; keep Refugium open." and "Elapsed: <h> h <mm> min" (monotonic clock, redrawn once a minute); starts at the run's first `importdescriptors` (item 6) or item 5a's first `rescanblockchain`; item 7's passes inside it; stops when the run ends (rows E13, E14, E18, E22); shows on step 6 under the item's text, and on §12.2/§12.3 under items 3 and 4; no Core call, not a job, not a poll. Item 5a (L3540-3542) and item 6 (L3554-3557, with Why: replacing the old wait text) point to it; row E11 (L3631); §12.2 items 3, 4 (L3691, L3693-3694); §4.2.1 "No background watching" (L555-557, Why:); MD24-2 entry marked ruled (L4161-4164) |
| MD24-3 S3 binds only the watch wallet | no contradiction; the ruling asks for the text | §12.1 "One setup per session" (L3415-3419): Create mints and re-mints freely, a Minted card neither sets nor changes the session's setup, Why: minting touches no Core state (Mint reads only the tip, makes no wallet). Entry marked ruled (L4173-4174) |
| MD24-4 no Start over; restart the app | no spec text affected | entry marked ruled (L4182) |
| MD24-5 Balance and Receive read on open and Refresh only | no spec text affected (§12.2 "Reads" already says so) | entry marked ruled (L4188) |
| Closing line and status block | the "confirmation is asked" line was stale | L4224-4226 (ruled MD24-2 to 5); status block L277-279 cites this record |
| Deferred minors | n/a (FOLLOWUPS) | 24 items tagged `[d24]` (r2 create M-3: `[d24: legend part]`), the record `ui-spec-d24-author.md` §5's "still apply (re-own)" list: r1 create M-1, M-4, M-5, restore M2, M3; r2 create M-1, M-2, M-3, N-1, restore M1, M5, M6, send M-2; r3 create M-1, M-3, restore M1, send M-3, N-1; r4 create M-1, M-2, restore M1; r5 restore M2; r6 send M-2; r10 restore N1. Each affected entry's Owning phase line now says items marked [d24] belong to "GUI plan re-fold onto draft 24", re-graded first by the draft 24 reviewers. The 5 items S1 removed (r3 send M-1, M-2; r4 send M-3; r5 restore M1; r5 send M-1) are untouched |
| `gui-electrum-backend-option` | n/a | new FOLLOWUPS entry, status open, owning phase "a later GUI round", Brian's text |

Choices made inside MD24-2's delegated "where, when": the display runs once per run
from its first long call (not reset per call) to the run's end; it also shows under
§12.2/§12.3's place-of-amounts text (Receive and Send follow Balance's text), so the
"keep Refugium open" line is seen wherever the holder looks; item 6's own line keeps
its first sentence, and the ruling's text replaces its "This can take hours; Refugium
waits until it ends."

## Notes

- This branch's FOLLOWUPS is main's: the "UI spec draft 24" owner exists only in the
  plan's "D23 follow-up reconciliation" table on `origin/plan/ui-create-restore`. The
  re-owning above is therefore per item, by tag, on main's entries (owner there was
  "GUI plan update (create/restore)"). The brief's "~18" is 24 by that list.
- No new Core fact added.

## Machine check

```
$ python3 design/agent-reports/ui-spec-create-restore-cite-check.py   # on 0305470
mr citations: 53, misses: 0
rpc misses: 0          (exit 0)
```

## STOPs

None.
