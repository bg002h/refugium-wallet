# UI spec draft 24, r1 fold, record

Author: Opus, high effort (Brian approved 2026-10-19). Brief:
`refugium-coordinator/coordinator/briefs/gui-ui-spec-d24-r1-fold.md`. Branch
`spec/ui-d24-simplify` (PR #22), from f033f29. Fold commit 42048c2 (spec +
FOLLOWUPS). Line numbers are `design/SPEC_ui_refugium_wallet.md` at 42048c2.

Inputs: `ui-spec-d24-r1-node-restore.md` (0 C / 5 I / 8 M / 2 N) and
`ui-spec-d24-r1-create-balance-send.md` (0 C / 0 I / 9 M / 4 N).

## Importants

| Finding | Fixed how | Reviewer's text? | Lines |
|---|---|---|---|
| I-1 stale tip shown as current | The first Core call of a Check, a Mint, a Balance read, a Receive read and a Build is `getblockchaininfo`, and checks 5, 6 and 7 apply to it. A failure is new reply row R14: the job ends with no result, the node state stays Synced, and the check's text shows in place of the result, with "press <the job's button>" in place of "press Retry" (each of the three texts is written out), and that button enabled again. New run-state row E34 ("as E24"). The jobs table rows gain the call. A Balance read starts with it. Balance's line reads "Read from Bitcoin Core at <hh:mm>, block <blocks>. Press Refresh to read again.". A failed read hides the amounts and shows R14's text (item 7). Build reads the tip first, and the change address uses that tip with no second read. There is a journey row for sleep and lost peers. | Yes, with three additions. (1) The check texts are rewritten for the job's button: under the advice lens "press Retry" leads nowhere, because Synced has no Retry. (2) It is a reply row, R14, because "Replies after Connect" must stay the only classifier. (3) Build's single tip read. The Run is exempt, as the reviewer wrote: it shows no amount, and every read after it applies the checks. | L659, L671-676, L703-709, L770, L3716, L3752, L3760, L3780, L3784-3786, L3792, L3905, L3929 |
| I-2 an unseen Core restart keeps "scanned" | Before each request of a job other than a Connect, Refugium reads the cookie file at the latest Connect's path. It sends the request only when the file holds exactly the cookie that Connect read at check 1. Another cookie means Core has restarted: new row R13, as R12 (Node not reachable, E18's clearing), with reason U7 "Bitcoin Core has restarted since Refugium connected". After item 7's last reply, before E13 sets "scanned", the cookie file is read once more and nothing is sent (R12 or R13). Every R12 list now names R13 too: the node-not-reachable rows, the kept-results definition, ruling (B)'s paragraph, N6, E18, item 5a, the step 6 rows list, and the §12.1 and §12.3 journeys. | **Deviated.** I used the cookie compare, not `uptime` read against this computer's monotonic clock. Why: on Core 26.0 to 30.x `uptime` is `GetTime() - GetStartupTime()`, the node's wall clock (`src/rpc/server.cpp` v26.0 L205, v30.0 L189). Only from 31.0 is it a steady clock (commit 14f99cfe53 "rpc: make `uptime` monotonic across NTP jumps"; v31.1 L187, `src/common/system.cpp` L131-134). Run: `setmocktime` one day ahead moves `uptime` by 86,400 s on 26.0, 28.4 and 29.4, and not on 31.1. So on most of the supported range, monotonic minus `uptime` moves with clock changes and with suspend (wall time runs on, Linux `CLOCK_MONOTONIC` stops). A restart before a long sleep could then compute a start more than 5 s *earlier* and be missed, which is the I-2 failure again. The cookie is random per start on every version (run on all four), needs no call and no clock, and its file is already read before each request. The trailing check after item 7 is the reviewer's "item 7's final read is followed by `uptime`", in cookie form. | L633, L638-640, L650, L691-702, L711-723, L726, L741, L3594, L3639-3643, L3668, L3711, L3748, L3982 |
| I-3 which port and cookie path later jobs use | New paragraph "Which values a job uses". A Connect uses the fields as they are when it starts. Every other job uses the latest Connect's port and cookie path. That Connect gave Synced, because a job other than a Connect runs only while the node is Synced (E4, E5, E6, Mint's gating, §12.2, §12.3). Editing a field changes nothing until a Connect (the Node screen's Connect or any Retry). While Synced, a field that differs from the latest Connect's value shows "Not used until you press Connect." Node states: editing a field leaves the state as it is. There is a journey row. | Yes. Whether "Retry" counts as pressing Connect is settled by the spec already: every Retry runs a Connect with the Node screen's values. Not a STOP. | L577-584, L745-747, L3750 |
| I-4 `getblocktemplate` belongs to no job | Option (a). The value comes from the latest Connect's `getblockchaininfo`, once it has passed check 5. Core 29.0 and later (version 290000 or more) show "Signet challenge: <hex>". Core 26.0 to 28.x show "Signet challenge: not shown for Core before 29.0". No call is made. "Where this differs from plan A1" says so. | Yes, the reviewer's "simplest". The "once it passed check 5" condition is added because a non-signet reply has no challenge. | L773-785, L793 |
| I-5 cookie default before Core runs | When none of the system's paths exists: the first path, except on Windows, where it is `%APPDATA%` when the directory `%APPDATA%\Bitcoin` exists and `%LOCALAPPDATA%` otherwise. Until the holder edits the field, every Connect resolves the default again when it starts, and the field shows the resolved path. Core 26/27 on Windows always use `%APPDATA%`: their cookie is found at the next Connect. | Yes. "The field shows the path it resolved" follows from the field holding the default. Not a STOP. | L575 |

## Errata (draft 24 text a ruling fixed)

| Ruling | Change | Why line |
|---|---|---|
| (A) one Core job at a time: the jobs table | Check, Mint, Balance read, Receive read and Build each gain or keep `getblockchaininfo` first, with checks 5-7. The cookie compare adds no call. | L711-723 ("Why: ruling S1 removed every re-check between jobs …"). Both rules run at the start of the holder's own job and add no timer or poll, so S1 and (A) hold |
| S1 no background watching ("nothing changes it between jobs", PMD-7m superseded) | Checks 6 and 7 run again, but only inside the job the holder started, never by themselves. The node-state sentence is kept and extended with R14 and field edits | same, L711-723 |
| (B) any doubt means rescan | R13 added to the doubt events (a restart Refugium sees now clears "scanned") | same, L711-723, and item 7's "Why: review r1 I-2" (L3642-3643) |
| UI brainstorm ruling 2026-10-05 09:45Z (signet challenge via `getblocktemplate` on 26.0-28.x) | This round no longer reads it on 26.0-28.x | L781-785 ("Why: review r1 I-4 …"; the ruling's read stays plan A1's, for its per-profile compare) |
| D23-E3 (Windows `%APPDATA%` first) | Not contradicted: I-5 extends it to the no-cookie case in the same order | none needed |
| MD24-1 to MD24-10 | Not changed. MD24-9's R10 pattern is reused for R14 | none needed |

## Minors and Nits

Not fixed. Filed in `design/FOLLOWUPS.md` as `ui-spec-d24-r1-node-restore-deferred-minors`
(M-1 to M-8, N-1, N-2) and `ui-spec-d24-r1-create-balance-send-deferred-minors` (M-1 to
M-9, N-1 to N-4), status `deferred-minor`, owning phase "GUI plan re-fold onto draft
24". create-balance-send M-4 (Mint's tip not age-checked) is settled by I-1's fix, not
as a Minor fix. The entry says so, and the next review confirms. node-restore N-2 and
create-balance-send N-4 carry a note that the new rows inherit them.

## Machine checks

```
$ python3 design/agent-reports/ui-spec-create-restore-cite-check.py   # on 42048c2's tree
mr citations: 53, misses: 0
rpc ... getblockchaininfo: defined 2 at v31.1, cited 19 times ... getblocktemplate: defined 1 at v31.1, cited 5 times
rpc misses: 0          (exit 0)
```

Core runs. 31.1 was fetched with `ci/regtest/get-core.sh /scratch/code/shibboleth/d24r1-core`
(SHA-256 OK, `bitcoind` v31.1.0). 26.0, 28.4 and 29.4 are the release tarballs in
`/scratch/code/shibboleth/.tmp/core-releases`. Script `d24r1-core/check.sh`, one run:

| | 26.0 | 28.4 | 29.4 | 31.1 |
|---|---|---|---|---|
| signet (`-connect=0`) `getblockchaininfo` has `time` | yes | yes | yes | yes |
| has `signet_challenge` | no | no | yes (`512103ad…52ae`) | yes (same) |
| cookie at `<datadir>/signet/.cookie` | yes | yes | yes | yes |
| regtest: cookie removed after `stop` | yes | yes | yes | yes |
| cookie after restart differs | yes | yes | yes | yes |
| old cookie after restart | HTTP 401 | HTTP 401 | HTTP 401 | HTTP 401 |
| `uptime` after `setmocktime` +86,400 | 86,403 | 86,403 | 86,403 | 3 |

`bitcoin-cli help uptime` on 26.0 and 31.1: "Returns the total uptime of the server. …
n (numeric) The number of seconds that the server has been running".

Source cites added, each checked with `git -C /scratch/code/bitcoin show <tag>:<file>`:
`src/rpc/request.cpp` v26.0 L83-87, v31.1 L104-107 (`GenerateAuthCookie`, 32 random
bytes); `src/rpc/server.cpp` v26.0 L316, v31.1 L297 (`DeleteAuthCookie` in `StopRPC`),
v26.0 L205 and v30.0 L189 (`GetTime() - GetStartupTime()`), v31.1 L187
(`TicksSeconds(GetUptime())`); `src/common/system.cpp` v31.1 L131-134 (`SteadyClock`);
`src/wallet/wallet.cpp` v31.1 L1823-1824, L1999-2001 and `src/wallet/rpc/backup.cpp`
L409-413 (the reviewer's, rechecked; L1824 is now L1823-1824, the TODO line);
`src/common/args.cpp` v26.0 L693, v27.0 L692 (`%APPDATA%` only), v28.0 L705-712,
v31.1 L764-771 (legacy `%APPDATA%\Bitcoin` if it exists, else `%LOCALAPPDATA%`);
`src/rpc/blockchain.cpp` v29.0 L1315 (`signet_challenge`; none at v28.4). The Core
directory `/scratch/code/shibboleth/d24r1-core` was removed after the record. No
target directory was made, and no `mr` text was added or changed.

## STOPs

None. The I-2 deviation is a different mechanism for the reviewer's own rule ("stop at
the first restart Refugium can see"). It needs no background call and no randomness,
and the brief allows a deviation with its reason. I flag it for the next review all
the same: if the coordinator wants the `uptime` form, it needs a per-version clock
rule (wall clock below 31.0, steady from 31.0) that this fold did not write.

## Not covered

- An edited Cookie file field left empty is not decided. It fails closed with U1's
  "cannot read the cookie file" and an empty path. This is not raised by r1.
- R1's "a request with an old cookie" and R2's and R3's "Core restarted" wording stay.
  After a restart R13 now comes first, so these rows are mostly reached in other ways
  (node-restore M-6 already covers R3's text).
- §4.2's v1 bullets and the plan are not touched. The status block gains one line (L280).
- No review has run on this fold.
