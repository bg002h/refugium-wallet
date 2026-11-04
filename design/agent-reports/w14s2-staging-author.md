# W14S2 staging: author report

Brief: coordinator `briefs/w14s2-staging.md`. Branch `design/w14s2-staging`
from origin/main 3aa1e05. Source walk: coordinator
`handoffs/w14s2-gui-walk.md` (not edited).

## Deliverables

- `design/W14S2_LEDGER.tsv`: 100 rows (W1-W100) plus a header. It has 7
  tab-separated columns. Parked preset rows use stage `parked`; landed
  rows use `landed`; walk-only findings use `none`.
- `scripts/w14s2-ledger-check.sh`: checks every walk id once, no extra
  ids, 7 columns, the allowed class and status, superseded-by targets,
  and that each binding row has a stage. Its header lists what it does
  not check.
- `design/W14S2_STAGING.md`: six stages (S1-S6) and an Undecided list
  (U1-U19).

## Check output (`scripts/w14s2-ledger-check.sh <walk>`)

```
walk ids: 100
ledger rows: 100
binding: 71
open: 4
superseded: 25
OK
exit 0
```

The check was shown to fail, on scratch copies of the ledger, for each
planted fault: a duplicated W5 row; W8 superseded by a missing W140; W54
binding with an empty stage; a misspelled class. The first draft parsed
rows with `read`, which collapses empty tab fields (tab is IFS
whitespace), so the empty-stage plant was caught only as a column-count
error. Row checks now run in awk, and the plant reports "binding with no
stage".

## Notes for the controller

- Readings I made that a reviewer should check:
  - W37 is superseded-by-W75 (W75 makes "Alice alone, now" its own
    refuge).
  - W6 is open (the independent-seed copy question; its J1 basis was
    voided by W23).
  - W32, W42, W49, W50, W51 are superseded-by-W71 (the emergency key was
    redefined). W30, W31, W33, W35, W46 are binding and parked.
  - W91 binds for its order only; its numbers are superseded by W96.
- What mr already admits, from the mr spec, is not re-planned:
  - multi-path templates, `thresh` with timelocks, and after() AND
    older() on one path (vectors L211-214; admission L12688);
  - the §6 reorder test (around L25308);
  - relict change sent to the current epoch (around L33640).
  S2 holds only the walk's new rules.
- S1's flag is named in mr §5c, §5e, §7, §11.2 and §14 (grep of
  `--accept-creator-cannot-spend`: 21 lines). U1(a) comes from L16134-16137:
  `upgrade` takes no root, so every refuge it handles is W-LOUD, and with
  no override it would refuse them all.
- No Critical or Important found in the walk-to-ledger mapping. The open
  points are in the Undecided list, not decided here.

Counts: W items 100; binding 71; superseded 25; open 4; stages 6; undecided 19.

## Fold

Applied `architect-w14s2-staging.md`. Ledger: W6 and W73 binding (W6 S5, W73 S4);
W32, W42, W49, W50, W51 binding with stage `parked`; W37 stays superseded by W75;
W54 specs column "mr#142 stack; rw pin" and "mr-gui" dropped from its decision.
Staging note: FIXED excision moved from landed to in flight (mr#142/#144/#146,
toolkit#139); S1 redefined; S5 needs only rw and the manual; "Undecided"
replaced by "Rulings" (U1-U19, five overturned marked, U11/U12/U18 block
defaults recorded).

Check output: walk ids 100, ledger rows 100, binding 78, open 2 (W16, W44),
superseded 20, OK. The architect's "binding 76" counts neither W6 nor W73
(71+5); with both rulings applied the mechanical total is 78.
