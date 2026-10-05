# PLAN-R6: focused re-check of the R5-I1 fold (plan draft 7, f929084)

Scope: `git diff bafb3eb f929084 -- design/IMPLEMENTATION_PLAN_mr_gui_v1.md`, read against the whole plan's S4, A0d, §6, the §7 board table, §9 and R2. Earlier Minors and Nits are not re-reported.

## Verdict on R5-I1: closed

Each of R5's fix bullets is carried.
- **Build feature.** The mimic profile is behind a test-only cargo feature `rehearsal` (S4, L654-656). A0d's feature-graph check fails if that feature is on in any release build (L450-451).
- **Mimic profile gate.** It runs only on a CHIPID in the recorded rehearsal-board list, and it refuses the fork key (L656-657).
- **Production profile gate.** It refuses a listed CHIPID and the rehearsal key hash (L657-658).
- **Done-when.** Each refusal is provoked in S4's Done-when (L666-669).
- **Dependencies.** S4 now depends on A0d (L661), and §6's row agrees (L824).
- **Fold table.** The §10 R4 table has an R5-I1 row (L1040), and the status line is updated.

**Cycle check, scripted.** I parsed §6's table into a graph and ran a DFS over it. There is no cycle. A0d's upstream is {A0, M0d, M0c, M0b, M0a, M0-pre, M-1, A9a}, and S4 is not in it. The new A0d → S4 edge adds no delay, because S4 already sits behind A9, which waits on M0c and M0g.

**Wrong refusals.**
- A holder's engraver and the real SeedHammers #1 to #3 are not on the rehearsal list. Their CHIPIDs are unique 64-bit IDs, so neither gate refuses them. That holds only once the sentence defect in m1 below is fixed.
- The mimic gate needs both the test-only build and a listed CHIPID. Even if the feature leaked, a real SeedHammer would still be refused.

## Critical
None.

## Important
None.

## Minor

**m1. A pronoun left over from the edit makes the production profile "run only on rehearsal boards" (S4 L657-660).**
- Draft 6 read: "...it runs only on 16 MB RP2350B boards at A4 ... bought for rehearsal, their CHIPIDs recorded". There, "it" was the mimic profile.
- Draft 7 inserts "The production profile refuses any CHIPID on that list and the rehearsal key hash;" just before that clause. So "it runs only on ... boards ... bought for rehearsal" now attaches to the production profile.
- Read literally, the production profile both refuses every listed rehearsal board and runs only on rehearsal boards. It would therefore run on nothing, and would refuse SeedHammer #2 and every holder's engraver.
- It fails safe and would show up at the first SeedHammer #2 run, so this is Minor. It is still the defining sentence of an irreversible-step gate.
- **Fix:** move the A4/16 MB clause back onto the mimic profile, for example "The mimic profile runs only on ...; the production profile refuses ...".

**m2. The plan does not say where the rehearsal-CHIPID list lives or how it reaches the Sitting image.**
- The production profile's gate runs in the release Sitting image (S7). So the list must be a release-build input: a committed file compiled into, or shipped in, the image.
- If it is a committed, reviewed file, that is harmless for reproducibility. But the list is then frozen at S7. A rehearsal board bought after S7, or one never recorded, is not refused by the production profile.
- Such a board would then hit R5's second consequence: fork key into slot 1 of a Pico Plus 2 W.
- This also intersects with the A0d design. A0d checks feature graphs and not data files. If the list were gated behind `rehearsal`, the production profile in a release build would have no list at all, and its gate would vanish silently.
- **Fix:**
  - State that the list is a committed file built into every Sitting build, independent of `rehearsal`.
  - State that boards are recorded before S7, and that a later board needs a new Sitting release or must not be used with the release image.
  - Optionally, add a test that the release build's list is non-empty and equals the committed file.

**m3. The `rehearsal` arm of A0d's check is never provoked as a failure, and its scope is "over `mr-codec`".**
- A0d's check is described as "`cargo tree -e features` over `mr-codec`" (L449-450). The `rehearsal` feature belongs to S4's provisioning code, which is the Sitting app or a provisioning crate, not mr-codec as far as the plan says. A check scoped to mr-codec's features would not see it.
- A0d's Done-when ("fails on a deliberately mis-featured build") is met at A0d time, when the `rehearsal` feature does not exist yet.
- S4's Done-when lists "the `rehearsal` feature absent from the release builds". That is an observation, not a provoked gate. Every other gate in the same sentence is provoked.
- **Fix:**
  - Name the crate that owns `rehearsal`, and widen A0d's check to that crate's root features.
  - In S4's Done-when, write: "A0d's check fails on a release invocation with `rehearsal` turned on".

**m4. R2's "image-check failure rows on a Pico Plus 2" conflicts with the new gates if the production-profile refusal covers the whole S4 run (R2 L760; S4 L657).**
- R2 runs S7's release, which has no `rehearsal` feature, so the mimic profile is unavailable there.
- The plan does not say whether the production profile's CHIPID refusal covers only the key-burn and OTP steps, or every S4 row, including the precheck and the image check.
- If it covers every row, R2 cannot run the image-check rows on a listed Pico Plus 2 with the release image. Only the emulator alternative would remain.
- **Fix:** state the refusal's scope (the OTP writes and key burn only), or have R2 say "emulator, or a Pico Plus 2 under a `rehearsal` test build".

**m5. The retail-mimic preparation script is not under the CHIPID gate (S4 L645-651; §9 item 5).**
- The script refuses only a non-A4 revision. It writes OTP rows (slot 0 key, secure boot, page locks, white-label rows) under §9 item 5's no-go-ahead exemption.
- On a real SeedHammer, such as reserve #3, most of these writes would match the existing values. But nothing makes the script's run conditional on a listed CHIPID, so the exemption is not kept off real boards for this script either.
- **Fix:** the preparation script also requires a listed CHIPID, and sits behind `rehearsal` too. Add one provoked refusal row for it.

## Nit
None.

## Totals

Critical 0 · Important 0 · Minor 5 · Nit 0.
