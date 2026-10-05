# RECHECK-1035 (Sonnet, changed lines of the P-13 fold only)

Verbatim report. Minors 1-3 folded in the same commit; Nit 1 left (verbatim addendum text); Nit 2 is the framework thread's (addendum not edited here).

RECHECK-1035: 0 Critical, 0 Important, 3 Minor, 2 Nit. The changed lines are faithful to the decision and the addendum.

Faithful:
- The §10.1 residual bullet (SPEC_ui:2368-2372) matches addendum P-13 (SPEC_framework_slint.md:1711-1715) word for word, plus the citation "Brian's decision, 2026-10-05 10:35Z; O-11 closed".
- It does not contradict the first bullet ("Secrets live in zeroizing, memory-locked buffers"). It reads as a qualifier, and the core-dump sentence repeats the first bullet's second sentence without conflict.
- The rasterising fallback at addendum §3:490 applies only "if the owner does not accept this". Acceptance means the fallback is not triggered, so nothing in the changed lines conflicts with it. See Nit 2 for the stale conditional.
- Plan U1 (PLAN:2630-2636) keeps addendum §3's memory scan, which fails on the full secret or a run of two or more words and reports single-keystroke residues. That is consistent with the accepted residual.
- Both P-13 placeholder rows (SPEC_ui:3349, PLAN:3997) are replaced, and both new decision sections are present.

Minor:
1. SPEC_ui:3337 still says "P-13 held", and its sibling "U1's test pending P-13" (SPEC_ui:3365-3366) is live status text. Fix: "P-13 accepted (Brian, 2026-10-05 10:35Z)" and drop "pending". Your new fold row only says the "P-13 held" notes in the addendum table and the draft note stay as history. Those two places are not named there, so either change them or name them.
2. SPEC_ui:3357 says "O-11 at §10.1 (P-12 and P-14 decided, P-13 held)". It sits in the open-items row and now reads as O-11 open. Fix: remove O-11 from the open list, or write "O-11 closed (P-12, P-13, P-14 decided)". Your new row asserts "O-11 closed (P-12, P-13 and P-14 all decided)", so this row contradicts it.
3. PLAN:4008 says "O-11 waits on P-13 (held)", and PLAN:92 says "U1's toolkit-string test pending P-13". PLAN:4029 (PLAN-R28-M5) is also stale. Your new row at PLAN:4104 explicitly keeps "O-11 waits on P-13" and PLAN-R28-M5 as history, so those two are covered. PLAN:92 is a header changelog line and is not named there. Fix: add "since replaced, see 10:35Z" at PLAN:92, or name it in the row. PLAN:4008 is a live open-items table row, not a historical log row. Fix: change it to "O-11 closed (10:35Z)".

Nit:
1. SPEC_ui:2368 says "the framework's key events", but "framework" appears in the changed text only in the bullet. This is verbatim from the addendum, so leave it.
2. SPEC_framework_slint.md O-11 (line 1260), P-13 (1708) and the §3 rows (489-490: "stated to the UI owner as a residual to accept", "If the owner does not accept this (O-11)") still read as open. The task said not to edit the addendum, so this is expected. Whoever owns the addendum should note it as accepted.
