architect s6-wholediff-i1: 3 answered; 0 prior rulings changed

# Architect: S6 whole-diff s1 I-1, M-1, M-2 (rw#88, kits step)

Target /scratch/cache/build-w14s2-s6 at c4cc7a5 ("report: whole-diff-s6-s1"); I edited only this report.
Scratch work is in /scratch/cache/whole-diff-s6/arch/: `tree` has the fold applied, `redtree` is unmodified
plus the new test, and the logs sit next to them. The fold is in two patches, both checked with
`git apply --check` against c4cc7a5: `fold-docs.patch` (spec, plan, coverage TSV, plan checker) and
`fold-code.patch` (kits.rs, mod.rs, the test). Labels for Brian: I-1 and M-2 are FYI, settled by the
architect. M-1 is FYI, routed to s6-wording-review. Nothing needs his ruling.

## Q1 (I-1). Ruling: option (a), scoped to Build my own. On that entry, mr's extra-plate lines belong to the Creator's kit.

Why. mr mints extra plates only when the Creator's kit lists every seat's seed
(mr-codec 93643997 `kits.rs` L2044-2075, `every`). Each one is stored "with the creator's copy of seed <M>'s
ms1 plate" (L1699). The other places it can name, its own place (L1709) or the extras' place (L1712, a
`--root` run only), are also the creator's. mr's own Creator kit notes refer to the extra plates ("give the
extra plate of every seat its seed fills to `--keys`", "seed B: @0's with F": L3198-3216). The only thing
missing from those notes is the commands. So the lines belong to the Creator's kit. SPEC_ui's plate-plan
row already says "extra mk1 plates … appear attached to the ms1 plate the library names"
(SPEC_ui_refugium_wallet.md L4204). With (a), S6-T8's "The kit notes name the exact commands" becomes
true, and the walk-ruled closing line keeps Brian's words.

Option (b) loses on two counts. It changes ruled words. It also leaves the per-kit file, which is the
offline workflow the closing line describes, without an engrave command or check for 2 of the 5 plates.
That costs the holder steps (minimize-user-work).

The three line prefixes are exactly mr's extra-plate prints. A grep of mr-codec 93643997 finds
`extra plate, set …` (L1666, L1683), `extra mk1 plate for seat …` (L1699, L1709, L1712),
`for seed {l}: run \`mr verify …` (L2356) and `extra plate for seat {}: {cmd}` (kitrun.rs L626), and no other
line that starts with these prefixes. The Creator has exactly one kit (a second role for the Creator is
refused at S4-M14, and S4-3 already prevents it). The scope is Build my own only, because S6-0 freezes the
preset entry and the preset has no per-kit Save and no closing line, so it makes no false claim.
Fold needed: yes (spec, plan and code).

**Spec edits** (design/SPEC_w14s2_s6_kits.md; each old text occurs exactly once, checked by
`spec_edits.py`'s asserts):
1. S6-1 item 4, old `   plate lines" (items 3 to 5, unchanged).` becomes
   `   plate lines" (items 3 to 5, unchanged but for §S6-6's extra-plate lines, which move to the`
   `   Creator's kit card).`
2. S6-6. After old `notes"); its file name comes from its header line the same way, and it writes its block.`
   add a blank line and then this new paragraph:
   `**Extra plates go with the Creator's kit (S6-E11).** When mr mints extra plates (the Creator's kit lists
   every seed; row S6-M10), it stores each with the creator's copy of another seed. On Build my own, a plate
   line that belongs to no kit by §8.3's "Reading a kit" and begins \`extra plate\` (the label \`extra plate,
   set …\` and the engrave command \`extra plate for seat @<j>: …\`), \`extra mk1 plate for seat \` (where to
   store it) or \`for seed \` (its \`mr verify\` check) belongs to the kit whose header is \`kit <token>
   (creator):\`, in mr's order among that kit's later lines. So the Creator's kit card shows these lines, its
   Save writes them, and "Show mr's other plate lines" does not hold them. The card's "<n> plates" and count
   line are unchanged (mr's kit line is \`mk1 plates: none\`; "Plates to engrave" counts the extra plates, as
   today).`
3. S6-9. After the S6-M09 block (old ``out mk1 plates: seats @0, @1, @2`` followed by the closing fence),
   add mr-row `S6-M10 a Creator who holds every seed: …` with: seats `bacon flag`,
   role `creator=creator:B,F`, the template `wsh(or_i(pk(@0),and_v(v:pkh(@1),older(61215))))`, exit 0, `out` for
   the header, the ms1 line and `0 kit mk1 plates + 2 extra plates`, and `out~` for each of the 8 line forms
   (the full block is in fold-docs.patch).
4. S6-10 erratum. After old `is a FOLLOWUPS line (§S6-12 item 4).` add a blank line and then:
   `- **S6-E11 (whole-diff s1 I-1).** SPEC_ui §8.3's item 5, "While some plate line belongs to no kit card,
   "Show mr's other plate lines"" (at rw:design/SPEC_ui_refugium_wallet.md@8b0d8d16:L5102 "While some plate
   line belongs to no kit card"): on Build my own, mr's extra-plate lines belong to the Creator's kit card
   (§S6-6), so that disclosure no longer holds them. Why: S6-T8 says "The kit notes name the exact commands",
   and on a set where mr mints extra plates the Creator's saved kit notes held no command to engrave or check
   them (architect-s6-wholediff-i1.md).`
   It goes after the staging paragraph, not straight after E10, because the checker's S0 edit E8 pins
   E10 followed by "\n\nThe staging file". Putting it straight after E10 failed that check.
5. S6-11 new-tests table. After the `| s6_kit_save_writes_notes |` row, add the row
   `s6_creator_only_kit_save_holds_extra_plates` (its Asserts cell is in fold-docs.patch, written with
   double-backtick code spans).

No SPEC_ui edit is needed: S6 is the Build-my-own delta, and S6-E11 is the erratum against §8.3.

**Plan and gate edits** (fold-docs.patch). In PLAN_w14s2_s6.md:
- add the row index line ``| `s6_creator_only_kit_save_holds_extra_plates` | view | G6 |``;
- change `FILTER G6 …` to `FILTER G6 view create_menu s6_kit_save_writes_notes s6_creator_only_kit_save_holds_extra_plates`;
- change "There are 7 view rows" to "There are 8 view rows";
- add `ERRATUM S6-E11 G6 …`;
- extend the line that ends "9 mr rows, 4 subcommands, 0 failures" with "; after the I-1 fold: 16 cites, 10 mr rows";
- add a G6 bullet for the new row, with its legs, mutants and printed RED command.

The new row joins G6, not a new group, because the gate's `green` loop runs only G0 to G7
(plan-w14s2-s6-gate.sh L137). A G9 FILTER would never run, so that gate could not fail.

In PLAN_w14s2_s6-coverage.tsv, add 2 lines: the S6-6 paragraph maps to the row and `GATE:S6-M10`, and
"unchanged but for §S6-6's extra-plate lines" maps to the row. In scripts/plan-w14s2-s6-check.py:
`len(new) != 9` becomes `!= 10` (both the test and its message), and the errata range becomes
`range(1, 12)` (docstring E1..E11).

Commits are `RED I1: …` (the test only) and `GREEN I1: …` (the code), after a docs commit for the spec,
plan and gate edits.

**RED row as printed** (run from the worktree root; I ran it in `arch/redtree`, which is c4cc7a5 plus the
test; log in red3.txt):

    cargo nextest run --locked -p refugium-view --test create_menu -E 'test(=s6_creator_only_kit_save_holds_extra_plates)' -j 8

Expected (observed): `Alice's kit notes lack "extra plate, set " (in mr's order)` and
`1 test run: 0 passed, 1 failed`.

The reviewer's row is reused under the same name and made stricter. It now checks all 8 lines in mr's
order (the reviewer's version had 4), checks that the file equals the card's notes, checks that no
`other_lines` line has the prefixes while `0 kit mk1 plates + 2 extra plates` stays there, and adds a
preset leg (`kits::read` keeps the lines in `other_lines`).

**Code change** (crates/refugium-view; GREEN):
- `src/create/kits.rs`: add a private `fn extra_line(line) -> bool`, true when the line starts with
  `"extra plate"`, `"extra mk1 plate for seat "` or `"for seed "`.
- Rename the body of `pub fn read` to a private `fn read_with(plate_lines, ctx, extras_to_creator: bool)`.
  `read` becomes `read_with(.., false)`. Add `pub fn read_owning_extras(plate_lines, ctx)` as
  `read_with(.., true)`.
- In `read_with`'s loop over `rest`, add `let creator = kits.iter().position(|(_, r)| *r == "creator");`.
  When `own` is empty and `extras_to_creator && extra_line(line)` and `creator` is `Some(c)`, push the line
  to `later[c]`. Otherwise push it to `other_lines`, as today.
- `src/create/mod.rs` `step5()`: call `kits::read_owning_extras` when `self.entry == Entry::BuildMyOwn`,
  else `kits::read`.

KitContext is unchanged on purpose: a new field would break 6 existing test literals, which would make
them CHANGE rows. `kit_save_text`, the count line, the total and the whole-file Save are untouched.

**Machine checks on `arch/tree`.**
- RED on c4cc7a5 fails as quoted above. GREEN: 1 passed.
- Full suites: refugium-view 482 passed, 0 failed (full2.txt); mr-gui 250 passed, 15 skipped (gui2.txt).
- clippy `-D warnings` on both crates: clean. `cargo fmt --all --check`: clean.
- 4 planted mutants, each killed (own target dir target-mut): BMO calls `read`; no `for seed ` prefix;
  no `extra mk1 plate for seat ` prefix; `read` passes true (killed by the preset leg).
- Spec gate (run from the worktree on the edited spec): `cites 16, texts 8, W 10, mr rows 10, mr
  subcommands 4, failures 0` (specgate-all.txt).
- Self-check of the gate: S6-M10 planted with `3 extra plates` gives
  `FAIL row S6-M10: out not printed: '0 kit mk1 plates + 3 extra plates'`.
- Plan check (`--want-post-edits --want-green-docs`): `10 rows, 4 CHANGE, 49 spec units, 83 coverage
  lines, …, 0 failure(s)`.
- Self-checks of the plan check: with the new coverage line removed it reports
  `FAIL spec unit at line 238 has no coverage line`; with the ERRATUM line removed it reports
  `FAIL no \`ERRATUM S6-E11\` line`.
- mr in use is 08b6ccb7 (N-2); the codec pin is 93643997, from which the prefixes were read.

## Q2 (M-2). Grade: Minor, stays Minor. It cannot write another kit's notes on any path reached today.

Why. The failure needs a Mint result to replace the kept card with one whose kits come in a different
order, while a kit's dialog is open.
- A result from older inputs is dropped: mod.rs L3150, `done.generation != self.generation` returns.
- Every input change bumps the generation and clears the card (mod.rs L694-717, `changed()`: `generation
  += 1`, `clear_card()`).
- An accepted result therefore comes from the same inputs. mr is deterministic and orders kits by
  `--role` order (mr-codec kits.rs L1723 "The kits, in `--role` order"), so the kit order is the same. Only
  `--height`/`--time` and the re-mint line differ (S6-6).

Likelihood test: the reviewer's condition (2) cannot happen, so the case does not get as far as asking
whether it fails closed. It is not Important. The fix stays as the reviewer gave it (`SaveTarget::Kit { token, role }`, `save_kit` looks the
card up by (token, role) and returns `NothingToSave` when none) and is filed as FOLLOWUPS
`s6-kit-save-target-key` (deferred-minor, owner: the next phase that touches create_round.rs). It is not
built in this fold, which keeps build and review cost down; it is a tie on correctness. Fold needed: no
(FOLLOWUPS line only).

## Q3 (M-1). Route to `s6-wording-review` as S6-W6, as the reviewer says. Not wrong in a way that gates.

Why. S6-T2's "recover what their own spending paths reach" is Brian's walk-ruled wording. For an
Executor-mode heir's kit it overstates what the kit alone can do. The no-card line on the same card,
"The card and this heir's key plates are in <…>'s kit.", corrects it, so it fails closed. That is not a
C-class defect (no wrong result, no failing command, no false PASS), so the ruling stands
(wording-review-deferred). Fold needed: no (WORDING_REVIEW/FOLLOWUPS entry only).

## Open questions
None. The count mismatch ("Plates to engrave: 5" against the card's "3 plates") is mr's own split (kit
plates vs extra plates). The new S6-6 paragraph now says so explicitly, and nothing about it changes.

## Essential files
- /scratch/cache/whole-diff-s6/arch/fold-docs.patch:1-180 (spec, plan, coverage, checker edits)
- /scratch/cache/whole-diff-s6/arch/fold-code.patch:1-154 (kits.rs, mod.rs, the row)
- /scratch/cache/build-w14s2-s6/crates/refugium-view/src/create/kits.rs:203-300 (`read`)
- /scratch/cache/build-w14s2-s6/crates/refugium-view/src/create/mod.rs:3875-3935 (`step5`)
- /scratch/cache/build-w14s2-s6/design/SPEC_w14s2_s6_kits.md:193-280 (S6-6, S6-7), 485-501 (S6-10)
- /scratch/cache/build-w14s2-s6/design/PLAN_w14s2_s6.md:230-270, 376-389, 425-434
- /scratch/cache/build-w14s2-s6/scripts/plan-w14s2-s6-check.py:110-120, 244-250

C / I / M / N: 0 / 1 / 2 / 0 (I-1 ruled (a) with a fold; M-1 and M-2 recorded, not built)
