# Rescan offer STOP 2: a Connect to another node

Opus build agent, branch `fix/rescan-offer`, 2026-10-21. Built PROVISIONAL as
option A; listed in FOLLOWUPS `rescan-offer-provisional`.

## Question

The rescan ruling (2026-10-21) stops a Connect clearing "scanned". §12.1's
journey row "opens step 1 mid-session and connects to another node (another
port, or a second datadir)" reaches a different Core, whose wallet N is a
different file that this session never saw scanned. Which Connects keep the
fact?

## Options

- **A. Keep it only for the same port and cookie file.** "Scanned" records the
  port and cookie file of the Connect its scan ran under, and holds only while
  the latest Connect used the same two. A Core restart keeps both (its cookie
  changes, not the cookie file's path). Another port or datadir gives the offer.
- **B. Keep it for every Connect.** Simpler; but a second node's half-scanned
  wallet N would show amounts with no offer and no note.
- **C. Identify the node by a Core fact** (for example the signet challenge or
  `getblockchaininfo`'s genesis). Two signet nodes share both, so it cannot tell
  them apart.

## Recommendation

A, built PROVISIONAL: the wrong outcome of B (amounts that may miss payments,
shown with no word) is worse than A's (an offer that may not be needed).
