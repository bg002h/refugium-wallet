**⚠ 2 Important found (both in the R3 action-off text); see I-1, I-2.**

# Review r2: screens-plan fold (baae1e1..01d3b4e)
Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5). Worktree /scratch/cache/wt-rw-screens-plan, HEAD 01d3b4e (checked). Read only.

Checked and clean: the 16 fixes transcribe the r1 texts; I-2 Replace sentence is in SPEC SP-7 (117), PLAN R3/E2/B2 rows and coverage line 117/204; T-AC-33 now appears only for the chain-moved case (PLAN 449, SPEC 174/321/511); no stale "in place of" text remains (grep of design/*.md, tsv, scripts). External facts: fetched Core v31.1 `tx_verify.cpp`/`validation.cpp` and BIP 68. `IsFinalTx` is `nLockTime < nBlockHeight` and `CheckFinalTxAtTip` uses tip+1, so a `from height H` spend is accepted at tip >= H, rejected at tip H-1. BIP 68 / `CalculateSequenceLocks` (`nMinHeight = coinHeight + N - 1`, checked against tip+1) accepts a block wait at tip h+N-1 and rejects it at h+N-2. The G1 row text is therefore correct for X = h+N and X = H. The gate with my fixes applied: `plan-screens-check.py RESULT ok`. The spec-gate and code-docs failures in my scratch copy come from `git archive` having no git or mr checkout, not from the edit; the real worktree gate stays `RESULT ok (static)`.

## Important

### I-1 Two rules fire on the same Continue; the order is not stated (SPEC 174, PLAN 449-450, R3 row 89)
Case: Move forward from (0,1), d = 2 at step 1, d none (or refused) at Continue. SPEC 174 says "when e's kind or Move forward's target differs from step 1's, Build stops ... T-AC-33 shows". The next sentence says "When the new values leave the action off ... no T-AC-33". The target is d(k) (SPEC 164): it was 2 and is now none or refused, so it "differs". Refused d also makes the kind unknown, so "kind differs" fires too. Both sentences apply, and they give opposite screens (step 1 plus T-AC-33, against wallet (k,e) with no T-AC-33). Nothing says which first. The original finding (FOLLOWUPS 8130) was this very overlap, and the fold decided the screen but not the precedence. An implementer must choose: Important. The row `scpp_continue_action_off_to_wallet` does fix the outcome for the test, but the spec text it implements does not.
Fix, both files (anchor count 1 each at 01d3b4e, applied and run on a scratch copy):
```
@@ file design/SPEC_screens_plan.md
@@ anchor
and no T-AC-33 (ruling R3, Brian 2026-11-19, revised).
@@ old
and no T-AC-33 (ruling R3, Brian 2026-11-19, revised).
@@ new
and no T-AC-33 (ruling R3, Brian 2026-11-19, revised). This check comes before the kind-or-target check above: when it applies, that check does not and T-AC-33 does not show.
@@ end

@@ file design/PLAN_screens_plan.md
@@ anchor
and no T-AC-33 (ruling R3, Brian 2026-11-19, revised).
@@ old
and no T-AC-33 (ruling R3, Brian 2026-11-19, revised).
@@ new
and no T-AC-33 (ruling R3, Brian 2026-11-19, revised). This check comes before the changed-kind-or-target check: when it applies, that check does not and T-AC-33 does not show.
@@ end
```
(This fix and the I-2 fix share an anchor; fold them into one `new` text. The combined text is in the last block below.)

### I-2 The rule says d none turns the action off for both actions; for Refresh the wallet it does not (SPEC 174 last sentence, coverage 204, PLAN 89 and 450)
SPEC 71 says that with d(k) none "Refresh the wait keeps the block of e's kind"; the Refresh row in SPEC 140 lists d refused (T-WS-19) as the only d-related off reason, and has no T-SD-10. The new text says Continue's reads "leave the action off (d(k) none or refused)" and the button shows "its own off reason (T-SD-10 or T-WS-19)". For a refresh with d moved to none, the action is not off, and T-SD-10 is not a Refresh reason. A literal build either (a) stops a Refresh that should proceed and shows a wallet whose Refresh is on, contradicting "button off"; or (b) puts T-SD-10 on a Refresh button, which is a wrong advice text. The plan row tests only the d-refused refresh, so nothing catches it. The case is reachable: d moves from an epoch to none when the last deposit epoch enters the lead.
Fix, applied with the I-1 fix in one `new` text (anchor count 1 in each file at 01d3b4e, run on a scratch copy; `plan-screens-check.py` stays ok; the coverage prefix at tsv 204 is untouched because the new text is appended after it):
```
@@ file design/SPEC_screens_plan.md
@@ anchor
and no T-AC-33 (ruling R3, Brian 2026-11-19, revised).
@@ old
and no T-AC-33 (ruling R3, Brian 2026-11-19, revised).
@@ new
and no T-AC-33 (ruling R3, Brian 2026-11-19, revised). This check comes before the kind-or-target check above: when it applies, that check does not and T-AC-33 does not show. Refresh the wait is off only for d(k) refused (the table above); with d(k) none it stays on and Continue goes on to the kind check.
@@ end

@@ file design/PLAN_screens_plan.md
@@ anchor
and no T-AC-33 (ruling R3, Brian 2026-11-19, revised).
@@ old
and no T-AC-33 (ruling R3, Brian 2026-11-19, revised).
@@ new
and no T-AC-33 (ruling R3, Brian 2026-11-19, revised). This check comes before the changed-kind-or-target check: when it applies, that check does not and T-AC-33 does not show. Refresh the wait is off only for d refused (SPEC SP-11's table); with d none it stays on and Continue goes on to the kind check.
@@ end
```
Optional row leg for E2 (not needed to close the finding): "a refresh of (0, 1) with d none at Continue's calls and the kind unchanged hands out and shows no wallet screen".

## Minor
- M-1 PLAN 272 (`scpp_epoch_values_until_next_recheck`, B2): the new clause "a Continue whose reads leave the action off replaces refuge k's d, o and tip" is an E2 behaviour, but the row sits in B2, where Continue's Build does not exist. B2's GREEN cannot exercise it, and the clause is covered only by the E2 row. Move the clause out of B2 (or mark "(tested at E2)").
- M-2 SPEC 174/117: only the action-off Continue replaces the held d, o and tip. A Continue that ends on T-AC-33 (kind changed) redraws step 1 for the new values but leaves the old values held. Back then reopen (a Refresh/Move forward again) re-enters step 1 from the old values, so the next Continue meets the same difference and shows T-AC-33 again, until a Recheck balance. It is within I-2's ruling as written; ask Brian whether T-AC-33 Continues should replace too.
- M-3 PLAN 520 (G1 command): without `--no-fail-fast` nextest stops scheduling after the first failure, so "4 tests run, 4 failed" is likely but not guaranteed; `scripts/regtest.sh` uses `--no-fail-fast --no-tests=fail`. Add both flags. I ran the command as printed with `RW_BITCOIN_BIN` unset on this HEAD: it stops with "no test target named regtest_screens" (exit 101), as expected before G1 writes that file; the RED claim is therefore only checkable in G1's own RED commit.
- M-4 PLAN 279 "every row asserts H above `blocks` only": G1's `scpp_regtest_coin_opening` has a `from height` spend that succeeds at tip X = H, i.e. H equal to `blocks`. If that row renders the app's text at that tip it asserts the equal case, before the pin may carry R2's mr change. Say that G1 names X from the label only and renders no text at tip = H until the pin, or scope the sentence to B3a.

## Nit
- N-1 PLAN 520: expected "4 tests run, 4 failed" is not nextest's printed line ("4 tests run: 0 passed, 4 failed, 0 skipped"); quote the real line.

## Fold accounting
Fold commits 1af7c83, 6138c69, 01d3b4e (texts Claude Opus 5.5 claude-opus-5-5, transcribed Claude Haiku 5.5 claude-haiku-5-5): C 0, I 2 (I-1, I-2), M 3 (M-1, M-2, M-4; M-3 is also fold text), N 1. In total M-1..M-4 and N-1 all come from the fold. I-1 and I-2 are in the R3-revised and I-2 texts that Opus authored; the underlying overlap (FOLLOWUPS 8130) is older.

Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5).

0 C / 2 I / 4 M / 1 N
