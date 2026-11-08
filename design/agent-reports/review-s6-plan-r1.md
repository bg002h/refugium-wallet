**⚠ r1: 0C/6I/7M/2N**
# review-s6-plan-r1 (Opus, medium)

PR rw#78, worktree /scratch/cache/w14s2-s6-plan, head f3e996a. Whole plan + coverage + checker + gate reviewed.

## Findings (appended as found)

### I-1 [pre-existing, plan author a4f0ee2] The green gate's twins check fails on a correct G1 row
- Where: scripts/plan-w14s2-s6-gate.sh:137-140 and PLAN_w14s2_s6.md:128-131 and :464-465 ("zero hits in create_menu.rs").
- Failure: the twins check greps `Plate plan\|What each kit gets` over all of `crates/refugium-view/tests/create_menu.rs`.
  But G1's own row `s6_page_title_intro` lives in that file and its legs (PLAN:281-286) require the Preset entry's
  `page_title(5)` to be "What each kit gets" and the Preset rail title 5 "Plate plan". Written the natural way
  (string literals), a correct build gives 2 twins hits and `green` reports FAIL; the implementer must then decide
  how to dodge the gate (constants, string splitting) or STOP. Proven: on a copy of create_menu.rs with an
  `s6_page_title_intro` holding those two asserts appended, the gate's grep counts 5 hits (3 old + 2 legitimate).
- Fix text (gate line 138, replace the `if grep ... ; then` line with these two lines):
  `awk 'FNR==1{f=""} /^(async )?fn /{f=$0} /Plate plan|What each kit gets/ && f !~ /^fn s6_page_title_intro\(/ {print FILENAME ":" FNR ": " $0}' crates/refugium-view/tests/create_menu.rs crates/mr-gui/tests/create_menu_behaviour.rs > "$out/twins.txt"`
  `if [ -s "$out/twins.txt" ]; then`
  and in the plan (line 130-131 and 464-465) add after "zero hits": "outside `s6_page_title_intro` (its Preset legs
  name the Preset's titles)". Run: on today's tree the awk lists the 5 current hits (create_menu.rs:171, :192, :4259;
  create_menu_behaviour.rs:985, :986); with the appended row it still lists those 5 and not the row's 2.

