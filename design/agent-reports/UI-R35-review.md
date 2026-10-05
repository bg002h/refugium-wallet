# UI spec review R35 (full review of DRAFT 22 at 15a4b54)

Scope: the whole of `design/SPEC_ui_refugium_wallet.md` (S) at 15a4b54 (branch
claude/project-thread-rcj081), with emphasis on the restructured §4.4 "Engraver outcomes".
Checked against the UI brainstorm ruling 2026-10-05 06:30Z (`ruling-0630.md`) and the
earlier rulings (03:40Z to 04:55Z), `OWNER-READ-45c3fe4.md`, `git diff fa950e2 15a4b54`,
and the plan `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at 15a4b54: §3b, A7, A9 and
S4's outcome table. Read-only, except for this report.

## Summary

The fold is faithful and complete at the level of the §15 table. Every owner-read finding
and every 06:30Z item has a row: I1 to I6, M1 to M16, N1 to N5, the three simplifications,
the CHIPID-only form, and the note that the rehearsal key and the two-unit rule are
intended. The single precheck refusal text matches plan A7 word for word. I1, I2, I3 and
I5 are folded as ruled.

Tables that were not meant to change are intact: every pipe-table row outside the new
outcome table and the new §15 table is byte-identical to fa950e2, except the two label
edits the owner read asked for (M1, N4), and every table has a consistent column count.

The new table still has gaps:
- The image check gives no precedence among rows C5 to C9.
- The new online revision-id comparison (C3) runs after the session's seeds are typed, and
  "has taken seeds" has no defined moment. On a first session this can skip exposure
  handling.
- Two paths that use BOOTSEL or an image check were not given the 06:30Z protections: a
  payload write, and a holder's own engraver.
- The narrowed honest-unit claim is still false for a lock-induced unreadable revision
  row.

## Judgement of the four worker choices

| Choice | Verdict |
|---|---|
| Secure boot kept fixed pending a ruling (S:427-428) | **RULE** (M1). Holding it fixed is the conservative position, since treating it as a revision bit would let a secure-boot-off revision be provisioned. But the 06:30Z list ("only" the bits provisioning writes or must find *empty*) does not cover a bit that must be found *set*. Plan §3b cites 06:30Z as its authority (P:237, P:396 "must be found set, 06:30Z"), which contradicts the spec's *pending*. No question is queued in S §14 or P §9. |
| `ENABLE_OTP_BOOT` clear treated as "must find empty" (S:426-427, 433) | **Sound.** It falls within 06:30Z's general criterion ("bits provisioning … must find empty"), and plan §3b agrees (P:396-ish row "must be found clear"). The spec states no reason (N4). |
| No precedence among C5 to C8 when several apply (S:625-627) | **Unsound** (I1). This is not a new rule, but it leaves a gap that an implementer can fill on the fail-open side. |
| Resume repeats steps 2 and 4 (S:511-512) | **Sound** (*default*, no OTP write, flash not trusted across an interruption; it matches P S4 "Resume"). Only P1's wording disagrees (M9). |

## Important

**R35-I1. The image check has no precedence among C5 to C9, so a board with a rogue key
and another difference can be handled as (iii) and its exposure cleared by a "No".**
S:625-627 orders only P3 to P7 and C1 to C4. For the others it says only that "the first
row that applies decides", which has no meaning without an order. P S4 (P:1366-1368) says
the same.

C5 (i), C6 (ii) and C8 (iii) can all apply at once, for example a slot-2 key plus a
changed `FLASH_DEVINFO`, or an unknown image plus a changed fixed bit. The offline row
"shows the sub-id by name" (S:641) and the online menu takes one pick. If (iii) is shown,
"No" exposes nothing, while (i) would expose every seed since provisioning. C7 (no
verdict) and C9 (not passed) can likewise mask C5, C6 or C8 for one round.

Fix (*default*, confirm with Brian if wanted):
- State the order "C1 to C4, then C5, C6, C8, C7, C9" in the prose. Equivalently: when
  several condemned rows apply, the sub-id with the widest exposure is shown, (i) before
  (ii) before (iii), and any condemned row wins over C7 and C9. This follows the
  fail-safe direction of "Not sure counts as (i)".
- Mirror it in P S4's Order paragraph.

**R35-I2. Row C3's online comparison runs after the session's seeds are typed, and nothing
defines when the registry records "has taken seeds". A first session can therefore be
condemned with no exposure handling.**
- The typed id arrives with the code at the end of step 3 (S:1211-1215; §8.1 S:1636).
  By then the fork has already taken that session's seeds.
- Exposure applies "only when the registry shows the CHIPID has taken seeds; otherwise
  the outcome is recorded without asking" (S:627-629). Neither S nor P (A9, P:1157) says
  when that flag is set.
- So on the engraver's first session, if the flag is set only once the code is accepted,
  C3 records the board condemned without the exposure question. The seeds just typed into
  a board whose revision a host changed then go to mint. This is the fail-open class that
  owner I1 named.
- The window for (iii), "from the last passing check on" (S:637-638), is also undefined
  for C3-online. The check under report passed offline, and every session's id is
  compared only at mint. So the window must start at the last check whose code *and* id
  the online app accepted.

Fix:
- §4.4 "The revision id goes online too": typing a session's code marks the CHIPID as
  having taken seeds for that session *before* the C3 comparison.
- For exposure, a "passing check" online is one whose code and typed id the app
  accepted. C3's window starts at the last such check, so the reported session's seeds
  are included.
- Mirror both in P A9.

**R35-I3. The narrowed honest-unit claim (S:451-453) is still false. A different lock on a
page provisioning never writes, which 06:30Z says is refused and not condemned, can make
revision rows unreadable, and P6 condemns that.**
- 06:30Z item 4: "different lock => 'revision unknown', refused not condemned".
- P6 (S:652) condemns "a revision row outside the walked rows that cannot be read", (iii).
- A revision whose vendor read-locks, for example, page 0 (`CRIT0` 0x038 to 0x03f) or
  page 1 (`FLASH_DEVINFO`, `USB_BOOT_FLAGS`) has fixed bits at their retail values. It is
  still condemned at the precheck.
- P6's "plan H0 confirms a retail unit reads every compared row" covers only the
  revisions H0 reads, not a later batch at a user's precheck.

The 04:55Z rule ("an unreadable revision row condemned as (iii)") and 06:30Z item 4
conflict here, and the spec silently keeps 04:55Z.

Fix (RULE question for Brian), either:
- (a) at the precheck, an unreadable revision row outside the walked rows on a board
  whose fixed bits pass is P7, refused with the CHIPID-only form (the board has no
  seeds); or
- (b) keep P6 and narrow S:452-453 to "… and whose compared rows all read".

Plan §3b and P6 (P:1428) follow whichever is chosen.

**R35-I4. "BOOTSEL not seen" at a payload write on a seed-taking board keeps the
pre-06:30Z handling: no Retired outcome and no exposure question.**
- Ruling 06:30Z item 3 is stated for "a board that has taken seeds", not only at an
  image check.
- Step 6's failure table (S:1619) still says "Check the button route and cable; if it
  keeps failing, use another provisioned SeedHammer", **as at the image check**. That is
  the old text, and the "as at the image check" pointer no longer gives the C11 outcome.
- §4.4 "Each cycle" (S:728-732) has no BOOTSEL row.
- Every step-6 engraver has taken seeds (step 3). The owner-I3 reasoning applies in full:
  a host can set the BOOTSEL-disable bits.

Fix, without editing the §8 table: §4.4 "Each cycle" adds "BOOTSEL not seen at a payload
write: rows C10 and C11 apply (Retired and the exposure question on a board that has
taken seeds)". The fold row notes that the §8 step 6 cell's "as at the image check" now
resolves to C10 and C11. Mirror this in P A9 and S4.

**R35-I5. A holder's image check on their own engraver never sends its revision id online,
so check (b) still rests on the holder's eyes.**
- The holder reports the CHIPID and revision id once, before the plan (S:343-345).
- Their gate takes only "the holder's image-check code" (§8.1, S:1647-1648). P A9's
  holder gates (P:1196-1199) have the same gap.
- So the 06:30Z item 1 protection (C3 online; C4 accepted only on equality) does not
  cover holders. This is the exposure-silently-cleared class owner I1 raised.

Fix: S:1647-1648 and the holder bullet at S:341-353 add "with the revision id the check
showed, with its check characters", compared with the reported id (rows C3 and C4).
Mirror in P A9.

## Minor

**R35-M1 (RULE). Secure boot is fixed and marked *pending*, but no question is queued, and
the plan cites 06:30Z for it.**
- S:427-428 says *pending* ("a question is with Brian", S:133-134).
- Neither S §14 nor P §9 carries the question.
- P §3b (P:237, P:396) labels it "fixed (must be found set, 06:30Z)", while P's own fold
  row (P:2494) says "pending a ruling".

Fix: add the question to S §14, or send a decision card, framed as "fixed (an honest
secure-boot-off unit is condemned at the precheck) or revision (such a revision could be
recorded and provisioned)". Change P:396 to "fixed, *pending*" without the 06:30Z
citation.

**R35-M2 (RULE, plan side). "A buffer-cap overrun" in P7 is undefined, and the plan dropped
it.**
- 06:30Z names "buffer-cap overruns" as a white-label anomaly.
- S P7 (S:653) and the §15 M13 row (S:2322) list it, but the spec no longer defines the
  caps. The boot-read subset was removed, and plan §3b is cited for definitions.
- P §3b item 5's anomaly definition (P:323-333) and P S4 P7 (P:1429) omit it. P:331-333
  says 06:30Z "replaces … its buffer table".

So the spec and plan P7 rows differ, and the plan narrows a ruled anomaly. Fix: either
restore a defined buffer-cap overrun in P §3b item 5 (a string definition whose count
exceeds the boot ROM's field cap, with a vector) and in P7, or ask Brian to drop it and
remove it from S:653 and S:2322.

**R35-M3. Conditions are covered twice.**
- C2 (S:657) and C8 (S:663) both list "a revision row it cannot read". C8's "any OTP row
  it cannot read" should read "any fixed row it cannot read", since C2 already takes
  every no-id case first.
- P5 (S:651, "verify the boot ROM refuses") and P9 (S:655, "an install whose verify …
  keeps failing") overlap. The pre-restructure text said "fails by a mismatch at its
  verify".

Fix: narrow C8 as above, and say "a verify that keeps failing by a mismatch" in P9. Same
in P:1430-1440.

**R35-M4. The rows that produce the CHIPID-only form are under-listed.**
- A precheck P4 (key fault) is found before the id is computed (S:497-499; P:351-353 "a
  fixed-bit fault condemns before the id is computed (S4 rows P4, P6)"), so it has no id.
- Yet the CHIPID bullet (S:389-392 "the outcome table … names the rows that produce
  it"), the §15 row (S:2328 "rows P6, P7 and C2"), and P A7 (P:1099) omit P4.
- P6 says "CHIPID-only form when no id", but P6 never has an id.

Fix: P4's user cell adds "at the precheck, the CHIPID-only form". P6 says "the
CHIPID-only form". Update S:2328 and P:1099.

**R35-M5. The image-suspect follow-up is shown in some table rows and not others.** The
prose says it appears for every (i) and (ii), offline and online (S:638-641). C5 and C6
name it, but P4 (i) and P5 (ii) do not (S:650-651). Fix: add it to P4 and P5, or drop it
from C5 and C6 and leave the prose to carry it. Each rule is meant to be stated once.

**R35-M6. "Retired" now has two plate rules but one state, and Retired by C11 has no
disposal or exit rule.**
- P9-Retired may engrave public plates. C11-Retired engraves none (S:666, 671-673).
- Yet "v1 has one retired state" (S:673-674), and the registry lists one "retired" state
  (S:404). The online app cannot tell which plate rule applies. P A9 (P:1154-1156) gives
  P9 its own pick but C11 shares "BOOTSEL not seen".
- A C11 board can never meet the custody rule's exit: a later check or erase needs
  BOOTSEL.
- Nothing says whether a later passing image check lifts C11's Retired.

Fix:
- The registry records the cause, or C11 is "Retired, no plates".
- A C11 board is disposed of by destroying its flash chip.
- C11's Retired is terminal (06:30Z: "no seeds, no plates").

**R35-M7. A board first met with a complete sequence (P2) has no defined registry entry.**
- P2 skips the precheck, which is where the CHIPID and id are shown and typed for
  registration (S:534-538).
- For a CHIPID not in the registry (a used or mis-registered board), C3's online
  comparison has no "registered id" to compare against (S:614-620). Neither S nor P A9
  says whether the app refuses the result or registers the board from it.

Fix: the online app refuses an image-check result for a CHIPID it does not hold as
provisioned, and points the user to the guide ("buy new and sealed").

**R35-M8. Image checks with no code collect no revision id online.** The check before a
payload cycle after loss of custody (S:552-553, 728-729) and the custody-rule check are
never typed online. For these, check (b) is by eye only, and the online app's "last
passing check" may not know about them. Fix: either type the id (with check characters)
after every image check, or state that only checks typed online count as passing for
exposure windows (ties to R35-I2).

**R35-M9. Resume wording disagrees.** P1's outcome is "resumes at the first incomplete
step" (S:647; P:1423), but step 1 says a resumed run repeats steps 2 and 4 whatever the
prefix (S:511-512; P:1379-1381). Fix: P1 should read "repeats steps 2 and 4 and resumes
the OTP writes at the first incomplete one".

**R35-M10. The one P7 text can mislead a permanent refusal.** The guide line, "a later
release may know the revision" (S:653), is wrong for a white-label anomaly, which is
permanent. The ruled text stands. Fix: the guide adds "if a later release still refuses
it, use another SeedHammer, bought new and sealed".

**R35-M11. C10 and C11 share one online pick.** P A7 maps "BOOTSEL not seen" to P8, C10
and C11 (P:1097), and A9 retires a seed board on that pick. The spec does not say that
C10 (the first failure, "try again") is offline only. Fix: C10's row says "nothing is
recorded online; only C11 is picked" (S:665).

## Nit

**R35-N1.** "The precheck evaluates P3 to P7 in order" (S:625) and "(rows P4 to P6)"
(S:498) include rows that are not precheck rows: P3 is the re-reads, and P5 is steps 2
and 4. Write "P4, P6, P7" (P2 first) and "rows P4 and P6".

**R35-N2.** S:616 "(the CHIPID-only form when there was none)" sits in the "with the code"
sentence. A coded pass always has an id, so the form only reaches the app with C2's pick.

**R35-N3.** P9 does not cover a page-lock write or a `KEY_VALID` bit that reads back
wrong after rewrites (S:529-531, 655). Lock rows are not "flag rows". Add "or a lock row".

**R35-N4.** S:426-427 does not say why `ENABLE_OTP_BOOT` "must stay clear". Cite 06:30Z's
"must find empty".

**R35-N5.** P2's "complete sequence" (S:494-496, 648) does not say whether it means
"every bit provisioning writes is set" (contains) or "fixed bits exactly provisioned". The
outcomes come out the same either way, but say "every bit of provisioning's writes set".

**R35-N6.** Owner I4's known limitation is plan-side only (risk 9). §4.4's narrowed claim
(S:452-453) would be clearer with one clause saying that an upstream key added in slot 2
or 3 is condemned as (i) by rule.

Tally: 0C/5I/11M/6N
