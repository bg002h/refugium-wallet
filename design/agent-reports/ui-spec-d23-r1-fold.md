# UI spec draft 23, review r1 fold: record

Author: Opus 5.5 (medium), 2026-10-19, per
`refugium-coordinator/coordinator/briefs/gui-ui-spec-d23-r1-fold.md`. Branch
`spec/ui-create-restore`, base f2b8a0e, fold commit b092499. Reviews folded:
`ui-spec-d23-r1-create.md` (0C/2I/5M/1N), `ui-spec-d23-r1-restore.md` (1C/2I/6M/0N),
`ui-spec-d23-r1-send.md` (0C/5I/3M/0N). Not re-reviewed.

## Per finding

| Finding | Fixed how | Deviation, and why |
|---|---|---|
| restore C1 (present is not scanned) | §12.1 step 6 item 5: `getwalletinfo.scanning` loop (state Scanning) before `listdescriptors`; 5a "Watching, earlier scan" with the reviewer's amber text, cleared by a Rescan that ends without error; 5b Import failed's "Try again"; §4.2.1 check 10 (Scanning) and its "when it runs" rule; §12.2 Balance and Receive show no amount/address while check 10 fails and show 5a's text; journey rows: "closes during the scan" now warning, new rows "reopens while Core still scans" and "Retry/Rescan while Core scans" | (1) 5b: the reviewer's "Try again runs `rescanblockchain`" assumed the failed import's descriptors are in the wallet; an import can fail without adding them. So Try again re-runs step 6 from item 2 (missing ones are imported again) and, when none is missing, runs `rescanblockchain` + item 7's rule before Watching. (2) 5a also excludes a session that has itself ended an import or Rescan without error, so a second Check in the same session is not marked "earlier scan". (3) "Synced" now means checks 1 to 9; check 10 blocks only §12.2's amounts and addresses, not Create or Restore steps |
| restore I1 (no RPC error/timeout states) | §12.1 "Core errors in step 6 and Rescan": no read timeout; Core refused state with Retry; -4 "Wallet is currently rescanning" goes to Scanning; "Rescan aborted by user." (-1) is a Core refused state; lost connection gives Not reachable; never Watching. §4.2.1: 10-second connect timeout, no read timeout | Added the -1 "Rescan aborted by user." classification and its code from source (the reviewer named it without a code) |
| restore I2 (Balance arithmetic) | §12.2: amounts read as whole satoshis from the JSON decimal text; Confirmed/Unconfirmed from `listunspent` minconf 0 split by `confirmations` ≥ 1 / 0; per-member rows the same split; `getbalances` only as the check (trusted + untrusted_pending vs the members' total, difference never shown when 0) | none |
| create I-1 (Manual unfillable, seat map) | Ruled by Brian: MD23-18, Manual dropped. §8.3 step 1: Manual shown disabled, "Manual (your own template) is not part of this version."; `template` added to the defaults list (71-field partition still 0 missing); `seat_map` cell notes presets' stored order equals typed order | Chose "shown disabled" over hidden (*default*, written in MD23-18) |
| create I-2 (no path shown at step 3) | §8.3 "The path for each seat": `api::create` with `keys.keys` empty when step 3 opens and after changes to steps 1-2; the `mr: create needs a key for every seat:` line shown under "Export each seat's key at this path" with the `--keys` legend; other results as step 4's code 1/2; not-Synced text; gating line; step 4's code-1 example replaced (the no-key refusal cannot reach Mint); MD23-1's "or `mr` on the offline computer" removed | Added the not-Synced case: run at f8f8b786, `mr create` without `--height/--time` refuses "create needs the tip …" (code 2) before the key check, so step 3 waits for the node. The new code-1 example quotes the format at `create.rs:1567` rather than the reviewer's paraphrase "record 1 is at …" |
| send I-1 (taproot under-counted fee) | Ruled by Brian: MD23-17. Case decided: the API does not give the weight, so From refuses `tr(` members (greyed, named text); `inputs` carry no `weight` | The reviewer's option (b) said `api::address` prints a per-path vB cost line; it does not (address.rs:255-257 prints only the minimum-deposit line; run confirms) |
| send I-2 (no any-time path) | From requires a label part ending ` any time` (format at `export.rs:963-975`); others greyed with the reviewer's text; Review names those parts joined by " or "; "(the member line's first path)" removed; journey row added | none |
| send I-3 (warm-up, other errors) | §4.2.1 check 2a Starting (-28, auto-retry every 5 s) and the Node error state after the table | Node error gets "Retry" (the reviewer's text named none) |
| send I-4 (amount JSON forms) | §12.3 "Amounts": u64 satoshis, decimal-text parsing, JSON strings with 8 decimals, Send everything = inputs' satoshi sum, fee rate ≤ 3 decimals as a string; refusal text updated | none; Core behaviour measured (below) |
| send I-5 (testnet valid on signet) | Journey row split: mainnet refusal; testnet "not our concern" with prefix cites | none; measured (below) |

## MD23-17 and MD23-18 (as written in the spec's Must-decide)

- **MD23-17 Fee sizing for `-tr` members.** Send passes each input's real weight
  (`inputs[].weight`, `src/wallet/rpc/spend.cpp` v31.1 L1673-1677) where the mr API
  gives that weight or the data to compute it exactly; otherwise Send refuses `-tr`
  members with a named refusal. **The API does not give it**: API spec §3.1 (values:
  card, nothing, `Vec<WatchDescriptor>`, address) and §3.4 (`WatchDescriptor {label,
  descriptor, change, discovery}`); per-path weights (`cost.rs:83`) print only in
  `create`'s and `member`'s cost lines (`create/policy.rs:404-410`,
  `member.rs:303-315`), `member` is not an API call and Restore does not run
  `create`; `address` prints only "minimum sensible deposit ≈ N sat", N = 250 × the
  largest path's weight (`cost.rs:541-543`), not the any-time path's; `export` prints
  no weight (run). So Send refuses `tr(` members: "This version cannot build a PSBT
  for a taproot member: Bitcoin Core would under-count its size and fee, and mr's
  library gives no input weight to correct it."
- **MD23-18 Manual mode.** Dropped this round; Guided and Advanced only; Manual shown
  disabled with "Manual (your own template) is not part of this version."
  (*default*: disabled, not hidden); `template` at its default.

## Core checks run (Bitcoin Core 31.1 via `ci/regtest/get-core.sh`, sha256 OK; dir removed)

- regtest start: `getnetworkinfo` → "error code: -28 / Loading P2P addresses…" (warm-up), then `version` 310100.
- `getwalletinfo` idle: `"scanning": false`; help: "current scanning details, or false if no scan is in progress", `progress` [0.0, 1.0].
- `listunspent 0`: entries carry `amount`, `confirmations`, `parent_descs`, `safe`.
- `walletcreatefundedpsbt`: output `"0.00150000"` with `fee_rate` `"1.5"` builds (fee 0.00000212) and `"1.234"` builds; `0.30000000000000004` → "Invalid amount"; `"0.001500001"` → "Invalid amount"; `fee_rate` `"1.2345"` → "Invalid amount".
- `importdescriptors` help: "can take over an hour to complete if using an early timestamp".
- signet node (`-connect=0`): `chain` signet; `validateaddress` `tb1qpa9t…tfsw2n` true, legacy `n3oCTz…` true, `2NBDaC…` true, `bc1qar0s…5mdq` false.
- Source at v31.1 read: `src/rpc/protocol.h` L50 (-28), L71 (-4); `src/wallet/rpc/backup.cpp` L368 (rescanning, -4), L413 ("Rescan aborted by user.", RPC_MISC_ERROR); `src/rpc/util.cpp` L98-107; `src/wallet/rpc/spend.cpp` L224, L1673-1677; `src/wallet/spend.cpp` L130-137; `src/script/descriptor.cpp` L1522-1525; `src/kernel/chainparams.cpp` L274-280, L387-393, L536-542.

## Other machine checks

- Cite check (`design/agent-reports/ui-spec-create-restore-cite-check.py`) at b092499: `mr citations: 46, misses: 0`, `rpc misses: 0`.
- `CreateArgs` at 94757414: 71 `pub` fields, 0 missing from §8.3.
- `cargo nextest run --locked -p refugium-view`: `92 tests run: 92 passed`.
- mr (f8f8b786, crates = 94757414): `create` without keys → code 1, line names each seat's path; without tip → code 2 "create needs the tip …"; `address` on the API §8.3 restore set: only weight-derived line "minimum sensible deposit ≈ 85,500 sat"; `export`: no ` vB`/weight text.

## Minors and Nit

Not fixed: FOLLOWUPS `ui-spec-d23-r1-deferred-minors` (status `deferred-minor`, owning
phase "GUI plan update (create/restore)"), one line each: create M-1..M-5, N-1;
restore M1..M6; send M-1..M-3. Re-grade of deferred minors in touched text: none
became C or I (restore M4's item 7 and M6's Receive step 1 text were not changed;
send M-3's `getaddressinfo` line unchanged).

## STOPs

None. MD23-17's case was clear from the API spec and runs; no fix needed randomness.

## Not covered

- C1 path 2 (Core stopped mid-scan does not resume) was not reproduced; the 5a warning covers it either way.
- The -4 "currently rescanning" and "Rescan aborted" errors were read from source, not triggered.
- HTTP 403/500 and non-JSON replies (Node error) were not run.
- Core 26.0 to 30.x not run (only 31.1).
- No re-review of this fold.
