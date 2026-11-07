architect s5-plan-q1-q2: 2 answered; 0 prior rulings changed

Plan `design/PLAN_w14s2_s5.md` at b2026b9 (draft PR 76). Toolkit read at origin/master 21241e0a
(the local checkout is behind; the manual files below are unchanged in shape between them).

## Q-1, the Copy button: kept, on every command line; plain copy

**Answer.** Every command line on step 4's page has a secondary button labelled "Copy": the program
check (`mnemonic --version`), each seed's four lines, and each seat's record command. It does not
apply to the `cat > seed-<L>.txt` inside the record's remedy sentence. The button sits to the right
of its line. The line itself is a selectable block in monospace (`SelectableText`, as the seat path
line at create.slint:1240). The button copies the line exactly as drawn, with its values put in and
no line break added (so a paste does not run it). It uses a plain copy (`RoundBridge.copy`, like the
glance card's Copy): the copy is not excluded from clipboard history and is not cleared. Nothing else
appears when you press it, which matches today's Copy buttons. Spoken texts are in E6 below.

**Why.** I checked the plan's claim against the code and it holds. No command line has a Copy button
today. The only `IceButton { label: "Copy"` instances are create.slint:923-924 (glance) and
1736-1737 (What Mint makes). The dashboard's mono "mr" lines (dashboard.slint:858-859) have no button.
The clipboard has two paths:
- `set_text`: "Copy all", glance and summary (create_round.rs:324-337).
- `set_text_excluded` with a 60-second clear: Receive only (round_fields.rs:18-37, parts.slint:48-51).

So the spec's "as today's command lines have" points at nothing; that is the erratum. Ruling the
button out would cost the holder steps and correctness:
- The record command is one 255-character line (measured with letter B, signet, seat 0).
- Its `--path` and its `awk` origin label must agree. A hand-retyped `--path` beside an unchanged
  label prints a record whose origin is not its key's, and that record goes straight into the key
  field.
- One click replaces Tab, Ctrl+A and Ctrl+C, and removes partial mouse selections of a wrapped line.

These are the reasons I extend the button to the record line, which S5-6's sentence did not reach.
The commands hold file names, a path and a network, and no secret, so the excluded copy (an address
rule, UI §8 step 9) does not apply. The author's spoken form "Copy make-file" speaks an internal
gui-cmd id. It is also the same for every seed. I replace it with spoken texts that say what each
command does and name its letter or seat. Fold needed: yes (plan, checker, gate header; the spec
through S0).

**Spec erratum (applied by S0; new rows E5, E6).** Neither E5 nor E6 moves a line the coverage map
cites: E5 changes line 244 in place, and E6 adds one line in S5-11 (line 540 on), after every unit
the map covers (its last end line is 354, measured). E6 has no `at file:line` cite, no W/U number
and no gui-cmd fence, so `s5-spec-gate.sh`'s counts stay 25/10/5/6/6/11.

**Plan edits (Q-1).** Apply in this order.

P1. L27: old `text edits E1 to E4,` → new `text edits E1 to E6,`

P2. L71: old `| S0 | spec text edits E1 to E4 (below)` → new `| S0 | spec text edits E1 to E6 (below)`

P3. L88: old `**S0 text edits (the spec file only; all four are exact):**` → new
`**S0 text edits (the spec file only; all six are exact):**`

P4. Insert after the E4 table row (the line starting `| E4 (s5-spec-r3-m2) |`), two new rows:
```
| E5 (plan Q-1) | S5-6, line 244, in place | "today's command lines have):" (the text "each with a Copy button as today's command lines have):") | "§S5-11 S5-E9 rules):" (so the text reads "each with a Copy button as §S5-11 S5-E9 rules):") |
| E6 (plan Q-1) | S5-11, a new bullet on its own line, inserted before the line starting "- No spec text affected:" | none | "- **S5-E9 (plan Q-1, architect).** §S5-6's \"each with a Copy button as today's command lines have\": no command line has one today (the Create round's only Copy buttons are the glance card's and \"What Mint makes\"'s). Every command line on step 4's page (`mnemonic --version`, each seed's four, each seat's record command; not the `cat > seed-<L>.txt` inside the record's remedy text) is a selectable block in monospace with a secondary button \"Copy\" to its right. \"Copy\" puts the line's text as drawn on the clipboard, its values put in and no line break added, as the glance card's Copy does: not excluded from clipboard history and not cleared (no command holds a secret); nothing else shows. Spoken: \"Copy the command that checks mnemonic's version\"; \"Copy the command that makes seed-<L>.txt\"; \"Copy the command that lists the words that can end seed-<L>.txt\"; \"Copy the command that adds the last word to seed-<L>.txt\"; \"Copy the command that counts the words in seed-<L>.txt\"; \"Copy the key record command for <seat name>\" (§S4-7's seat name). Why: the record command is one line of about 250 characters whose `--path` and `awk` label must agree; retyping it can print a record whose origin is not its key's." (the `\"` are plain `"` in the spec) |
```

P5. L97-98: old `S0 keeps every line count of the spec: wrap E4's new sentence over the same three lines (the rows of
E1 and E2 sit after the units the coverage map names, so they move nothing it cites).` → new
`S0 keeps every line count of the spec up to S5-10: wrap E4's new sentence over the same three lines and change E5 on line 244 alone (the rows of
E1 and E2 and E6's bullet sit after the units the coverage map names, so they move nothing it cites).`

P6. L39-47: replace the whole Q-1 bullet (from `- **Q-1, the Copy button (open,` through `  choose.`)
with:
```
- **Q-1, the Copy button: closed by the architect (design/agent-reports/s5-plan-architect-q1-q2.md);
  spec erratum S5-E9 via S0 rows E5 and E6.** Every command line has a "Copy" button to its right,
  copying the line as drawn by a plain copy (`RoundBridge.copy`), with S5-E9's spoken texts.
```

P7. L306-307: old `The Copy button is Q-1
  (STOP): this row does not assert it.` → new `Plan leg (S5-E9): each
  command line's Copy spoken text, with `<L>` put in, and the copied text equal to the line. Mutant: a
  spoken text with `<L>` unreplaced.`

P8. L315 (end of `s5_record_command`): old `Mutant: coin 0 on every
  network, or the signer line per seat.` → new `Plan leg (S5-E9): each
  seat's Copy spoken text "Copy the key record command for <seat name>". Mutant: coin 0 on every
  network, or the signer line per seat.`

P9. L320-321: old `the disclosure opens; Copy legs wait on
  Q-1.` → new `the disclosure opens; Copy legs (S5-E9): with a
  recording clipboard installed by `round_fields::install` (as `create_step2_glance_on_screen` does,
  its recorder noting which method ran), pressing the first seed's `cat > seed-<L>.txt` Copy and the
  first seat's record Copy each puts exactly that drawn line on the clipboard by `set_text`, never
  `set_text_excluded`, and each button's accessible label is its S5-E9 spoken text. Mutant: Copy
  wired to `copy-excluded`, or the template copied with `<L>` unreplaced.`

P10. L365: old `E1 to E4 (before S0 the old text, after it the new);` → new
`E1 to E6 (before S0 the old text, after it the new);`

P11. L400: old `the Copy button (Q-1) and the manual's placement (Q-2); the toolkit's` → new
`the Copy button's look and position (S5-E9; the reviewer); the toolkit's`

**Script edits (part of the same fold; the plan says the checker checks E1 to E6).**

C1. `scripts/plan-w14s2-s5-check.py`: insert after the line starting ` "E4": (`:
```
 "E5": ("each with a Copy button as today's command lines have):", "each with a Copy button as §S5-11 S5-E9 rules):"),
 "E6": ("- No spec text affected: Q1 (shape)", "- **S5-E9 (plan Q-1, architect).** §S5-6's \"each with a Copy button as today's command lines have\": no command line has one today"),
```
C2. Same file: old `    has_old = old in sf if k in ("E3", "E4") else False` → new
`    has_old = old in sf if k in ("E3", "E4", "E5") else False`

C3. Same file: old `    if k in ("E1", "E2"):` → new `    if k in ("E1", "E2", "E6"):`

C4. `scripts/plan-w14s2-s5-gate.sh` L20-21: old `the Copy button (plan Q-1); the
# manual's placement (plan Q-2); the toolkit's own CI jobs.` → new `the Copy button's look and
# position (plan S5-E9); the manual page's prose beyond the greps (step M); the toolkit's own CI jobs.`

After the fold, run `static` mode once to show E5/E6 at state "pre" and the checker green.

## Q-2, toolkit manual placement: a new chapter 3C holds both the page and the signer line

**Answer.** A new chapter file `docs/manual/src/30-workflows/3C-making-a-lettered-seed.md`:
- Its first line is the H1 `# Making a lettered seed`.
- It holds S5-13 item 2's procedure.
- Its last section is `## The signer`, which holds S5-7's signer line verbatim as a paragraph on one
  source line.

Nothing goes into `37-wallet-export.md` or `45-mr.md`. I accept the author's file and reject the
author's signer-line placement.

**Why.**
- **The numbering fits.** `30-workflows/` holds 31-39, then 3A and 3B. 3C is free on origin/master,
  on every remote branch, and in every open PR (none open). The Makefile builds chapters in
  `LC_ALL=C sort` path order (Makefile L74-78), so 3C sorts after 3B and before `40-cli-reference/`.
- **One file is one chapter with an H1** (AUTHORING.md L9-11). There is no SUMMARY.md: the manual is
  built by pandoc, not mdBook.
- **The signer line does not belong in 37's Coldcard section (L372-450).** That section documents
  `mnemonic export-wallet --format coldcard`'s plain multisig text, which it says "Both Coldcard and
  Jade firmware import". Adding "For a Coldcard, that means EDGE firmware" there would wrongly tell
  readers that the file needs EDGE. That is a wrong-result risk.
- **Option (b), inside 45-mr.md, has two problems.**
  - It falls under lint step 7, root-shaped (tests/lint.sh): a run of 22 or more BIP-39 words fails
    the mr chapter, and a worked 23-word example would hit it.
  - It sits under the section-scoped flag-coverage check of `mr create`.
- **Option (c), an appendix,** hides a page the GUI sends the holder to by name.
- **The signer line fits in 3C.** The GUI's step 4 puts the signer line beside the seeds and their
  records. Keeping both in one chapter is the smallest change.

The gate's `manual` mode (gate.sh L128-130) greps with `grep -rqF`. With MD013 line-length off
(.markdownlint-cli2.jsonc), a one-line paragraph is legal, and it is required: a wrapped line would
fail the grep.

**Plan edits (Q-2).**

Q1. L48-53: replace the whole Q-2 bullet (from `- **Q-2, where the toolkit manual` through
`whatever the file.`) with:
```
- **Q-2, the manual's placement: closed by the architect (design/agent-reports/s5-plan-architect-q1-q2.md).**
  Step M adds one chapter, `docs/manual/src/30-workflows/3C-making-a-lettered-seed.md` (see Step M).
```

Q2. L80: old `| M | the toolkit manual PR (S5-13 item 2); needs Q-2 answered | gate `manual` mode |` → new
`| M | the toolkit manual PR (S5-13 item 2): chapter 3C | gate `manual` mode |`

Q3. L82: old `(M may run beside G1 to G7 once Q-2 is answered;` → new `(M may run beside G1 to G7;`

Q4. L163: old `parked; the manual page it points to is created by step M, whose placement is Q-2.` → new
`parked; step M creates the page (chapter "Making a lettered seed", 3C), but naming the manual in step 1's text is holder-visible wording the spec did not decide.`

Q5. L392: old `Where: Q-2.` → new `Where: a new chapter
`docs/manual/src/30-workflows/3C-making-a-lettered-seed.md`, first line `# Making a lettered seed`; its
last section `## The signer` holds the signer line verbatim as one paragraph on one source line (the
gate greps it with `grep -F`). No other manual file changes (not 37's Coldcard section: that format
needs no EDGE; not 45-mr.md: lint step 7, root-shaped). If the chapter shows a 23-word example from
a test seed, it opens with AUTHORING.md's worked-example-seed admonition.`

No spec erratum for Q-2: S5-13 item 2 names content only, and the gate's greps are unchanged.

## Open points: none for Brian.

## Counts
Q answered 2; prior rulings changed 0; spec errata 1 (S5-E9 via S0 E5, E6); plan edits 16 (P1-P11,
Q1-Q5); script edits 4 (C1-C4); Critical 0, Important 0 against the plan beyond the two STOPs.

## Essential files
- /scratch/cache/w14s2-s5-plan/design/PLAN_w14s2_s5.md:27, 39-53, 71, 80-82, 88-100, 163, 302-322, 365, 386-401
- /scratch/cache/w14s2-s5-plan/design/SPEC_w14s2_s5_seeds.md:217-319, 540-556
- /scratch/cache/w14s2-s5-plan/scripts/plan-w14s2-s5-check.py:145-165
- /scratch/cache/w14s2-s5-plan/scripts/plan-w14s2-s5-gate.sh:18-21, 125-131
- /scratch/cache/w14s2-s5-plan/crates/mr-gui/ui/round/create.slint:918-928, 1240, 1731-1740
- /scratch/cache/w14s2-s5-plan/crates/mr-gui/src/round_fields.rs:18-38
- /scratch/cache/w14s2-s5-plan/crates/mr-gui/tests/create_round_behaviour.rs:1447-1475
- mnemonic-toolkit origin/master docs/manual/Makefile:74-79; docs/manual/AUTHORING.md:7-11, 82-103; docs/manual/tests/lint.sh:11-12 (root-shaped); docs/manual/src/30-workflows/37-wallet-export.md:372-450
