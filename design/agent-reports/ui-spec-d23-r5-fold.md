# UI spec draft 23, review r5 fold: record

Author: Opus 5.5 (medium), 2026-10-19, per
`refugium-coordinator/coordinator/briefs/gui-ui-spec-d23-r5-fold.md`. Branch
`spec/ui-create-restore`, base 1e3f642, fold commit 0a8b3aa. Reviews folded:
`ui-spec-d23-r5-create.md` (0C/0I/1M/1N), `ui-spec-d23-r5-restore.md` (0C/1I/3M/0N),
`ui-spec-d23-r5-send.md` (0C/1I/3M/0N). Not re-reviewed.

## Per finding

| Finding | Fixed how | Deviation, and why |
|---|---|---|
| restore I1 (input change or "Watch this setup" while a step 6 run is in progress) | Reviewer's three texts: §12.1 paragraph after "…start steps 5 and 6." (steps 2-4's fields, Check and "Watch this setup" disabled with the line "Bitcoin Core is setting up this setup's wallet. The card, plates and seat checks can change when it ends."; when a run is in progress); §4.2.1 "One step 6 run at a time" now disables "Watch this setup" too and points to §12.1; §12.1 journey row at 6 (refusal) | Wording only: the end states are listed as Watching, "Watching, earlier scan", … (quoted, so the comma inside a state name is not read as two states); the journey row repeats the line verbatim and points to §12.1. Took the reviewer's main fix, not the ungraded alternative (drop the run on edit), which needs more text and decisions |
| send I-1 (invalid Pay to sends getaddressinfo's -5 to R10 Node error) | Reviewer's replacement sentence verbatim in §12.3 "Build", plus a parenthetical citing `addresses.cpp` v31.1 L430-438 and the run; journey row "pastes a mainnet address" now "…, or mistypes one" and says no `getaddressinfo` call is made. The "Replies after Connect" table is unchanged and stays the single place for reply handling (the fix removes the call, not a reply rule) | Added the parenthetical and journey-row wording only |
| Status block | One paragraph for the r5 fold, as for r1-r4 | none |

§8.3 not touched. MD23-1..18 not reopened.

## Core checks run

Bitcoin Core 31.1 via `ci/regtest/get-core.sh /scratch/code/shibboleth/core-r5fold`
(sha256 OK, `bitcoind -version` v31.1.0), `-regtest` and `-signet -connect=0`, a
blank watch-only descriptor wallet, `bitcoin-cli`:

- `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` (mainnet): `validateaddress` `isvalid`
  false; `getaddressinfo` error -5 "Invalid or unsupported Segwit (Bech32) or Base58
  encoding." (regtest and signet).
- `tb1qxyz` (mistyped): `validateaddress` `isvalid` false; `getaddressinfo` -5 (signet:
  "Invalid separator position").
- Source re-read: `src/wallet/rpc/addresses.cpp` at v31.1 L430-438 (throws
  `RPC_INVALID_ADDRESS_OR_KEY` when `!IsValidDestination`).

Core directory and datadirs removed afterwards.

## Other machine checks

Cite check (`design/agent-reports/ui-spec-create-restore-cite-check.py`) at 0a8b3aa:
`mr citations: 53, misses: 0`, `rpc misses: 0`. `git diff --check` clean.

## Minors and Nits

Not fixed: FOLLOWUPS `ui-spec-d23-r5-deferred-minors` (status `deferred-minor`,
owning phase "GUI plan update (create/restore)"): create M-1, N-1; restore M1-M3;
send M-1..M-3. send M-3 is the restore I1 case seen from Send; the fold's I1 text
should close it (next review to confirm).

Re-grade note for the next review: the fold touched text near r4 send M-4 (Pay to
spaces; the Build sentence was replaced) and §4.2.1 "One step 6 run at a time".

## STOPs

None.

## Not covered

- No re-review of this fold.
- restore I1's text leaves step navigation itself enabled during a run (the holder
  can look at steps 2-4, not edit them); per the reviewer's text.
- Between a run ended by R1-R4 and Reconnecting's own run (checks 1-9 still
  failing), inputs are editable again; an edit there clears the kept results and
  Reconnecting runs no step 6 (r4 fold's table, unchanged).
- r5 design concerns (restore: I1 strictness for hours-long imports; send: effective
  sat/vB) are ungraded and not folded.
