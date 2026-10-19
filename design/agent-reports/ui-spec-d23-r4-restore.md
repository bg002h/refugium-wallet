r4-restore: 0C/2I/3M/0N

# UI spec draft 23, review r4, slice restore (§12.1, §12.2, MD23-6..10, MD23-16)

Reviewer: Opus 5.5, medium. Read-only on `spec/ui-create-restore` at 62bc3ae (spec
text as at the r3 fold d1e7457). Whole slice reviewed, plus the §4.2.1 Reconnecting
text the slice's journey rows rely on.

## What was run (machine checks)

- mr at 94757414 (`git show`): `common.rs:card_strings` (L395), `verify.rs`
  `parse_id`/`parse_digest` (L138-160) and the digest comparison (L702-713),
  `create/kitrun.rs:mk_encode_lines` (L418-447, where the `kit mk1 plate for seat`
  lines come from), `tests/fj1_base/runs.json` (a recorded `create` stdout: the
  `kit mk1 plate for seat @i` lines are top-level lines after the kits, not inside
  any kit's `notes:` block).
- `mr` 0.1.0-dev (f8f8b786; crates = 94757414), signet, API spec §8.3 restore set:
  `verify` and `address` with both plates upper-cased and unbound: exit 0,
  `verify: passed`, seats bound by path; `address` index 0 = `tb1qpa9tgjmj…tfsw2n`.
  `verify` without seat checks: exit 0, last line `verify: passed, but seats @0, @1
  are only filled …` (the amber row).
- Core v31.1 source (`/scratch/code/bitcoin`, tag v31.1): `src/rpc/server.cpp`
  L485-489 (every RPC during warm-up throws -28 `RPC_IN_WARMUP`); `src/init.cpp`
  L1558-1561 (the HTTP/RPC server, and so the cookie, start before warm-up ends);
  `src/wallet/rpc/wallet.cpp` getwalletinfo fields (`txcount`, `private_keys_enabled`,
  `scanning`/`progress`, `descriptors` all present); `src/wallet/rpc/coins.cpp`
  `GetReceived` (L21-78: `minconf` 0 counts depth-0 payments, skips conflicted and
  immature coinbase; "Address not found in wallet" for a script not IsMine).
- Not run: a live Core (r3 and the fold ran every RPC shape this slice uses on 31.1
  regtest; no new RPC or argument entered the slice in the fold).

## Create-input table (restore slice)

| Call | Required inputs | Spec gives | Verdict |
|---|---|---|---|
| `api::verify` | `card` | card lines, optional `digest`, `keys.keys` (plates), `seat_checks` | ok (run) |
| `api::export` | `card`; `height`, `time` | card, plates, seat checks, tip | ok (r3 run); records now refused at entry |
| `api::address` | `card`, `epoch`, `slot`, `index`, `height`, `time` | all | ok (run, upper-case plates too) |
| `listwallets`, `listwalletdir`, `loadwallet`, `createwallet`, `getwalletinfo`, `listdescriptors`, `importdescriptors`, `rescanblockchain`, `listunspent`, `getbalances`, `getreceivedbyaddress`, `deriveaddresses` | as r3's table | unchanged since r3 | ok |

No missing required input.

## r3 findings in this slice

- r3 I1 (key records reach export/address): fixed as the fold record says (§12.1
  "What each field accepts" refuses `[` and `@<n>=[` at entry; legend overrides;
  journey row 3; §4.1.1 mapping row). Residual advice defect: M1 below.
- r3 I2 (concurrent step 6 runs, -4/-35): fixed as recorded (§4.2.1 "One step 6 run
  at a time"; §12.1 Core errors names -4 and -35). Residuals: I1 and I2 below, both
  in the new Reconnecting text.

## Deferred minors re-graded (text the fold changed)

- r2 restore M3 (import interrupted in this session → 5a's "earlier session" text, no
  forced rescan): now reached automatically through Reconnecting instead of Retry.
  Outcome unchanged and fail-safe (5a's amber stands above every amount and address
  until a Rescan): still **Minor** (M3 below restates it).
- r2 restore M5 (`loadwallet` wait with no text): closed for -4 and, inside
  Reconnecting, by "the Reconnecting text stays"; a first-session `loadwallet` of a
  long-unloaded N still has none: still Minor.
- r1 restore M2 / r2 restore M6 (legend lines missing for `--card`, `--try-seatings`,
  `@i=`, `--history`, `mk repair`): the fold made mk1 plates Restore's only key form,
  so a typo'd plate's `mk` checksum text is met more often; it is a refusal that
  fails closed: still Minor.
- r3 restore M1, r2 restore M1/M2/M4, r1 restore M1/M3-M6: text not changed by the
  fold; not re-graded.

## Important

### I1 [fold] Reconnecting re-runs step 6 for "a step 6 reached in this session", even after an input change cleared its results

**Where:** §4.2.1 Reconnecting item 3 ("When they pass and §12.1 step 6 has been
reached in this session, Refugium runs step 6 once, from item 2") and item 4 ("or,
when step 6 has not been reached …"), against §12.1 L3290 ("changing any input of
steps 2 to 4 clears steps 5 and 6's results").

**Failure.** The amber state "Checked, not every seat tied" tells the holder to go
back to step 4, add the seat checks and check again; doing so clears steps 5 and 6's
results (the export's `WatchDescriptor`s and the set id that names N). If Core
restarts (or the connection drops) before the holder presses Check again, Reconnecting
item 3 must "run step 6 once", but step 6 has no descriptors and, before Check, no set
id to name N. The text gives no answer; a Sonnet implementer must choose between
(a) skipping step 6, (b) re-running it with the stale, cleared descriptors and N, or
(c) running it with an empty list, which item 5 reads as "nothing missing" and turns
into "Watching, earlier scan" for a wallet with no descriptors of this run. The same
hole opens when the holder has re-run Check for a different card (results present for
set B, step 6 never reached for B): item 3 would create and import B's wallet without
the holder pressing "Watch this setup". None of these shows a wrong amount, but which
state appears is undecided. Likelihood: editing inputs after Watching is what the
amber state instructs, so only the restart is unusual: one condition, so Important.

**Fix text.** Item 3: "When they pass and step 6 has results in this session that no
later input change has cleared (§12.1: changing an input of steps 2 to 4 clears them),
Refugium runs step 6 once, from item 2, with those results (one run at a time,
below)." Item 4's parenthesis: "(or, when there are no such results, when checks 1
to 9 pass)". Add to §12.1 after L3290: "An input change also stops any Reconnecting
run of step 6 from being started for the old results; the holder's next Check and
'Watch this setup' start it."

### I2 [fold] After a Core restart the first reply is usually -28 (warm-up), which is not a Reconnecting trigger: the holder gets "Node error" and a manual Retry, not the journey row's Reconnecting

**Where:** §4.2.1 Reconnecting ("any call that gets HTTP 401, JSON-RPC error -18 … or
no HTTP reply … starts Reconnecting") and the Node error paragraph ("an RPC error other
than those above; not HTTP 401, -18 or no reply … gives the state Node error"); §12.1
journey row "after 6 | restarts Bitcoin Core while Balance, Receive or Send is open |
… the next call gets no reply, HTTP 401 (Core wrote a new cookie) or -18".

**Failure.** The fold makes Refugium re-read the cookie before every request, so after
a restart its first request carries the new cookie and passes authentication. Core
starts its HTTP/RPC server, and writes that cookie, before warm-up ends
(`src/init.cpp` at v31.1 L1558-1561), and while warm-up lasts every method throws -28
(`src/rpc/server.cpp` at v31.1 L485-489): loading the block index and verifying
blocks takes seconds to minutes on a synced signet node. So the next Balance refresh
(60 s) runs check 10 (`getwalletinfo` on N), gets -28, and lands in **Node error**
("… answered with an error: -28 Loading block index…") with Retry; no Reconnecting,
no automatic `loadwallet`. Retry runs checks 1 to 9, then check 10 gets -18 and only
then Reconnecting starts. The holder sees an error state the journey row says does
not happen; §12.2's own calls (`listunspent`, `getbalances`, `getreceivedbyaddress`)
getting -28 have no state at all. Fails closed (no amount shown), but on the ordinary
restart path r3 called typical: one condition, so Important.

**Fix text.** §4.2.1 Reconnecting, first paragraph: "any call that gets HTTP 401,
JSON-RPC error -18 (…), JSON-RPC error -28 (`RPC_IN_WARMUP`: Core restarted and is
still starting; it answers every method so until its start ends, `src/rpc/server.cpp`
at v31.1 L485-489) or no HTTP reply … starts **Reconnecting**". Node error
paragraph: "not HTTP 401, -18, -28 or no reply, which are checks 2, 2a and 3 at
Connect and Reconnecting after it". "A call that gets HTTP 401, -18 or no reply while
Reconnecting runs" → "HTTP 401, -18, -28 or no reply". §12.1 journey row "after 6":
"the next call gets no reply, HTTP 401, -28 (Core still starting) or -18: §4.2.1's
Reconnecting …".

## Minor

- M1 [fold] Step 3's record refusal says "Your kit notes print, for each seat, a `kit
  mk1 plate for seat @<i>` line": those lines are top-level `create` output after the
  kits (`create/kitrun.rs:418-447`; recorded run `tests/fj1_base/runs.json`), in no
  kit's `notes:` block, and a kit's notes carry no `mk encode` line for its holder's
  own seat; say "the creator's saved Kits output (§8.3 step 5) prints …".
- M2 [pre-existing] Whether the whitespace rule runs per Card-strings line or on the
  whole field is unsaid; whole-field joins a pasted `mk1` line onto the card string
  (mr's checksum refusal, not "Line <n> is not a card string"): say "each line".
- M3 [pre-existing; r2 M3 re-grade] An import interrupted in this session (now via
  Reconnecting) shows 5a's text, which says "an earlier session"; fail-safe.

## Journey walk (divergences from the author's tables)

Re-walked steps 1-6, Balance and Receive against the §8.3 set and the fold's text.
New: I1 (amber → edit seat checks → Core restart), I2 (Core restart with Balance
open, warm-up reply), M1 (own-kit holder follows the refusal's pointer), M2 (plate
pasted into Card strings). Checked and sound: upper-case and unbound plates (run);
a typo'd card, plate or seat check refuses with code 1; set id typed as digest; the
"passed, but" verdict's two-row split (verify's exit-0 last line is always one of
the two); a second restore of the same set (N loaded, nothing re-imported, 5a until
a Rescan); timestamp 0 with an unpruned node and `rescanblockchain`'s default start
height 0; Receive's `getreceivedbyaddress` `minconf` 0 (a depth-0 payment marks the
index used; a conflicted one does not, which holds no funds); range 0..999 matching
the import range; foreign descriptors in N excluded by `parent_descs`.

## Design concern (ungraded)

The digest-with-spaces case (r1 M5, deferred, text untouched) gives mr's "this is not
that engraving" for a correct digest typed in groups; worth deciding with the plan.
