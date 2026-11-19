Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-17. Second attempt: fold DONE, no STOP raised. Fold commit c106baf on spec/w2-mr-gui-sitting (head before: 7738941).


## Ruling -> sections changed (design/SPEC_w2_mr_gui_sitting.md)
- Item 1 (STOP-1,2,3,4,6,10,11): RULED line appended in §W2-24; no other change.
- Item 2 (STOP-5 + grown emergency key): §W2-24 STOP-5 consequence reworded + RULED; §W2-5 "Person and role" sentence; §W2-23 item 16 (W1 small-fix, ST-PP-05 + one test row, test row name left to the W1 plan); §W2-25 E-W2-9 (B51, justification verbatim); §W2-27 B51 line.
- Item 3 (STOP-7): §W2-12 plate tick bullet; W2-H-06 in §W2-17 (verbatim; brought-parent fill per architect Q2); STOP-7 RULED.
- Item 4 (STOP-9): §W2-0 scope, §W2-12 "No hot block" (one action), phone-wallet-only paragraph deleted, §W2-15 `hot` key (second plan removed, `declined` added), W2-H-03 replaced verbatim, W2-H-04 deleted, F1 (`hot-floor-by-letter` removed), row w2_hot_only_sitting deleted, §W2-25 E-W2-10, §W2-27 B44 line, STOP-9 rewritten. No other part depended on the hot-only sitting (the brought-parent `hot ?` case is handled by Q2, below), so no STOP.
- Item 5 (STOP-12): approved texts untouched; STOP-12 RULED line; §W2-17 intro sentence.
- Item 6 + 8 Q1 (STOP-8 / STOP-A): §W2-6 first Linux bullet replaced by the architect's merged text (script, PATH filter, hold, 2-second watch); W2-SI-06 (hold prompt) and W2-SI-07 (verify spawn text) added to §W2-17; §W2-10 action 1; rows w2_spawn_argv (replaced), w2_spawn_holds, w2_spawn_early_exit (new), w2_check_plate_spawns (W2-SI-07); coverage paragraph, §W2-22 "does NOT check", §W2-23 item 7; §W2-23 item 17 (W1 note §2.2 erratum); STOP-8 RULED line.
- Item 8 Q2 (STOP-B): §W2-12 Words bullet, W2-H-02 bullet, "I1's hot block" (hot ? with no length or floor), new "brought parent's phone wallet seed is brought" paragraph; W2-H-07, W2-H-08 in §W2-17; row w2_hot_brought_plan_block (new), w2_hot_plan_block (W2-H-06), w2_hot_missing; coverage paragraph; §W2-23 item 18 (W1 items 1-8, ST-HOT-06/07/08/03 texts); §W2-25 E-W2-11 (B42); §W2-27 B42 line.
- Item 7: every STOP-1..12 has a RULED line; header paragraph says none is open.

## STOPs raised
None.

## Gate
scripts/spec-gate-w2.sh exit 0 (output in /scratch/cache/gate-w2.out): `spec-gate-w2: cites 53, quotes 22, symbols 27, file keys and flags 61, texts 63, trace rows 42, stops 12, build impact 18; 0 failure(s)`. `--self-test`: every planted fault caught. The gate itself needed no change. No line-numbered cite to this spec exists elsewhere in the repo (grepped).

## Judgement notes (not STOPs; for the reviewer)
- Ids for the two new texts are mine: W2-SI-06 (hold prompt), W2-SI-07 (verify spawn).
- W2-SI-07 is written to show the command and the "Copy the command" button, as W2-SI-02 does ("in place of W2-SI-02"); the 2-second watch applies to verify spawns too.
- Quote rows Q17/Q18 (shipped ST-HOT-03 text) stay: they quote shipped W1; E-W2-10 names Q17.
- Row w2_hot_brought_plan_block gained "W2-H-06 without ` (seed <L>)`" and "W2-H-02 not shown" beyond the architect's row text (coverage of the approved fill).


(N-1: Q17/Q18 are quote rows no spec sentence uses; pre-existing. N-2: the W1 test-row name for item 16 is left to the W1 plan.)
**0C/0I/0M/2N**
