r2: 0C/0I/7M/2N

# Review r2: design/SPEC_screens_plan.md (rw spec/screens-plan @ 81a835e)

Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5). Scope: `git diff a421d42..HEAD` of the spec, gate script and the text it touches.
Not run: the gate and its --self-test (machine-checked per the brief); the mr no-epoch change (architect-run, mr track). No fold text prints a runnable command; the new TRACE rows pin text and calls, not commands.

## r1 Important by Important: does the fold cover its failure scenario?

| r1 | Verdict | Evidence |
|---|---|---|
| I-1 none vs refused | Fixed, typed | `Outcome<T>.result: Result<(u8,T),Failure>` (mr api.rs@3815bb4e:L39-44) so `Ok((0,None))` vs `Err` is observable once SP-23's mr change lands; SP-2, SP-8, SP-9, SP-10, row scp_send_change_d_refused all use none/refused consistently. |
| I-2 kinds with none/refused | Fixed | SP-2 two "Kinds when" bullets; table rows, picker, one-refuge picker, rows scp_no_deposit_epoch_kinds and scp_deposit_epoch_refused_kinds. Cells left open are M-1 and M-6. |
| I-3 who computes o/d, which tip | Fixed | SP-7 puts both calls inside the Balance read; SP-11 Continue re-reads; T-AC-33. Residual: M-7. |
| I-4 note budget scope | Fixed | per-file; `OpenFile::body` exists (file.rs:556); arithmetic re-run: 2+8+1+8+8+8+2=37, 44+36*2424=87,308, 1,048,368-131,072=917,296. |
| I-5 stale base / W3e | Fixed | Q-40, SP-8 header line, From card line, `w3e_forms` lines 28-29, 32-33, 43 and values re-computed (4,320 -> 27 to 33 days; 6 -> 54 to 66 minutes; 144 -> 21 to 27 hours); R14 test lines (replies.rs:563-564, restore_run.rs:1302-1303, round_screens.rs:6060/6110/6131) resolve. |
| I-6 wait N | Fixed with M-2, M-3 | min block count is conservative (open height never later than truth); `T-WS-13` example `when(1,135)` = (1000-10+1)+144, matches SP-8 item 4. |
| I-7 (withdrawn) | Claim holds | eval.rs@3815bb4e:L647-658 returns `Error::DeltaMissing` for any `after()` lock whose kind has no delta, unconditionally; `has_axis` is delta_height or delta_time (L240-242); `try_first_receivable_epoch` returns `Some(0)` without axis (L968-971). A no-axis card cannot carry an absolute lock, so o=d=0 is true. |
| I-8 PSBT call row | Fixed | `add_inputs` false is built (send/build.rs:343) and inherited by "the built job". |
| I-9 R14 button | Fixed | Q-10 table (job.rs:108) and the two test rows resolve. |

## Findings

No Critical, no Important. Fold 73999a1 (Opus architect patched copy, claude-opus-5-5, medium, transcribed) produced M-1..M-7 and N-1; M-4 is pre-existing text the fold extended.

### Minor

- M-1 [fold 73999a1] SP-2 line 71, kinds with d none: the cell (d Some, o none or refused) is undecided in the "Each epoch's kind" rule, and "e is open when o is refused" makes T-WS-04 "Your heirs can spend these coins now" a statement of fact on an unread o. Unreachable: o is the same call at a smaller lead, so d Some implies o Some and o none implies d none, and at lead 0 `TipLeadOverflow` cannot occur if it did not at 180. Fails closed. Fix wording: add to SP-2 "d(k) none or Some with o(k) refused cannot arise; if it does, treat it as d refused."
- M-2 [fold 73999a1] SP-2 line 74: a mixed label with two or more distinct block waits plus a seconds wait: "each distinct wait's text (block waits as above, ...)" can mean the smallest block wait only or every distinct block wait; row scp_seconds_wait_has_no_open_height pins only one block plus one seconds. Fix wording: "when the label holds both, `<WAIT>` is the smallest block wait's text and each distinct seconds wait's text, in label order, joined by ' or '".
- M-3 [fold 73999a1] SP-2 line 74: mr's label for one block reads "each UTXO's confirmation + 1 block" (`count_noun`, mr export.rs@3815bb4e:L951-958), but the rule names the pattern `<n> blocks`; a 1-block wait would not match and the wallet would be a date wallet or wait-less. Fix wording: "`<n> block` or `<n> blocks`" (the built plain.rs:75-78 already reads both).
- M-4 [pre-existing T-WS-19, extended by fold 73999a1] T-WS-19 ends "mr refused, as shown below." The picker rows (SP-9, one-refuge picker) show T-WS-19 with nothing below it; the holder cannot reach mr's refusal there. Fails closed (row greyed). Fix wording: SP-9 says a greyed T-WS-19 row also shows mr's failure line under the row, or T-WS-19 loses "as shown below" and the wallet screen's panel carries it.
- M-5 [fold 73999a1] Stale vocabulary after the none/refused split: SP-21 STOP-3 ruling (line 500) and P4 (line 409) say "d(k) has no value"; T-WS-19's column reads "d(k) unknown". A reader of those lines meets a third term. Fix: "d(k) none" and "d(k) refused" there.
- M-6 [fold 73999a1] Order cells: Receive row lists "e is not d(k): T-WS-16" before "d(k) none: T-SD-10" and, with d none, "e is not d(k)" is true with no <D> to print; SP-2 line 71 resolves it but the table does not. Same for Refresh: "a date wallet: T-AC-05; d(k) refused: T-WS-19" against SP-2 line 72 "Refresh the wait ... off with T-WS-19" on a date wallet. SP-11 lines 166-167 still list T-AC-19 and T-AC-20 unconditionally; only SP-2 omits them. Fix wording: add "first that applies, in this order" to the cells and "(not shown when d(k) is none, SP-2)" after T-AC-19 and T-AC-20 in SP-11.
- M-7 [fold 73999a1] SP-11 Continue (line 170): when d moves from Some to none or refused between step 1 and Continue, "Move forward's target differs" but step 1 "is drawn again for the new values" has no screen for an off action. Fix wording: "when the action is then off, step 1 is left and the wallet screen shows the action off with T-AC-33's text beside it".

### Nit

- N-1 [fold 73999a1] SP-19 w3e_forms row: "its seconds rows stay" names rows in a different test (`w3e_forms_seconds_locks`, balance_plain.rs:84); say "the seconds tests stay".
- N-2 [pre-existing] SP-7 "until the next read": a Receive read (T-RH-02) is not a Balance read and does not refresh d/o; say "until the next Recheck balance read". Fails closed (mr's deadline guard refuses a stale hand-out).

## Advice lens
T-AC-33, T-SD-10, T-WS-05 tail and T-WS-19 followed literally in every reachable case: T-AC-33 and T-SD-10 never name a wrong card or button; T-WS-05/06 tails are dropped when d none, so no "move forward" advice without a target; T-WS-19 is the only dangling pointer (M-4). T-SD-10 "opens within 180 days" matches `min_lead` 180 and the 180-day lead L.

fold-commit findings: 7 M + 1 N from 73999a1 (Opus architect copy, claude-opus-5-5, medium; M-4 and N-2 pre-existing); 0 from 81a835e or 33bf631.

0C / 0I / 7M / 2N — Claude Sonnet 5.5 (claude-sonnet-5-5)
