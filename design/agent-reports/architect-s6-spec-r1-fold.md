architect s6-r1-fold: 6 answered; 0 prior rulings changed

# Architect: W14S2 S6 spec r1 fold (rw spec/w14s2-s6 @ e1d0f4be)

Question file: coordinator briefs/architect-s6-spec-r1-fold.md. Source: design/agent-reports/review-w14s2-s6-spec-r1.md
(0C/5I/4M/3N). Bound by walk K1-K6 (coordinator agent-reports/s6-walk-notes.md), STOP rulings
(design/agent-reports/architect-s6-spec-stops.md), memory minimize-user-work, disabled-action-cursor,
wording-review-deferred. Fold: yes, by Appendix A below (script-applied; no folder agent needed).

## Q1. I-4 (product point): where "Saved to <path>." sits on a kit card, and where the disabled reason shows

**(a) Ruled: directly under the card's buttons row, above the kit's notes when they are open** (a plain "Kit" card:
directly under its button, which is under its block). Why: the notice is the press's result, so it belongs where the
press was. Below the notes it can sit 70 lines down (M01's creator kit runs stdout L73-L143, review I-4), and the holder
must scroll to learn whether the save worked: that is the extra work memory minimize-user-work rules out. It also
matches today's whole-file form: "Keep a copy" draws its buttons row, then its reason lines, then the "Saved to"
notice (crates/mr-gui/ui/round/create.slint:1805-1828 at e1d0f4be). SPEC_ui §4.1.1 ("shows its content under it",
SPEC_ui L1428) still holds: the notes stay under the disclosure, with the one-line notice between.

**(b) Ruled: no reason line on the card; the reason is the button's accessible description, and the visible reason is
the action bar's.** Why: on step 6 the bar's primary is the whole-file Save (`bar-primary-to == -1` opens the save,
create.slint:2250-2253), and the bar draws `bar-reason` beside it (ActionBar, create.slint:2178-2184), so the reason is
already visible once on the page whenever a consent waits. Each per-kit button is a WizButton, whose
`accessible-description` is its reason while disabled and whose cursor is not-allowed (crates/mr-gui/ui/wizard/parts.slint
WizButton, its lines `accessible-description: root.enabled ? "" : root.reason;` and `mouse-cursor: root.enabled ?
pointer : not-allowed;`), so memory disabled-action-cursor is met with no new code. Four identical reason lines (one per
card on the example) add reading and no information. Correctness is unaffected either way (the button is disabled in
both); the smaller page wins. This rules on layout only; no new words.

Changes: Edits 6, 7 (§S6-6) and 9 (the mr-gui row s6_kit_page_on_screen, where layout and the accessible description
can be asserted: create_menu_behaviour.rs already sorts by `absolute_position().y` and reads `accessible_description()`,
L349, L479). I moved the reviewer's test text from s6_kit_save_writes_notes (a refugium-view model test that cannot see
layout) to that mr-gui row. Fold: yes.

## Q2. I-1: adopted as written

Checked: on e1d0f4be `bash ci/code-docs-check.sh` prints `FAIL scripts/s6-spec-gate.sh:255 names the docs directory
design: …` / `code-docs check: 1 failure(s)`. Line 255 is the subcommand failure message. No self-test plant matches on
that message (the `subcmd` plant edits the spec, and the gate test is "caught" on any `^FAIL`), so the rewording cannot
weaken the self-test. Edit 1. The run is pasted under Gate.

## Q3. I-2: adopted, with one correction

Checked: SPEC_ui L5066-5068 and `NO_CARD_LINE` (crates/refugium-view/src/create/texts.rs:618-619) name
"<the Executor row's title>'s kit". K2 gives a two-kit person only "(<role>)" titles, so with Carol Heir and Executor no
card is titled "Carol's kit". The only kit holding the card and every seat's mk1 plate is the helper kit (reviewer probe
P1), which S6-3 titles "(Executor)". The suffix is K2's own title form, not new wording, so no S6-W entry is needed.
Correction: the reviewer's text quoted mr's line with an ellipsis and `\"` escapes. Edit 2 quotes mr's whole line
form instead (`card: none (the card and the mk1 plates are with executor <token>)`, as row S6-M01 prints it), uses no
escapes, and adds no `text S6-Tn` block (the gate compares S6-T blocks against the walk notes, which have no such
line). Edit 3 adds row S6-M09 as the reviewer gave it; the gate ran it against the installed mr (below). Edit 4 extends
s6_two_kit_titles.

## Q4. I-3: adopted as written

