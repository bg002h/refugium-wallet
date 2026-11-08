**⚠ r2: 0C/1I/2M/0N**
# review-s6-plan-r2 (Sonnet, medium)

Scope: 4232457 + 5c29cf9 on rw#78 (head 5c29cf9). All scratch copies and builds removed.

## Mandatory checks (run)
- static on the plan tree: rc 0, `RESULT: 0 failure(s)`.
- s0 on the unedited tree: rc 1; fails E1-E9, F1 (`s6-no-card-line-executor-kit`), T1 (15 temp entries); `RESULT: 2 failure(s)`.
- s0 on a clone with E1-E9 (from the checker's EDITS), F1 and a T1 trap applied: rc 0, `RESULT: 0 failure(s)`.
  Same copy with only E8 missing: rc 1, `FAIL spec edit E8: old=True new=False`. Same copy with T1 reverted: rc 1, `FAIL spec gate (T1): left 15 temp entries`. s0 fails when it should and passes on full S0.
- I-2: the checker with `--want-post-edits --want-green-docs` prints the 4 SPEC_ui FAILs (pointer, bullet, five kinds, "text files"); the `green` case passes both flags through `part_static`. I did not run build/run parts (full CI); reached the SPEC_ui check directly.
- I-1: awk on the tree lists the 5 hits (create_menu.rs:171,:192,:4259; create_menu_behaviour.rs:985,:986); with an `s6_page_title_intro` row holding both strings appended, still 5; a hit in another fn is still counted.
- I-4: on a clone of the S5 build head 62e62d0, a probe built as m15d() minus the `set_person_heir_card` call, minted with RealApi, gives cards "Alice's kit / Bob's kit (co-signer) / Bob's kit (heir, sealed=true, notes start `kit cosigner1 (heir):`) / Carol's kit" and the bag text: PASS. With people.rs:70 `HeirCard::Sealed` -> `Open`: the probe FAILS (Bob's Heir card sealed=false). So the folded G0 fixture lets the Heir plant fail, as intended.
- I-5: G3 leg (c)/equivalent mutants dropped with a reason; `set_seed_letter` -> `changed(false)` -> `clear_card()` confirmed (mod.rs:1744, 686-710, 751). Remaining G3 mutants (line whenever emergency key; E/M swapped) are killed by legs (a)/(b) and F-M08. G4's remaining mutant killed by the Preset leg. G7 now owns the ordering mutant via leg (a) ("under Create ends here, above Saved to"). G2 per-row mutant dropped; the others remain killable by legs (a)/(b).
- I-6: mr-gui `click` panics `no element {nth} labelled {label:?}` (create_menu_behaviour.rs:184-187), so the named panic is real.
- Fold deviation (nine `DISP s6-plan-r1-* parked`): accepted. Checker requires them; static is green.

## Findings

### I-1 [4232457 text, root in r1's fix text; Sonnet judgement fold] G7's RED reason names a first step no leg of the row states
- Where: PLAN_w14s2_s6.md:225-229 (RED reason: "the row asserts [the title] first and then looks up the first card's 'Save this kit's notes' button") against the G7 entry :381-388, whose legs (a)-(e) never mention the title assertion or that lookup.
- Failure: an implementer writes the legs in order. The first missing element is leg (a)'s closing line ("the screen does not show ..."), or (b)'s "Saved. Save again…" label, not the per-kit button. The protocol (:122-123) says a row counts as seen to fail only for the reason its entry gives, so the implementer must decide whether the RED counts or add a step: an undecided point.
- Fix text (G7 entry, insert after "Plan legs (each a sentence S6-6/S6-7/S6-2 decides):" and before "(a)"): "Order inside the row: first assert the title "Backup kits" is shown, then find (do not press) the first card's "Save this kit's notes" button by its accessible label, then legs (a) to (e). (The RED fails at that find.)" Not run (prose); the label helper `click` is the one verified above.

### M-1 [4232457] Gates "Modes" list does not name `s0`; the fold record says it does
- Where: PLAN_w14s2_s6.md:456-458 ("Modes: `static` ..., `build` ..., `red <group>` ..., `green` (everything)"). The commit message and fold-s6-plan-r1.md say the Gates modes list was updated; only the S0 row (:73), the gate header and usage were.
- Fails closed (the S0 row names the mode and the gate prints usage). Fix: after "`static` (parts 1 to 3), " insert "`s0` (parts 1 to 3 with the post-S0 checks E1 to E9, F1, T1: S0's gate), ".

### M-2 [4232457] G0 "F-M01 built without m15d's call" contradicts the plan's own definition of F-M01
- Where: :280-281 against :140 ("F-M01 is `m15d()` (S5's) minted"). Only way to build it is a local copy of m15d()'s body minus the one line (m15d is shared; I did exactly that and it works). The row should say so. Fails closed (the row fails to build or the plant passes visibly).
- Fix: replace "F-M01 built without m15d's `set_person_heir_card` call" by "F-M01 built from a local copy of `m15d()`'s body without its `set_person_heir_card` call".

Fold accounting: 3 findings, all from 4232457 text (Sonnet judgement fold, medium) or its inheritance of r1's fix text; 0 from 5c29cf9; 0 from older text. I-1..I-6 of r1: I-1, I-2, I-3, I-4, I-5 resolved; I-3's Gates list and I-6's order step are the two gaps above.

0C / 1I / 2M / 0N
