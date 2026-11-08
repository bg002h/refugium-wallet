fold s6-plan-r2m1 (judgement fold, Sonnet)

Folded design/agent-reports/architect-s6-plan-r2m1.md into the plan, coverage tsv and checker. Spec file, FOLLOWUPS.md and .github/ untouched.

## Gaps and choices
1. Coverage quote is post-S0 text; no mechanism existed. Chose: the checker now builds `spec_eff` = spec with E7-E9 applied in memory when S0 has not run (sections 1-4 read it; section 6 reads the real spec). Why: it keeps the new line, the 48th unit and the 9th S6-11 row checked now and again post-S0, rather than deferring. Recorded in the plan's Coverage map and the checker docstring. Unit count 47 -> 48 in the plan. Checked: a copy of the spec with all nine EDITS applied passes the checker with --want-post-edits (only the expected "FOLLOWUPS must hold s6-no-card-line-executor-kit" failure, F1 is S0's).
   Deviation: the report's quote ("line names a token with no `kit <token> (helper):` kit that") occurs twice once E8 is in (the S6-E10 text repeats it), so the tsv quote starts at "A kit whose `card: none (…)` line names ..." (E7's first line, capital A, unique, same unit, same S6-3 / s6_executor_kit_plain).
2. S6-E9 anchor: used the text anchor (`ERRATUM S6-E9 G8 ...` line), new `ERRATUM S6-E10 G2 ...` line after it; errata range 1..10.
3. "E1 to E6" -> "E1 to E9" at all three places (plan lines 43, 73, 454 after the edit; was 43, 75, 444); also checker docstring.
4. EDITS E7-E9 written literally from the report. Insertions keep the old anchor inside the new text, so the section-6 test accepts "new present and old inside new". Anchors: E7 = the line 138 text + blank + "## S6-4"; E8 = the blank line + "The staging file and the walk ledger (W67's class line)" (the bullet goes after S6-E9, which is the last bullet); E9 = "\n| s6_emergency_plate_line |" (the row after s6_two_kit_titles), so the long row need not be copied as an anchor. `…` and `§` are literal characters as in the spec.
5. G2 FILTER line lists `s6_two_kit_titles s6_executor_kit_plain`; index row `s6_executor_kit_plain | view | G2` added; checker's new-row count 8 -> 9.
6. Backtick escapes read as plain backticks.
Also per the report's plan edits: STOP bullet deleted; "all nine are exact"; S0 rows E7-E9; G2 "2 view rows, 1 CHANGE+"; the G2 bullet added; DISP line -> closed GREEN G2; closure-table row added.
FOLLOWUPS.md: not edited; the entry's closure line is set by GREEN G2 at build time, as the report says. Left as is.

## Gate
`nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md SPEC_UI=design/SPEC_ui_refugium_wallet.md scripts/plan-w14s2-s6-gate.sh static`:
plan check: 9 rows, 4 CHANGE, 48 spec units, 81 coverage lines, 28 follow-ups, 0 failure(s); spec gate 49 ok lines + self-test ok; all 8 red proofs fail as expected; RESULT: 0 failure(s).

Counts: 0 Critical, 0 Important.
