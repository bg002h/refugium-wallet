**⚠** r2: 0C/1I/1M/0N

# Review r2: W14S2 S6 spec, rw spec/w14s2-s6 @ 1b12cf04 (fold of r1 I-1..I-5; Opus architect, script-applied)

r1 I-1 (gate message wording), I-3 (whole-file "Saved to" lines unchanged, `saved_to()` exists at create/mod.rs:3585), I-4 (product ruling applied: "Saved to" above notes, reason as accessible description, bar shows reason), I-5 (s6_sealing_follows_heir written GREEN; both plants exist: menu/people.rs:70 `HeirCard::Sealed`, kits.rs:289 `sealed`) read correct. I-2's row S6-M09 matches r1's text and passes the gate (controller). One new defect from I-2's fold.

## Important

### I-1 [fold 1b12cf04] The new two-kit no-card line has no home: SPEC_ui §8.3 and the pinned `NO_CARD_LINE` still say "...'s kit.", and no erratum or build-impact line tells the builder how to make the second form
- Location: §S6-3 new paragraph (SPEC_w14s2_s6_kits.md L132-137); §S6-10 (S6-E1..E6) and §S6-12 (items 1-6) do not mention it.
- Failure: `NO_CARD_LINE` is `"The card and this heir's key plates are in <the Executor row's title>'s kit."` (crates/refugium-view/src/create/texts.rs:618-619) and is in the list of constants pinned against SPEC_ui §8.3 (texts.rs:702, checked by tests/wizard_texts.rs / create_round.rs:2441 against design/SPEC_ui_refugium_wallet.md). kits.rs:296-304 fills it with the Executor row's title. The fold wants "...'s kit (Executor)." for a two-kit Executor. The ending "kit." sits inside the constant, so the builder must choose: (a) a second constant (then it is unpinned or SPEC_ui must gain it), (b) change the constant (the pin against SPEC_ui §8.3 breaks, or SPEC_ui is edited, which §S6-12 item 2 does not list), (c) strip "." and append " (Executor).". S6-10 lists every other S6 departure from SPEC_ui text as an erratum (E1..E6); this one is missing. The "(Executor)" suffix is also new wording outside S6-W / PROVISIONAL (r1 asked for the coordinator to decide that; the fold did not say).
- Fix (exact): add to §S6-10 "- **S6-E7 (walk K2).** SPEC_ui §8.3's no-card line \"The card and this heir's key plates are in <the Executor row's title>'s kit.\": on Build my own, when the Executor has more than one kit it reads \"...in <the Executor row's title>'s kit (Executor).\" (§S6-3). Why: Brian \"A\" (K2: a two-kit person's cards are titled with the role, so the pointer must name one)." Add to §S6-12: "7. (`owed-to-build`) SPEC_ui §8.3 gets the two-kit form of the no-card line under the existing one, and texts.rs gets a second constant `NO_CARD_LINE_EXECUTOR_KIT` pinned to it in the §8.3 list (texts.rs:702)." Add "The two-kit no-card line is PROVISIONAL (WORDING_REVIEW S6-W3)." to §S6-3 (S6-W3 is also what M-4 of r1 notes is undefined; so say "PROVISIONAL (new wording; FOLLOWUPS `s6-wording-review`)").

## Minor

- M-1 [fold 1b12cf04] §S6-3 new paragraph: if the Executor's own kit is a plain "Kit" card (kits.rs:262 `plain()` when its lines do not read), the count rule still says "more than one kit" so the line would read "(Executor)" while that card is titled "Kit". Say "and that kit is not plain" or "otherwise it is today's line" for that case.

## Checks run with no finding
- S6-M09 setup vs kits.rs: Bob's card gets `executor` from the `card: none (... with executor heir2)` line (kits.rs:293-296); Carol has kits `heir2 (heir)` and `heir2 (helper)` so titles "(Heir)"/"(Executor)" follow S6-3; the s6_two_kit_titles M01 case ("Carol's kit.") stays correct (helper1 one kit).
- I-3 text: step 6's last line is "Saved to <path>." (§S6-1 item 7; §S6-7 closing line sits before it), consistent.
- I-4 text: no leftover "same reason" phrase contradicts; reason lines (§S6-6 L205-209 whole-file) unchanged.

C / I / M / N: 0 / 1 / 1 / 0
