architect s6-plan-r2m1: 1 answered; 0 prior rulings changed

## Q: the Executor's own kit reads as a plain card (FOLLOWUPS `s6-spec-r2-m1`, FOLLOWUPS.md:2879)
**Answer.** Nothing is refused and nothing new is printed. A kit whose `card: none (…)` line names a token
with no `kit <token> (helper):` kit that reads so becomes a plain "Kit" card too. It holds mr's lines verbatim
as one block, with no tiles, no no-card line and no role line. Its per-kit Save button stays (§S6-6's plain-card
form). The Executor's plain card is unchanged and "Plates to engrave" is hidden, as today when any card is plain.
Step 6's flow, its exit and the step's gates are unchanged. The holder pairs the two cards by mr's own text:
`card: none (the card and the mk1 plates are with executor helper1)` on one, `kit helper1 (helper):` on the other.
**Why.** Today (kits.rs:262-358), the heir card reads whenever the Executor's *row title* exists (kits.rs:298-306).
It then prints "…in Carol's kit." or, after G2, "…in Carol's kit (Executor).", but no card on the page has that
title: the pointer names a card that is not there. That is a wrong result. The fallback for "a line we cannot
resolve" is already a plain card (SPEC_ui:5084-5086, and kits.rs:302 when the executor token is no row's), so
this extends an existing rule and adds no text. That is the smallest spec change, with no new wording for
WORDING_REVIEW. Rejected: keeping today's line (dangling pointer); new wording that names the token (new
PROVISIONAL text, more review); a refusal (the plates and mr's lines are correct, so a refusal would only add
holder steps). Not Brian's: a fallback inside an existing ruled mechanism.
**Ran it** (scratch worktree /scratch/cache/w14s2-s6-r2m1-scratch, detached at c2cd0c6, left for the builder):
the test below on unmodified code gives `1 test run: 0 passed, 1 failed, 71 skipped`, panicking with `Bob's card
reads: Some("The card and this heir's key plates are in Carol's kit.")` (its control leg passed first). With a
scratch fix in `kits::read` (after `cards` is collected, it demotes any card whose `card: none` executor token has
no non-plain card with notes[0] == `kit <t> (helper):`, +34 lines), the result is `1 test run: 1 passed`. The
whole refugium-view suite gives `461 tests run: 461 passed`. Test body: the scratch create_menu.rs tail,
`git -C /scratch/cache/w14s2-s6-r2m1-scratch diff`.

## Spec erratum (applied by the plan's S0; spec stays closed otherwise)
- **E7, §S6-3**: after spec line 138 `and this heir's key plates are in Carol's kit (Executor)."`, insert a blank
  line and then this paragraph (4 lines, wrapped exactly so):
  `A kit whose \`card: none (…)\` line names a token with no \`kit <token> (helper):\` kit that`
  `reads so is a plain "Kit" card too (FOLLOWUPS \`s6-spec-r2-m1\`): no line then names a card`
  `the page does not show. Nothing is refused; mr's lines on both plain cards name the token,`
  `and either card's Save writes its block (§S6-6).`
- **E8, §S6-10**: after the `- **S6-E9 (walk K5).**` bullet, add:
  `- **S6-E10 (s6-spec-r2-m1).** SPEC_ui §8.3's "A kit whose lines do not read so (the header's token is no row's, or it lacks an \`ms1 plates:\` or \`mk1 plates:\` line of these forms)": a kit whose \`card: none (…)\` line names a token with no \`kit <token> (helper):\` kit that reads so does not read so either (§S6-3). Why: its no-card line would name "<title>'s kit" while that card is titled "Kit".`
  (No SPEC_ui edit is owed and S6-12 is unchanged, following the S6-E2 precedent; the erratum is the record.)
