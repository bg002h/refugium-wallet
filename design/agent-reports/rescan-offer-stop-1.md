# Rescan offer STOP 1: how Refugium knows a scan ended in an earlier session

Opus build agent, branch `fix/rescan-offer`, 2026-10-21. First built PROVISIONAL
as option A (no record across sessions); listed in FOLLOWUPS `rescan-offer-provisional`.

**Status: RULED** by Brian, 2026-10-21, verbatim: "Look in debug.log; time is usually
recorded there. But also store time manually as in A". Here, the coordinator's
relay defines "as in A" as Refugium storing the wallet name and the time its last scan
finished in its config folder. That differs from option A as written below, which
stored nothing. Both sources are built: Refugium's scan record (option B's file, in
the config folder) and Core's debug.log (option D). The newest end wins. See spec
erratum D24-E6, §12.1 "The scan's end from earlier sessions", and the build report's
"Fold: STOP 1 ruling".

## Question

Brian's rulings of 2026-10-21, verbatim: "Reconnecting should not force a rescan
but if scan not completed recently it should offer one." and "Recently means
during that session or within 24 hours". For a scan in the current session
Refugium knows (its run saw the import or rescan end). For a scan in an earlier
session, how does Refugium know it ended, and when?

## Facts

- Core reports no scan's end, for any version the spec supports (Core 26.0 to
  31.1). `getwalletinfo` (Core 31.1 help, signet node): `"scanning" : {...}
  (json object) current scanning details, or false if no scan is in progress`,
  with `"duration" : n, (numeric) elapsed seconds since scan start` and
  `"progress"`; `"birthtime" : xxx, (numeric, optional) The start time for
  blocks scanning. It could be modified by (re)importing any descriptor with an
  earlier timestamp.`; `"lastprocessedblock" : {...} (json object) hash and
  height of the block this information was generated on`. Core 26.0's help
  (regtest, version 260000) has `scanning` and `lastprocessedblock`, and no
  `birthtime`. `lastprocessedblock` follows the tip whenever the wallet is
  loaded, whether or not a scan ended; `birthtime` is a start time. Measured on
  the walk's wallet `watch-c28a084c` (Core 31.1 signet): `"scanning": false`,
  `"birthtime": 1`, `lastprocessedblock` height 327319 = the tip.
- The spec forbids storing anything between sessions: §4.2.1 "This round has
  one profile, **Signet**, and stores nothing (no plan A5 profile file): every
  value below lives in memory until Refugium closes (MD23-5)."; §10.3 "Refugium
  stores nothing between sessions (*pending* MD23-5). It writes exactly two kinds
  of file, each only to a path the holder picks in a save dialog"; §12.1 "stores
  nothing (MD23-5): the next session types the same inputs again and reuses the
  wallet in Core (step 6)."

## Options

- **A. No record across sessions (MD23-5 stands).** The session fact "scanned"
  does not hold when a session starts, so a wallet set up in an earlier session
  gets the offer at the session's first "Watch this setup" (never a forced
  rescan). Cost: an offer the 24-hour rule says is not needed, when the earlier
  session's scan ended less than 24 hours ago. Fails safe: an extra offer, never
  a missing one.
- **B. A small state file** (wallet N to the time its scan ended), read at
  start. Meets the 24-hour rule exactly. Breaks MD23-5 and §10.3's "writes
  exactly two kinds of file", needs a path rule per OS, and the G-4 no-write test
  changes. Needs Brian's ruling on MD23-5.
- **C. Write the time into Core's wallet** through an RPC that stores wallet
  data (for example `setlabel` on index 0's address). Core writes it, so MD23-5
  holds in letter only; the label shows in Core's own GUI and in `listlabels`,
  and Refugium would be writing to the holder's wallet for its own bookkeeping.
- **D. Read Core's `debug.log`** next to the cookie file for "Rescan completed"
  lines. Fragile: `-debuglogfile`, `-nodebuglogfile` and `-shrinkdebugfile`
  change or drop it, and the line does not say whether the scan began at
  height 0 or was a load-time catch-up.

## Recommendation

A, built PROVISIONAL. It keeps a settled ruling (MD23-5), costs one offer per
new session at most, and the offer and note texts say "in this session or the
last 24 hours", so they stay true under B if Brian later rules for it.
