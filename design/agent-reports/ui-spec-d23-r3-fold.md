# UI spec draft 23, review r3 fold: record

Author: Opus 5.5 (medium), 2026-10-19, per
`refugium-coordinator/coordinator/briefs/gui-ui-spec-d23-r3-fold.md`. Branch
`spec/ui-create-restore`, base ecee526, fold commit d1e7457. Reviews folded:
`ui-spec-d23-r3-create.md` (0C/2I/3M/1N), `ui-spec-d23-r3-restore.md` (0C/2I/1M/0N),
`ui-spec-d23-r3-send.md` (0C/2I/3M/1N). Not re-reviewed.

## Per finding

| Finding | Fixed how | Deviation, and why |
|---|---|---|
| send I-1 (cookie 401 after a Core restart; no reply has no state) and restore I2 (concurrent step 6 runs: -4 / -35 land in Core refused) | Brian's reconnect rule, one paragraph set in §4.2.1: "Reconnecting" (cookie re-read before every request; after Connect, HTTP 401, -18 or no reply pauses every poll and refresh, shows "Reconnecting to Bitcoin Core… Amounts and addresses wait until it answers again.", runs checks 1 to 9 every 5 s, then §12.1 step 6 once from item 2, then resumes) and "One step 6 run at a time" (check 10 and refresh paused, Retry/Try again disabled; `loadwallet` -4 "Wallet already loading." shows "Bitcoin Core is loading this setup's wallet." and re-runs from item 2 after 2 s; -35 goes on at item 4). Decided: cadence 5 s (as check 2a's Starting); give-up when checks 1 to 9 have not passed within 10 minutes, screen "Refugium cannot reach Bitcoin Core. Start it with `-signet`, then press Retry." plus the failing check's text, Retry restarts Reconnecting; step 6's run itself has no time limit; a step 6 end in Wallet unusable / Import failed / Core refused ends Reconnecting in that state. Removed: the -18 paragraph, "HTTP 401 aside" in Node error, §12.1's "A lost connection gives Not reachable", the "after 6" journey row's -18 text, §12.3's "after an error -18". Added journey rows: Core stopped for good (§12.1), restart with Send open (§12.3) | Reviewer's send fix polled checks every 5 s with no give-up and no step 6 serialisation; replaced by the brief's single rule. The 10-minute give-up and the Reconnecting text are mine (brief: "you write it"). Restore I2's "Rescan" in the pause list dropped: §12.2 needs check 10 to show progress during its own Rescan |
| restore I1 (Restore takes key records that export/address refuse) | Reviewer's text: step 3 is "Plates"; an entry beginning `[` or `@<n>=[` is refused with the reviewer's text; other non-plates "Entry <n> is not an mk1 plate (it begins mk1)."; journey row 3 (class refusal); legend override on Restore. Cited mr's refusal `crates/mr-codec/src/error.rs:1919`; §4.1.1 mapping row says "mk1 plates" | Also overrode Restore's `--seeds` legend ("give the seat's mk1 plate instead"): its "or key record" now points at a refused input (advice lens) |
| create I-1 (SLIP-132 `Vpub` key; mr's checksum text loops) | Reviewer's text as §8.3 "A key in another wallet's form" (before "The seed's letter"), plus "the seat then has no key record (Mint waits)"; mr's text cited `plates.rs:773`, prefixes `plates.rs:529-530`; journey row | The follow-up `mr-slip132-key-text` is named in the spec as the reviewer wrote, but not filed in mnemonic-refugium's FOLLOWUPS (outside this brief's one-commit scope) |
| create I-2 (`--seeds` legend and "the check this screen runs" on Minted) | Reviewer's text after §4.1.1's legend list; the general sentence gets "(except on create's Minted state, below)"; §8.3 journey row (documentation) | none |
| send I-2 (Amount / Fee rate accepted text undefined) | Reviewer's regexes and refusal texts; Fee rate refusal says "1000", not "1,000"; journey row for "0,001" / "1,000" / sign / exponent | Fee rate is not sent "as matched text": Core 31.1 refuses `"007"` (run), which the regex accepts. It is held in thousandths of a sat/vB and sent as whole part without leading zeros plus exactly 3 decimals (`"7.000"`, `"1.500"`); amounts likewise state "whole part without leading zeros" (`"00.00150000"` refused, run) |

## Core checks run (Bitcoin Core 31.1 via `ci/regtest/get-core.sh`, sha256 OK; dir removed)

Regtest, raw HTTP (curl) with the cookie, and `bitcoin-cli`:

- `stop`: a request then gets no reply (curl exit 7, connection refused); `.cookie` is gone.
- Restart: a new cookie (differs); the old cookie gets HTTP 401 with an empty body; the new one HTTP 200.
- Watch wallet `w37` (36 `wsh(multi(2,…/k/*,…/(k+100)/*))` descriptors, range 0..999, `load_on_startup` false; 36 `success` true), stop, restart: a second `loadwallet` 0.3 s after the first gave -4 "Wallet already loading."; `getwalletinfo` on it -18; the first ended after 1,385 ms; `loadwallet` then gave -35 "Wallet \"w37\" is already loaded.".
- `walletcreatefundedpsbt` (output `"0.00150000"`): `fee_rate` `"007"`, `"1,5"`, `" 1.5"` give -3 "Invalid amount"; `"1000"`, `"1000.000"`, `"1.500"`, `"1e1"` build. Output amount `"00.00150000"` and `"1,5"`: "Invalid amount"; `"0.0015"` builds.

Source at v31.1 (`/scratch/code/bitcoin`): `src/rpc/request.cpp` L100-107 (`GenerateAuthCookie`, `GetRandBytes`); `src/httprpc.cpp` L115, L131 (`HTTP_UNAUTHORIZED`); `src/wallet/wallet.cpp` L368 ("Wallet already loading.", `FAILED_LOAD`, mapped to `RPC_WALLET_ERROR` -4 by `src/wallet/rpc/util.cpp` `HandleWalletError`); `src/wallet/rpc/wallet.cpp` L261 (-35); `src/rpc/protocol.h` L80 (-18), L82 (-35).

## Other machine checks

- Cite check (`design/agent-reports/ui-spec-create-restore-cite-check.py`) at d1e7457: `mr citations: 53, misses: 0`, `rpc misses: 0` (new: `error.rs:1919`, `plates.rs:529-530`, `plates.rs:773`, each printing the cited text).
- mr text greps at 94757414: `error.rs:1919` (export's record refusal, also `tests/vectors/m10a_refuse_record_in_export.json`), `plates.rs:773` (checksum text), `plates.rs:529-530` (SLIP-132 prefixes, bare-key path).

## Minors and Nits

Not fixed: FOLLOWUPS `ui-spec-d23-r3-deferred-minors` (status `deferred-minor`, owning
phase "GUI plan update (create/restore)"), one line each: create M-1..M-3, N-1;
restore M1; send M-1..M-3, N-1.

Re-grade note for the next review: the fold touched text of these deferred items:
r2 send M-3 (no reply mid-Send) and r2 restore M3 (import interrupted by a lost
connection) are now reached by Reconnecting; r2 restore M5 (`loadwallet` wait with no
text) is closed for the -4 case only ("Bitcoin Core is loading this setup's wallet.");
r2 create N-1 (step 3's `--keys` legend names Restore's field) now also differs
because Restore's legend is overridden to "Plates".

## STOPs

None. Every fix used the reviewer's text, the brief's reconnect rule, or a value the
brief told the author to decide (cadence, give-up, text); no point needed randomness.

## Not covered

- Signet itself not run (regtest only); Core 26 to 30 not run.
- -28 warm-up during Reconnecting not triggered live (check 2a's existing rule applies).
- A 401 under user-name-and-password sign-in after a credentials change: not run (Core's 401 path is the same code, `httprpc.cpp` L115/L131).
- Restore I1's refusal and create I-1's `Vpub` behaviour were run by the r3 reviewers, not re-run here (source text re-checked).
- The reviewers' design concerns (`wsh` fee sizing by the largest satisfaction; shared seed letters ~79% for 7 seeds; Restore's own-kit dead end now refused rather than removed) are ungraded and not folded.
- No re-review of this fold.