- **E9, §S6-11**: after the `| s6_two_kit_titles |` row, add:
  `| s6_executor_kit_plain | §S6-3: with \`kit helper1 (helper):\` reading (\`mk1 plates: seats @0, @1\`) Bob's Heir card reads, no-card line "The card and this heir's key plates are in Carol's kit."; with it naming seat @7 (no such seat), Carol's Executor card and Bob's Heir card are plain "Kit" cards, Bob's with no tiles, no no-card line and notes starting \`kit cosigner1 (heir):\` then its \`card: none (…)\` line; Alice's card and Carol's Heir card (when she has one) still read; no total; with no \`(helper)\` kit at all Bob's card is plain |`

## Plan edits (PLAN_w14s2_s6.md; then re-run scripts/plan-w14s2-s6-gate.sh: a fold re-earns the gate)
1. Delete the STOP bullet at lines 56-57 ("The Executor's own kit reads as a plain card …").
2. Line 75: "E1 to E6" -> "E1 to E9". Line 90: "all six are exact" -> "all nine are exact". Add S0 table rows
   `| E7 | s6-spec-r2-m1 | S6-3 | the paragraph of E7 above |`, `| E8 | s6-spec-r2-m1 | S6-10 | erratum S6-E10 |`, and
   `| E9 | s6-spec-r2-m1 | S6-11 | row s6_executor_kit_plain |`. The checker's `EDITS` gains E7/E8/E9: old = the
   anchor line(s), new = the anchor plus the inserted text. Its `range(1, 10)` for errata -> `range(1, 11)`.
3. Line 78 (G2 row): "1 view row, 1 CHANGE+" -> "2 view rows, 1 CHANGE+". In G2, after the `s6_two_kit_titles`
   bullet, add a bullet: "`s6_executor_kit_plain`. As S6-11. `kits::read` demotes a kit whose `card: none`
   executor token has no reading `(helper)` kit to a plain card (KIT_PLAIN_TITLE, its notes, no tiles). Mutants:
   demote on any plain card (Alice's card fails); check only a plain `(helper)` card, not an absent one (the last
   leg fails); match the token on any role, not `(helper)` (Carol's Heir kit reads, so the two-kit leg fails).
   Printed RED command: `cargo nextest run --locked -p refugium-view --test create_menu -E
   'test(=s6_executor_kit_plain)' -j 8` gives `1 test run: 0 passed, 1 failed` (panic `Bob's card reads: …`)."
4. After line 403 (`ERRATUM S6-E9 …`): `ERRATUM S6-E10 G2 a no-card line naming an unreadable Executor kit: that kit is plain too`.
5. Line 186 -> `DISP s6-spec-r2-m1 closed GREEN G2 (ruled by S0 E7 to E9; architect-s6-plan-r2m1.md)`.
6. The closure table after line 424 gains `| \`s6-spec-r2-m1\` | GREEN G2 (ruled by S0 E7 to E9) |`.
7. coverage.tsv, after line 30, one line (tab-separated, quoting post-S0 spec line 140):
   `line names a token with no \`kit <token> (helper):\` kit that<TAB>S6-3<TAB>s6_executor_kit_plain`

## FOLLOWUP closure (GREEN G2 sets it on FOLLOWUPS.md:2883)
`- Status: closed (GREEN G2): ruled by design/agent-reports/architect-s6-plan-r2m1.md; the kit is plain too (§S6-3, S6-E10)`

## Open for the coordinator (not product)
- The scratch worktree /scratch/cache/w14s2-s6-r2m1-scratch is mine (detached, uncommitted). Removing it is
  yours or Brian's.

Essential files: crates/refugium-view/src/create/kits.rs:196-358; design/SPEC_w14s2_s6_kits.md:106-140,480-531;
design/SPEC_ui_refugium_wallet.md:5084-5093; design/PLAN_w14s2_s6.md:50-60,75-100,180-201,286-312,400-426;
scripts/plan-w14s2-s6-check.py:195-243.

Counts: 0 Critical, 0 Important, 0 NEEDS BRIAN, 1 answered, 0 prior rulings changed.
