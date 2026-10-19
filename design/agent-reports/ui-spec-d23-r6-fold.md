# UI spec draft 23, review r6 fold: record

Author: Opus 5.5 (medium), 2026-10-19, per
`refugium-coordinator/coordinator/briefs/gui-ui-spec-d23-r6-fold.md`. Branch
`spec/ui-create-restore`, base c7414ee, fold commit 7e93bac. Reviews folded:
`ui-spec-d23-r6-restore.md` (0C/2I/1M/0N), `ui-spec-d23-r6-send.md` (0C/0I/3M/0N).
Not re-reviewed.

## Per finding

| Finding | Fixed how | Deviation, and why |
|---|---|---|
| restore I1 [fold] (Back at item 3's wallet-file screen leaves the run in progress for ever) | New table "Step 6's run state, per wallet N" (§12.1, after "Core errors in step 6 and Rescan"), row E8: Back ends the run with no further call, no wallet created, step 6 offers "Watch this setup" again, step 5's state stays, the results stop being kept results, and a Reconnecting that started the run ends as when no run is due. Item 3 points to rows E7/E8. §4.2.1: the kept-results definition now reads "the latest run … and that run did not end at item 3's 'Back'"; R1's last column lists that case among "none"; Reconnecting item 4 adds "(or its run ended at item 3's 'Back', §12.1 row E8)" (reviewer's text) | Reviewer's three texts carried as table row + pointers, per Brian's one-table ruling. "Kept results are dropped, as by an input change" written as "step 5's results stay; they are no longer kept results", since the reviewer's own text keeps "Watch this setup" enabled (step 5's results must survive). "In progress" end list moved into the table's Terms (rows E8, E9, E10, E12, E13, E14, E18, E22) |
| restore I2 (5a's session conditions not scoped to N) | Two per-N session facts defined with the table: "N scanned" (an import into N, item 5b's pass on N or a Rescan on N ended without an error this session) and "N import failed" (an import into N gave Import failed, and none of those ended without an error on N since). Item 5, nothing missing: exactly one of 5a (neither fact: Watching, earlier scan, amber), 5b (N import failed: `rescanblockchain` + item 7), 5c (N scanned only: Watching); rows E10-E13. §12.2 Rescan bullet: the reviewer's replacement verbatim plus a pointer to row E13 | Deviation: 5b now keys on the fact "N import failed", not on the run having been started by "Try again". The reviewer's "(this applies only to the wallet N whose import failed)" scopes 5b by N but leaves the same hole one step over: after Import failed on N, a run started by "Watch this setup" (not Try again) with nothing missing met neither 5a (import failed) nor 5b (not Try again). Keying on the fact makes item 5 exhaustive. No new decision: the outcome per case equals the reviewer's intent and the pre-fold text's |
| Brian's ruling (restore import state as ONE table) | Table rows E1-E24: input change, opening a step during / outside a run (E2/E3; E2 carries r5's disable line verbatim), Check, "Watch this setup", Try again/Retry, item 3's two buttons, item 4 Wallet unusable, item 5's three branches, import/Rescan ending without error, Import failed, Rescan, Reconnecting reaching step 6 with/without kept results, and Core reply rows R1-R4, R5, R6, R7, R8, R11, R9/R10. Columns: before, event, after, screen and text, N's facts and amber (this N only), step 5 and 6 results. Rows E18-E24 say only what the reply does to the run; action and text stay in §4.2.1 "Replies after Connect". Superseded prose removed: §12.1's paragraph on input change / disable / in-progress end list (now a pointer), 5a/5b's session clauses, §12.2's "for the rest of the session". Journey rows at 6 and "after 6" point at rows; two rows added (Back at item 3, second set in a session) | Choices made inside the ruling, each restating existing text: Check does not change step 6's state or kept results (E4; kept results change only on "Watch this setup"); a Rescan is not a run and its end counts for its own N even if the inputs changed meanwhile (E1, E15); opening another step while the run waits at item 3's screen leaves it waiting there (E2) |
| restore M1, send M-1, M-2, M-3 | Not fixed: FOLLOWUPS `ui-spec-d23-r6-deferred-minors` (status `deferred-minor`, owning phase "GUI plan update (create/restore)") | Table row E22 keeps R8's existing outcome (run ends), so restore M1's hole is unchanged, neither fixed nor widened |
| Status block | One paragraph for the r6 fold, as for r1-r5 | none |

§8.3 and §12.3 not touched. MD23-1..18 not reopened.

## Core checks run

None needed: the fold adds no Core RPC fact (no error code, field, argument or
address form). Every RPC the table names (`getwalletinfo`, `createwallet`,
`loadwallet`, `rescanblockchain`, `importdescriptors`) is cited as before; the
cite check resolves them at v31.1.

## Other machine checks

- Cite check (`design/agent-reports/ui-spec-create-restore-cite-check.py`) at 7e93bac:
  `mr citations: 53, misses: 0`, `rpc misses: 0`.
- Table shape: 24 rows, each with 7 cells; every `E<n>` reference in the spec is in
  E1..E24 (script over the spec text).
- `cargo nextest run --locked -p refugium-view` (its `wizard_texts` read the spec):
  `92 tests run: 92 passed`.
- `git diff --check` clean.

## STOPs

None.

## Not covered

- No re-review of this fold. The next review should check the table's rows against
  §4.2.1 "Replies after Connect" (R-rows' calls column vs rows E18-E24) and that
  item 5's 5a/5b/5c match rows E10-E12.
- restore M1 (R8 on a poll while `importdescriptors` is in flight) is deferred; row
  E22 states the existing outcome.
- A Rescan while the inputs change (E1, E15) keeps its own N's facts; what Balance
  shows after an input change cleared the results is pre-existing text, unchanged.
- Re-grade note for the next review: the fold touched §4.2.1's kept-results
  definition, R1's last column, Reconnecting item 4, "One step 6 run at a time", and
  §12.2's Rescan bullet (near r3/r4 restore minors on Rescan, if any).