### I-2 [pre-existing, plan author a4f0ee2] `green` never runs the SPEC_ui checks, so the G8 S5-pointer STOP cannot fire
- Where: scripts/plan-w14s2-s6-gate.sh:163 (`green) part_static --want-post-edits; part_build; part_run ;;`),
  against PLAN_w14s2_s6.md:17-18 ("the `green` mode fails if S5's pointer is absent from SPEC_ui ... then the build
  STOPs"), :54 and :466-468 ("the checker with `--want-post-edits --want-green-docs`").
- Failure: `part_static` passes only `--want-post-edits` to the checker; section 7 (S5 pointer before S6's, the
  two-kit bullet directly under the old one, section 10.3's five kinds and "text files") runs only with
  `--want-green-docs`, which no mode passes. A G8 that puts the S6 pointer where S5's is absent, or skips both 10.3
  edits, gets `green` RESULT 0. The plan's one base-assumption guard is a gate that cannot fail. Proven: on today's
  tree the checker with `--want-post-edits` prints no SPEC_ui line; with both flags it prints the 4 SPEC_ui FAILs.
- Fix text (gate line 163): `  green) part_static --want-post-edits --want-green-docs; part_build; part_run ;;`
  (T1's test reads `${1:-}`, still `--want-post-edits`). Run on a git-archive copy with part_build/part_run stubbed:
  `green` now prints `FAIL SPEC_ui lacks the S6 pointer (S6-12 item 2)` and the three other section-7 lines.

### I-3 [fold c3b395e, Sonnet judgement fold; root in a4f0ee2] S0 has no check that fails on a missing edit; spec_eff hides E7-E9 until G8
- Where: PLAN_w14s2_s6.md:73 (S0 row: "gate part 'spec edits'", no printed command) and :426; check.py:91-97
  (spec_eff) with section 6 accepting the old text unless `--want-post-edits`; gate modes: only `green` passes it.
- Failure: after S0 the implementer has only `static` to run (build/red do not run the checker). `static` passes
  with any of E1-E9 or F1 or T1 missing: E1-E6 because section 6 accepts the old text, E7-E9 doubly because spec_eff
  re-inserts them in memory, so even the coverage and S6-11 checks look post-S0. The miss surfaces only at G8's
  `green`, after seven groups built on the wrong spec (G2's RED/GREEN cite S6-E10 and the E9 row). Proven: an S0 copy
  with E8 and E9 not applied: the checker with no flag gives `0 failure(s)` rc 0; with `--want-post-edits` rc 1,
  `FAIL spec edit E8` / `E9`. The r2-m1 fold itself is otherwise sound: an E7 inserted at a wrong place leaves the
  anchor, so spec_eff inserts a second copy and the E7 coverage quote counts 2 (fails); a mistyped E7 breaks the
  anchor and section 6 fails (old=False new=False).
- Fix text: gate, before line 163 add `  s0) part_static --want-post-edits ;;` and in the usage line (164) and header
  (line 4-9) name `s0` ("s0  parts 1 to 3 with the post-S0 checks: E1-E9, F1, T1"); plan line 73 Rows-built cell:
  "gate `s0` mode: `RESULT: 0 failure(s)` (before S0 it fails on E1 to E9, F1 and T1)". Ran in a detached scratch
  worktree (/scratch/cache/rv-s6r1-scratch) with E1-E7 + F1 applied and E8, E9, T1 not: `s0` gives
  `FAIL spec edit E8`, `FAIL spec edit E9`, `FAIL spec gate (T1): left 15 temp entries`, exit 1.

### I-4 [pre-existing, a4f0ee2] G0's "Bob's mode set back to the default" lets the Heir-half plant pass
- Where: PLAN_w14s2_s6.md:268-274 (G0), against spec S6-11 "an Heir row untouched sends `heir-card <token>=sealed`".
- Failure: m15d() (S5's, build-w14s2-s5 create_menu.rs:3581) calls `m.set_person_heir_card(b, HeirCard::Executor(Some(c)))`.
  "Set back to the default" read literally is `m.set_person_heir_card(b, HeirCard::Sealed)`; `People::set_heir_card`
  (people.rs:168-176) overwrites the field, so the plan's own Heir-half plant (people.rs:70 `heir_card:
  HeirCard::Open`) is overridden and the row still passes: the implementer cannot show the half failing and must
  choose another fixture (or STOP). The row then pins nothing about the default.
- Fix text (replace "(F-M01 with Bob's mode set back to the default: the panel holds" by): "(F-M01 built without
  m15d's `set_person_heir_card` call, so Bob's Heir mode is never touched; never set it to `HeirCard::Sealed`
  explicitly, which hides the people.rs:70 plant: the panel holds".

### I-5 [pre-existing, a4f0ee2; G2 text partly c3b395e] Four named mutants no row leg can catch (the GREEN plant step cannot be met)
- Where: PLAN_w14s2_s6.md:123-125 (each mutant planted at GREEN must make its row fail) with
  G3 :328-331, G4 :340, G2 :303-305.
- Failures (each plant leaves its row green, so the implementer STOPs or invents a leg):
  1. G3 "letters read from the live model at draw time" and leg (c): every letter change clears the card
     (`set_seed_letter` -> `changed(false)` -> `clear_card()`, build-w14s2-s5 mod.rs:1744-1749, 706, 750-755), so
     `step5()` is None and no kept card exists whose line could differ. Equivalent mutant; leg (c) is vacuous
     ("which clears the card, or not" leaves the case undecided).
  2. G3 "the line on every kit that lists both letters": only the Creator's kit lists her seed plates (S6-M01 out:
     `ms1 plates: seed B, seed F` on `kit creator` only; W65: every seed has a holder), so no fixture has a second kit
     listing both. Equivalent.
  3. G4 "the line before the 'Create ends here' note": `Step5` holds `end_note` and `closing_line` as separate fields
     and "Saved to" comes from the model; a view row cannot see drawing order. Only G7 leg (a) can.
  4. G2 "has more than one kit counted per row": in F-M01 and F-M09 each row's role count equals its header count
     (Bob 2/2, Carol 2/2 in F-M09, 1/1 elsewhere), so the plant gives the same titles.
- Fix text: G3: delete leg (c) and the mutants "letters read from the live model at draw time" and "the line on
  every kit that lists both letters", and add "(Equivalent in Build my own, not planted: a letter change clears the
  card, mod.rs `set_seed_letter`; only the Creator's kit lists her seed plates.)"; G4: delete "the line before the
  'Create ends here' note" and add to G7's Mutants "the closing line drawn above the 'Create ends here' note"
  (leg (a) catches it); G2: delete the mutant "'has more than one kit' counted per row ... headers)".

### I-6 [pre-existing, a4f0ee2] G7's stated RED reason is false after G1's GREEN
- Where: PLAN_w14s2_s6.md:216-218 ("The G7 row fails at its first lookup of an element that is not drawn (the page
  title "Backup kits" is not found ...)"), with :121-122 ("seen to fail only for the reason its entry gives").
- Failure: mr-gui draws the step title from the model (create_round.rs:1602 `b.set_page_title(m.page_title(n)...)`),
  and G1's GREEN makes `page_title(6)` "Backup kits". At G7's RED (after G1-G6 GREEN) the title IS found; the row
  fails later, at a G7 element, i.e. not for the reason given. The implementer must decide whether that RED counts.
- Fix text (replace the parenthesis at :217-218): "(the title "Backup kits" is drawn since G1's GREEN, so the row
  asserts it first and then looks up the first card's "Save this kit's notes" button, which is not found: the
  helper panics naming that label)".

## Checked and sound (no finding)
- Static gate re-run at f3e996a: RESULT 0 failure(s) (9 rows, 4 CHANGE, 48 units, 81 coverage lines, 8 red proofs).
- r2-m1 transcription: E7-E9 old/new texts in check.py equal the architect's text; applied in a scratch worktree
  (E1-E9 + F1), the checker with `--want-post-edits` gives 0 failures, and `scripts/s6-spec-gate.sh` on the post-S0
  spec gives "cites 15, texts 8, W 10, mr rows 9, mr subcommands 4, failures 0" (plan line 20's numbers) and its
  self-test passes. spec_eff cannot hide a misplaced or mistyped E7 (second copy -> quote count 2; broken anchor ->
  section 6 old=False new=False); it hides only an absent E7-E9 before `--want-post-edits` (I-3).
- S5 dependency: S5's m15d() (build-w14s2-s5 create_menu.rs:3581) matches the plan's line 33-34 description; S5's
  owed pointer text ("Step 4 ... design/SPEC_w14s2_s5_seeds.md.") is what check.py section 7 looks for, and SPEC_ui
  on main has 0 hits for it today, so the section-7 check (once run, I-2) would STOP correctly.
- E3: `git show 8b0d8d16:design/SPEC_w14s2_s4_create.md | sed -n 725p` prints the `**Step 6's kit cards**` line.
- Existing tests touched: "Plate plan"/"What each kit gets" hits outside the CHANGE list are Preset tests
  (round_screens.rs walk1_n1/w38/create_action_bar_on_screen use the Preset `minted_example`); no test builds
  KitCard/Step5 literally; KitContext literals (create_menu.rs:4871, create_round.rs:4677) are untouched by the
  plan's names.

## Minor / Nit
- M-1 [fold c3b395e] PLAN:310 "the two-kit leg" is not in the E9 row (Carol's Heir kit is "(when she has one)"): name the leg, fed lines with `kit helper1 (heir):` reading and the helper kit at `@0, @7`, as in the architect's test (`git -C /scratch/cache/w14s2-s6-r2m1-scratch diff`), or the third mutant survives.
- M-2 [pre-existing] G7 names the mutant "the K3 line drawn on every card" but no G7 leg says the line is found once, inside Alice's card; add that leg.
- M-3 [pre-existing] G6 leg (e) compares the file to `kit_save_text` (same code path), so a missing last line break in `kit_save_text` survives; compare to the card's notes each followed by `\n` (spec row's wording).
- M-4 [pre-existing] No row pins that a Preset kit card gets no "Save this kit's notes" (S6-13 STOP-1; KitCardView is shared); add a G7 leg on the Preset `minted_example`.
- M-5 [pre-existing] check.py section 7 checks the S6 pointer only comes after any "design/SPEC_w14s2_s5_seeds.md." text, not "directly under" S5's pointer (PLAN:387).
- M-6 [pre-existing] kits::read is shared with the Preset (E7's demotion reaches it), the architect ran only refugium-view, and no GREEN before G8 runs mr-gui `round_screens` (Preset "Eve's kit" no-card line, :8252-8260); G2's GREEN should also run `cargo nextest run --locked -p mr-gui --test round_screens -j 8` so the "unlisted test fails at a GREEN" STOP fires at G2, not G8.
- M-7 [fold c3b395e] PLAN:437 gives only "Status: closed (GREEN <id>)"; the architect's exact closure line for `s6-spec-r2-m1` (architect-s6-plan-r2m1.md, "FOLLOWUP closure") is not transcribed.
- N-1 [pre-existing] G8 "the cite re-points" (PLAN:388) names no cite.
- N-2 [pre-existing] E3's check is not printed: `git show 8b0d8d16:design/SPEC_w14s2_s4_create.md | sed -n 725p` (ran: prints the anchor line).

Fold provenance: I-3, M-1, M-7 come from the r2-m1 fold c3b395e (Sonnet, judgement fold; effort not recorded in
the fold report); I-5 item 4 sits in G2 text the plan author wrote; the rest are pre-existing from a4f0ee2.
Scratch left for the coordinator to remove: worktree /scratch/cache/rv-s6r1-scratch (detached at f3e996a, S0 edits
and an `s0` gate mode applied, uncommitted) and target dir /scratch/cache/rv-s6r1-target.

C / I / M / N: 0 / 6 / 7 / 2