Checked: `save()` sets `m.saved = true` and `m.saved_path` together (crates/refugium-view/src/create/mod.rs:3609-3612),
and `saved_to()` (mod.rs:3585-3586) draws the page line from `saved_path`, so a per-kit save that reused that field
would show a false whole-file "Saved to" line: a false saved state, which is a correctness point (minimize-user-work:
"no wrong … saved state"). Step 6's "Saved to" is its last line (§S6-7 puts the closing line above it), so the
reviewer's "step 6's last line" is right. Edits 5 and 8. The neighbouring case where a per-kit save replaces the very
file at the whole-file path (M-2) stays a Minor, filed below.

## Q5. I-5: adopted, with a correction

Checked: a new Heir row is `heir_card: HeirCard::Sealed` (crates/refugium-view/src/create/menu/people.rs:70), derive
sends `sealed` for it (menu/derive.rs:257-258), and the kit reader sets `sealed` from mr's bag line (kits.rs:289-291).
Every assertion of s6_sealing_follows_heir passes on base, so "RED before its build step" cannot be met. Correction: a
row that is only ever seen GREEN can be a test that cannot fail (a false PASS, which blocks). So the exemption also
requires each half to be seen failing once under a scratch plant, then reverted: the Heir half with the new-row default
set to `HeirCard::Open`, the Co-signer half with the kit reader's `sealed` forced true. Edit 10.

## Q6. Minors and Nits filed (7 entries)

Edit 11 appends `s6-spec-r1-m1` to `-m4` and `s6-spec-r1-n1` to `-n3` to design/FOLLOWUPS.md as `deferred-minor`, owning
phase S6 build (no finding names another phase), in the s5 r3 entries' form. Heading form: the question file says
"### `slug`", but rw design/FOLLOWUPS.md uses `## slug` with no backticks (`grep -c '^### \`'` gives 0; its last 30
headings, L2583-L2815, are all `## slug`). The question file also says "exact heading form used in that file", so I
used the file's form. No appended line holds "### ", so a plain append Edit serves and no Step T is needed.

## Gate (run on the applied copy)

Copy: `git archive e1d0f4be` into design/agent-reports/arch-s6-r1-final/. `apply-architect-appendix.py --dry-run`
printed Edits 1-11 "would apply" and "11 edits would apply, 0 prose" (rc 0); the real run printed "11 edits applied"
(rc 0). `diff -rq` against a second archive of e1d0f4be: only design/FOLLOWUPS.md, design/SPEC_w14s2_s6_kits.md and
scripts/s6-spec-gate.sh differ (51 changed spec lines).
- `bash scripts/s6-spec-gate.sh design/SPEC_w14s2_s6_kits.md` in the copy: rc 0, 48 ok lines (base 47; the new one is
  `ok   row S6-M09`), `cites 13, texts 8, W 10, mr rows 9, mr subcommands 4, failures 0`.
- `ci/code-docs-check.sh` and `--self-test` both cd to the git toplevel, so in the copy they read the worktree's head.
  They ran in a `git clone --shared` of the worktree detached at e1d0f4be, with the three changed files copied in
  (`cmp` equal to the copy for each):
  - `bash ci/code-docs-check.sh`: `code-docs check: ok (241 code files, 404 docs files, 26 listed as code)`, rc 0 (head
    e1d0f4be: `code-docs check: 1 failure(s)`, the line-255 FAIL).
  - `bash scripts/s6-spec-gate.sh --self-test`: rc 0, 15 plants, 15 caught (cite, k1title, k1intro, k2title, k3line,
    k3tmpl, k6line, witem, test, mrout, mrabsent, mrexit, verify, mrcmd, subcmd); subcmd now prints
    `FAIL mr grow: no such subcommand on mr master (a command not yet built: a STOP)`.
  - `bash ci/run-decision-test.sh`: 80 passed, 0 failed.
