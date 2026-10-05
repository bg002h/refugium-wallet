# RECHECK-0950 (Sonnet, changed lines of the 09:50Z fold only)

Verbatim report. All four findings folded in the same commit (Minor 1 marked as an
inference; Minor 2 left with the framework thread, PR 4; Nit 3 O-10/O-12 bullets
updated; Nit 4 reflowed; "asked" changed to "to be asked").

RECHECK-0950

Verdict: both items are carried faithfully. No Critical or Important findings. Two Minor items and two Nits, below.

Item 1 (spec §4.5, SPEC_ui_refugium_wallet.md:1364-1366): matches the ruling. Linux and Windows proven and macOS not attempted agree with SPEC_framework_slint.md:86-91, and G-14 and O-1 both exist. The fold row (:3422) is accurate.

Item 2 (P-23 option b): S7 (plan :2568-2575), F9b (:1270-1274), R4 (:2777-2787), the FOLLOWUPS entry and the new table all carry it. They state:
- S7 has its own archive, built and checked as G-10a's, mirrored by every builder.
- The fork has an F9b archive.
- R1 need not precede S7.
- The archives appear in S7's and R4's Done-when. R4's text and Done-when both name all three archives.

No contradiction found with:
- S7 Depends or the §6 S7 row (:2838). No edge added, and S7 does not depend on R1.
- R4 Depends (R3, S7). R3 depends on R2, which depends on R1, so R1 still precedes R4 and nothing breaks.
- R1 (:2689-2715). It still reads "G-10a's archive", which is fine.
- The long-pole text at :2869 ("R1 in parallel").

The cited addendum items are consistent:
- G-10a exists.
- "Checks 1 to 5" is the numbering in the R11-I1 fold row (:1502, "renumbered 1 to 5").
- `ARCHIVE-SHA256SUMS` is written by the release builder (:813).
- O-10 names the release builder (:1259).

Minor
1. Plan :2573-2574 "Each re-signed S7 release (R2's re-sign loop) gets its own archive" is an inference beyond the ruling. The ruling says only "every S7 release". The fold row (:4090) also says "each re-sign included". Mark it "(inference: each re-sign is an S7 release)", or drop it.
2. Plan :2569-2572 says "its own `ARCHIVE-SHA256SUMS`". It does not say the S7 archive is covered by an `ATTESTATION-1` signature, or by a second one. G-10a signs `ATTESTATION-1` over both files (addendum :817-819, :1183). R1's text at :2692-2696 does state this. The fix is to add "signed per G-10a's `ATTESTATION-1`" or mark the point open. Also unstated: what the S7 archive contains, given that "the same way as G-10a" was written for the app toolchain, and whether check 5 can apply to it.

Nit
3. Stale nearby text that still describes only R1's archive:
   - Plan :3009 (§9 item 1, "who makes G-10a's archive (R1)").
   - Plan :3014-3016 (O-12 bullet, "R4 mirrors the archive").
   - Plan :3988 (P-8 row).
   - Plan :4030 (the PLAN-R28-M10 row, "R4 mirrors and later publishes what R1 made").
   - The last of these is history, and its "not stated in the addendum" sentence is answered by the new 09:50Z row. The first three are live text and are not wrong, just incomplete. Consider "archives (R1's, S7's, F9b's)" at :3009 and :3014-3016, or leave them if you keep strictly to the ruling.
4. Spec :1365-1366 has two overlong lines (the second is 109 characters), which breaks the wrap used elsewhere. Reflow.

Also noted, not an issue: the F9b addition says the fork thread was "asked" by the UI brainstorm thread. The ruling says the brainstorm thread sends that ask, so "asked" is stated as done. Consider "to be asked", unless the ask has actually been sent.
