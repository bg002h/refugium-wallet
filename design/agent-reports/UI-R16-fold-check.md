R16: 0 Critical / 0 Important / 2 Minor / 1 Nit

# R16 fold check: SPEC_ui_refugium_wallet.md draft 17 (a69ae1d)

Lnn = line of the spec at a69ae1d. Read: diff 10dec00..a69ae1d, R15 report, every "retire", "condemn" and "Retired" use, L366-402, L460-480, step 7 row.

## Answer

All four R15 findings are folded. No dead end, loop, contradiction or false fact of Critical or Important weight was introduced. Two small leftovers remain: one older "retired" line still names a case that now condemns, and step 7 does not say what follows the re-engraved plate's closing run.

## Disposition of R15 findings

- R15-M1 (condemned not carried through): FIXED. L285 now says "A condemned engraver (below)". L469 says "condemned". The condemned text (L396-400) gives a replacement pointer, and L399-400 separates provisioning failures (only retire, before any seed) from later ones. That resolves L384, L386 and L391. One leftover: R16-M1.
- R15-M2 (single differing character): FIXED. Step 7 now requires a re-read of that character, treats it once, and reruns that plate's closing run.
- R15-N1 (wording): FIXED. "a second misengraving on the same engraver".
- R15-N2 (earlier-hash list tracked): FIXED. §14 item 5 now names the signed list.

## New findings

### Minor

- R16-M1. Where: L372 against L396. Problem: L372 says a key burned later into a free slot is detected by the next image check "and the engraver is retired". L396 says a rogue key is condemned. Same case, two outcomes (public plates allowed or never use again). Fix: at L372 say "condemned (below)".
- R16-M2. Where: step 7 row (L1332). Problem: after the re-engraved plate's closing run, the text does not say whether the random-position spot-check is repeated on the new plate. The seal rule says a kit seals only after "the plate spot-check below pass[es]", so the intent is probably yes, but a reader could skip it. Not a loop, since the second misengraving condemns. Fix: add "and the spot-check on the new plate".

### Nit

- R16-N1. Where: L469. Problem: the edit left a very long unwrapped line, with the bold sentence run on after "(above) [R15-M1]." Fix: rewrap.