- Planted RED for row S6-M09 (scratch spec, then deleted): `executor heir2` -> `executor heir1` in its `out card:` line
  gave `FAIL row S6-M09: out not printed: …executor heir1)`, failures 1. A first plant (`seats @0, @1, @2` -> `seats
  @0, @1`) still passed, because mr prints `mk1 plates: seats @0, @1` too (the heir kit's line); so that `out` line
  proves the line is printed somewhere, not that it is the helper kit's. Not a defect of the ruling: the card's pointer is
  pinned by the `card: none` line, which the plant shows the gate does check.
- Not covered: as §S6-14 (layout, the spoken form, the new tests, FOLLOWUPS entries are not gate-read). The FOLLOWUPS
  entries were checked by `grep -c '^## s6-spec-r1-' design/FOLLOWUPS.md` in the copy: 7.

## Open (for the coordinator, not product points)

- The question file's FOLLOWUPS heading form ("### `slug`") disagrees with rw design/FOLLOWUPS.md (`## slug`); I used
  the file's. The lessons file line "rw/mr use ### `slug`" is wrong for rw and wants correcting.
- Edits 6-10 are new spec prose; TE4 has round 2 review the fold.

## Appendix A: ordered edits

### Edit 1: scripts/s6-spec-gate.sh

~~~~text
    (ok if s in kebab else lambda m: fail(m + ": no such subcommand on mr master (design-only command: a STOP)"))(f"mr {s}")
~~~~

~~~~text
    (ok if s in kebab else lambda m: fail(m + ": no such subcommand on mr master (a command not yet built: a STOP)"))(f"mr {s}")
~~~~

### Edit 2: design/SPEC_w14s2_s6_kits.md

~~~~text
Creator never has two kits: mr refuses a second role for the Creator (row S4-M14), and
S4-3 offers none.
~~~~

~~~~text
Creator never has two kits: mr refuses a second role for the Creator (row S4-M14), and
S4-3 offers none.

The no-card line (SPEC_ui §8.3) names the Executor's kit card by its title. When the
person whose token mr's `card: none (the card and the mk1 plates are with executor <token>)`
line names has more than one kit, the line reads "The card and this heir's key plates are
in <the Executor row's title>'s kit (Executor)."; otherwise it is today's line. With row
S6-M09 (Carol is Heir and Executor and keeps Bob's heir card), Bob's card reads "The card
and this heir's key plates are in Carol's kit (Executor)."
~~~~

### Edit 3: design/SPEC_w14s2_s6_kits.md

~~~~text
out kit creator (creator):
out ms1 plates: seed F
```
~~~~

~~~~text
out kit creator (creator):
out ms1 plates: seed F
```

```mr-row S6-M09 Carol, Heir and Executor, keeps Bob's heir card: two kits, the card with her Executor kit
seats bacon slice gas
role creator=creator:B
role heir1=heir:M
role heir2=heir:G
role heir2=helper
heir-card heir1=executor:heir2
heir-card heir2=sealed
shape
template wsh(or_i(pk(@0),or_i(and_v(v:pkh(@1),older(26280)),and_v(v:pkh(@2),older(26280)))))
slots none
name Vault
exit 0
out kit heir1 (heir):
out card: none (the card and the mk1 plates are with executor heir2)
out kit heir2 (heir):
out kit heir2 (helper):
out mk1 plates: seats @0, @1, @2
```
~~~~

### Edit 4: design/SPEC_w14s2_s6_kits.md

~~~~text
a plain card stays "Kit"; each card's spoken label is its title |
~~~~

~~~~text
a plain card stays "Kit"; each card's spoken label is its title; with row S6-M09's setup, Carol's cards are "Carol's kit (Heir)" and "Carol's kit (Executor)" and Bob's no-card line reads "The card and this heir's key plates are in Carol's kit (Executor)."; with row S6-M01's setup (the Executor has one kit) Bob's no-card line reads "The card and this heir's key plates are in Carol's kit." |
~~~~

### Edit 5: design/SPEC_w14s2_s6_kits.md

~~~~text
S6-M01: no `mr1` chunk in any kit's lines), so a per-kit save leaves the to-do "Save the
card and its kit notes…", the close question and the whole-file Save's label as they were.
~~~~

~~~~text
S6-M01: no `mr1` chunk in any kit's lines), so a per-kit save leaves the to-do "Save the
card and its kit notes…", the close question, the whole-file Save's label and the whole-file
"Saved to <path>." lines (step 5's under "Keep a copy" and step 6's last line) as they were;
a kit's "Saved to <path>." shows only on its own card.
~~~~

### Edit 6: design/SPEC_w14s2_s6_kits.md

~~~~text
and the card shows "Saved to <path>." under its buttons (a done notice with the check mark
~~~~

~~~~text
and the card shows "Saved to <path>." directly under its buttons row, above the kit's notes
when they are open, and on a plain "Kit" card directly under its button (a done notice with the check mark
~~~~

### Edit 7: design/SPEC_w14s2_s6_kits.md

~~~~text
minted under is unticked, it is disabled with the same reason and keeps its label, and as
~~~~

~~~~text
minted under is unticked, it is disabled and keeps its label; its reason is the button's
accessible description, and the card shows no reason line (step 6's action bar shows the same
reason beside the disabled whole-file Save); and as
~~~~

### Edit 8: design/SPEC_w14s2_s6_kits.md

~~~~text
the to-do save line, the close question and the whole-file label are unchanged; disabled with the whole-file reason, keeping its label, while a consent waits; a Mint giving another card restores "Save this kit's notes" and drops the card's "Saved to" line, a Mint giving the same card keeps both; a plain "Kit" card's button starts at its header's token and writes its block |
~~~~

~~~~text
the to-do save line, the close question, the whole-file label and `saved_to()` (step 5's and step 6's whole-file "Saved to" line) are unchanged; disabled with the whole-file reason, keeping its label, while a consent waits; a Mint giving another card restores "Save this kit's notes" and drops the card's "Saved to" line, a Mint giving the same card keeps both; a plain "Kit" card's button starts at its header's token and writes its block |
~~~~

### Edit 9: design/SPEC_w14s2_s6_kits.md

~~~~text
after a save the button is found by the accessible label "Saved. Save again" |
~~~~

~~~~text
after a save the button is found by the accessible label "Saved. Save again"; with that card's notes open, its "Saved to" line lies below its buttons row and above the notes block; while a consent waits, no card shows a reason line and each per-kit button's accessible description is the bar's reason |
~~~~

### Edit 10: design/SPEC_w14s2_s6_kits.md

~~~~text
`tests/create_menu_behaviour.rs`). Each is RED before its build step:
~~~~

~~~~text
`tests/create_menu_behaviour.rs`). Each is RED before its build step, except
s6_sealing_follows_heir: it pins K4's no-change ruling and passes on base, so it is written
GREEN as a regression row (its TRACE row says so), and each half is seen to fail once under
a scratch plant that is then reverted: the Heir half with a new Heir row's default set to
`HeirCard::Open` (menu/people.rs), the Co-signer half with kits.rs's `sealed` set true for
every kit:
~~~~

### Edit 11: design/FOLLOWUPS.md (append at end of file)

~~~~text

## s6-spec-r1-m1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md M-1 (fix text there)
- Owed: §S6-9's refusal table omits pre-empted refusals (heir spends today S4-M11; role-letter refusals).

## s6-spec-r1-m2

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md M-2 (fix text there)
- Owed: a per-kit save that replaces the file at the whole-file saved path leaves the whole-file saved state.

## s6-spec-r1-m3

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md M-3 (fix text there)
- Owed: §S6-14 counts S6-T6 (Brian's words, walk K5) among the PROVISIONAL words.

## s6-spec-r1-m4

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md M-4 (fix text there)
- Owed: §S6-12 item 5 names S6-W1 to S6-W4, but the spec defines only S6-W1 and S6-W2; owning phase differs from FOLLOWUPS s6-wording-review.

## s6-spec-r1-n1

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md N-1 (fix text there)
- Owed: §S6-13 STOP-2 has a stray "The" before "Ruled (b)." (from fold 3bd8e8d).

## s6-spec-r1-n2

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md N-2 (fix text there)
- Owed: s6_emergency_plate_line does not say which seed takes letter C and which K.

## s6-spec-r1-n3

- Tier: S6 (mr-gui Create step 6)
- Status: deferred-minor
- Owning phase: S6 build
- Source: design/agent-reports/review-w14s2-s6-spec-r1.md N-3 (note only)
- Owed: every card's per-kit button has the same accessible name; told apart only by its groupbox title.
~~~~

## Essential files

- /scratch/cache/wt-rw-s6-spec/design/agent-reports/review-w14s2-s6-spec-r1.md:19-86
- /scratch/cache/wt-rw-s6-spec/design/SPEC_w14s2_s6_kits.md:106-137, 180-252, 409-445, 470-500 (in arch-s6-r1-final/)
- /scratch/cache/wt-rw-s6-spec/crates/mr-gui/ui/round/create.slint:1805-1828, 2178-2184, 2236-2253
- /scratch/cache/wt-rw-s6-spec/crates/mr-gui/ui/wizard/parts.slint:96-135
- /scratch/cache/wt-rw-s6-spec/crates/refugium-view/src/create/mod.rs:3585-3615
- /scratch/cache/wt-rw-s6-spec/design/FOLLOWUPS.md:2703-2711 (entry form)

Counts: 6 answered (I-4; I-1, I-2, I-3, I-5; the filings); I-4 ruled (a) under the buttons, (b) no card reason line;
I-1, I-3 adopted as written; I-2, I-5 adopted with corrections; 4 Minors + 3 Nits filed; 11 edits; 0 prior rulings
changed.
