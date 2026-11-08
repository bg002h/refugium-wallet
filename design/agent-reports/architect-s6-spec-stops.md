architect s6-spec-stops: 4 answered; 0 prior rulings changed

Question file: coordinator briefs/architect-s6-spec-stops.md. Spec: rw design/SPEC_w14s2_s6_kits.md at fca924a
(branch spec/w14s2-s6). Line numbers below are at fca924a unless named. Only the STOPs were read for review; r1 reviews
the rest. Scratch: design/agent-reports/arch-s6-scratch/ (probe.py and its outputs; not for commit).

## STOP-1 (scope): (a) Build my own only, plus a FOLLOWUP for the preset entry

**Answer.** K5 (per-kit Save, saved states) and K6 (closing line) go on Build my own's step 6 only. The preset entry's
step 5 stays as today. A new FOLLOWUPS entry `s6-preset-kit-save` (owner: Preset multi-role phase) carries the open
question whether the preset entry takes K5 and K6.

**Why.** The walk was of Build my own's step 6 (coord agent-reports/s6-walk-notes.md L1: "S6 kits walk"; prep pack
L56: "step 5 of the Build my own entry ... presses Continue to Plate plan"). W71 parks the presets (coord
handoffs/w14s2-gui-walk.md L772-777, "leave the presets the way they are for now"), and S5's identical scope STOP was
confirmed (coord agent-reports/s5-architect-stops.md L40-43). The preset entry is not frozen forever, though. The
Preset multi-role phase is next, and it already applies K2 to preset kits (coord agent-reports/architect-preset-multi-
role-redo.md L71, "Kit card titles follow K2 for Preset kits"). K5's reason (prep L71: an heir handed the whole file
holds every kit's notes) applies equally there once a preset person can hold two kits. Deciding that here would change
a parked entry without a walk. Dropping it silently would lose the question. So S6 stays narrow and the question is filed
with that phase's owner. This is not Brian's alone: the FOLLOWUP only routes the question to that phase.

**Changes.** Spec §S6-0 L28, §S6-11 L476, new §S6-12 item 6, and a new FOLLOWUPS entry (Edits 2, 13, 15, 19). Fold:
yes (Appendix A).

## STOP-2 (rail title): (b) "Backup kits" in the rail and "Continue to Backup kits"

**Answer.** Build my own's rail entry 6 reads "Backup kits", and the step 5 primary once Minted reads "Continue to
Backup kits". The preset entry's rail keeps "Plate plan" (STOP-1).

**Why.** After K1, "plan" appears nowhere on step 6: the title is "Backup kits" (S6-T1), the intro (S6-T2) has no
"plan", and item 2 is "Plates to engrave". So "Plate plan" would name something the page does not mention. W56
(handoff L618-621) asks that the step declare it is "about backup kit creation". The rail and the Continue button are
where the holder first meets the step. Other rail and page titles differ in form (a label beside a question: "Setup" /
"Who can spend, and when?", S4 spec L89) but name the same thing, so (b) keeps that pattern. The cost is small and
measured. The label is one constant (crates/refugium-view/src/create/menu/mod.rs:43, `BMO_STEP_TITLES[5]`), and the
button is built from it (menu/mod.rs:93, `format!("Continue to {}", BMO_STEP_TITLES[...])`). Exactly three tests assert
the old words on Build my own: create_menu.rs:171 (`s4_rail_ten_steps`) and :4259 (`s2_bmo_rail_gates_pages_and_bar`,
fn at :4157), and create_menu_behaviour.rs:986 (`s4c_bmo_step5_mint_button_mints`, fn at :975). Every other "Continue to
Plate plan" or "Plate plan" test is on the preset entry or the wizard: round_screens.rs:5696/7098/8956 use
`minted_example` ("Step 4 Minted"), create_round.rs:2607/2713 open step 5, and wizard_model.rs:26 and
wizard_behaviour.rs:64 test the wizard. Correctness and holder steps tie. (b) wins on W56.

**Changes.** §S6-2 L102-104, S6-E1 L444, §S6-11's two tables merged into one (the gate reads every row between
"**Existing tests that change" and "**New tests**", gate L111-121), §S6-14 L551 (Edits 4, 9, 12, 20). Fold: yes.

## STOP-3 (K6's place): (b) last, directly under the "Create ends here" note, above "Saved to <path>."

**Why.** K6's line says what to do next, and the "Create ends here" note (SPEC_ui L5107, "6. Last, the note") says what
this version does not do. Read in order, those make one thought: this is where Create stops, and this is what comes
next. Placed under the cards (a), the line would be followed by the mk1 note, the checklist and "Show mr's other plate
lines", which are page content and not a close. Option (c) would delete a note that S4 and SPEC_ui keep, and K6 rules
an addition ("one closing line"), not a replacement. Holder steps are equal (no control). The draft already writes (b),
so the spec gets no new sentence and only loses its markers.

**Changes.** §S6-1 L79, §S6-7 L250, S6-E5 L448 (Edits 3, 8, 10). Fold: yes.

## STOP-4 (per-kit Save): all six as the draft recommends, with (a), (d) and (f) made exact

- **(a) File name.** `kit-notes-<set id>-<token>.txt`, or `-<token>-<role>.txt` for a person with more than one kit.
  Token and role are read from the kit's header `kit <token> (<role>):`, so no name ever goes in the file name. Why:
  correctness first. Step 2's intro says names "stay on this computer and never go on a card or plate" (S4 spec L102),
  and a file handed to a person leaves the computer. The whole-file default already carries no name
  (texts.rs:238, `SAVE_DEFAULT_NAME = "kit-notes-<set id>.txt"`). The card shows the token ("Heir · cosigner1 in mr's
  text"), so the holder can match file to card. The names are unique: a token is one person (S4-8), and one person's
  kits differ by role. Reading from the header also gives a plain card (f) its name.
- **(b) Gate.** Use the whole-file Save's gate and reason. Why: correctness. The kit notes come from the card minted
  under the consents. Ruling A′ (memory minimize-user-work: "card kept, Save waits for the re-tick") would be bypassed if
  a per-kit save could write them while a consent waits. A disabled button follows memory disabled-action-cursor
  (not-allowed cursor, clicks ignored).
- **(c) Re-press.** The button stays enabled, and the dialog texts are today's. Why: K5 asks for a saved state, not a
  lock, and a copy to a second stick costs one press (minimize-user-work). Today's texts avoid new wording
  (wording-review-deferred).
- **(d) Lifecycle.** The saved state goes when the card's would go. A Mint giving the same card keeps it. Why: this was
  checked, not assumed. `same_card` compares set id, digest and strings only (mod.rs:3695-3697), so a same-card Mint
  keeps "saved" (mod.rs:3105-3108). Could the kit lines differ under the same card? The probe gave two answers. (1) A
  change that alters kit content clears the card first. Heir mode Sealed to Open gives the same card (set id
  3ba462207e49ea3a, digest 76094108be493aa0) with 48 differing stdout lines, but `set_person_heir_card` calls
  `changed(true)` (mod.rs:1815-1816), which calls `clear_card()` (mod.rs:685, 723-729), so no Minted card survives to be
  "same". (2) A re-Mint at a later tip (324,700 vs 324,750) gives the same card, and the kit lines differ only in the
  re-mint line's `--height`/`--time` (word diff: `324700`->`324750`, `1790985704`->`1791015704`, stdout L80, L151, L215).
  `mr create` is deterministic and the card is unchanged, so the saved line still re-makes the same card. The kept
  state therefore claims nothing false. The spec now says why in one parenthesis.
- **(e) "Saved to <path>." on the card.** Yes. Why: the holder sees which file holds which kit, which is the per-kit
  form of today's whole-file line, and costs no press.
- **(f) Plain "Kit" card.** Yes. It writes its block (its lines and the later lines naming its token), and the button
  sits under the block because a plain card has no "Show" button (SPEC_ui L5084-5086). Why: a card drawn plain is the
  GUI failing to read mr's lines, and the person still needs their kit. Refusing would cost the holder a whole-file
  hand-out, which is exactly what K5 avoids.

The new test row s6_kit_save_writes_notes already asserts (b); it gains (d), (f) and the kept label, so each ruling has a RED test (Edit 14). The FOLLOWUPS
S6-W3 "(pending STOP-4 a)" is dropped (Edit 18). Fold: yes. Not a ruling: "Saved. Save again" without "…" is already
S6-W4 in WORDING_REVIEW (wording-review-deferred).

## Also removed

The status note (L4-7) and §S6-13 now say the STOPs are ruled (Edits 1, 16). §S6-14 L561 "the STOPs' answers" now
reads "the STOP rulings" (Edit 21). The gate script's own comment (scripts/s6-spec-gate.sh L33, "the STOPs' answers") is
prose about what the gate does not check. It is left alone, because the brief allows no script change.

## Gate (run on the applied copy)

Copy: `git archive fca924a` into design/agent-reports/arch-s6-stops-final/. Then
`apply-architect-appendix.py --dry-run` printed "21 edits would apply, 0 prose" (exit 0), and the real run printed
"step T", "21 edits applied" (exit 0). Step T's marker grep found nothing. In the copy, `grep -n "\[STOP\|pending STOP"`
over the spec and FOLLOWUPS gives no line (rc 1). `diff -rq` against the worktree shows only the spec and design/FOLLOWUPS.md
differ (83 changed spec lines). The gate calls no cargo, so it was run outside nix.
- `scripts/s6-spec-gate.sh <copy>/design/SPEC_w14s2_s6_kits.md` exited 0, with 47 ok lines and
  `cites 13, texts 8, W 10, mr rows 8, mr subcommands 4, failures 0`. The base at fca924a gives the same counts line.
- Self-test (`--self-test` uses the script's own repo, so it ran in a `git clone --shared` of the worktree at fca924a
  with the copy's spec and FOLLOWUPS put in; `cmp` of the spec against the copy was equal; the clone was deleted after):
  exit 0, 15 plants (cite, k1title, k1intro, k2title, k3line, k3tmpl, k6line, witem, test, mrout, mrabsent, mrexit,
  verify, mrcmd, subcmd), 15 caught. The cite and test plants still apply after Edits 9 and 11.
- Not covered: the same as §S6-14 (no gate reads FOLLOWUPS), and the STOP-4 (d) probe is not a gate row. Its outputs
  are in arch-s6-scratch/ (sealed.out/open.out: heir mode, same card; sealed324700/324750.out: tip). probe.py was last
  edited for the tip run.

## Appendix A: ordered edits

### Edit 1: design/SPEC_w14s2_s6_kits.md

~~~~text
8b0d8d16. The walk (K1 to K6) is complete and binds. Points the walk, the prep pack and
the existing specs leave open are STOPs (§S6-13); where this draft must still say
something, it writes the STOP's recommendation and marks it `[STOP-n]`. Nothing marked so
is decided until the STOP is answered.
~~~~

~~~~text
8b0d8d16. The walk (K1 to K6) is complete and binds. The four points the walk, the prep
pack and the existing specs left open were STOPs; the architect has ruled them (§S6-13),
and the text below is the ruled text.
~~~~

### Edit 2: design/SPEC_w14s2_s6_kits.md

~~~~text
preset entry `[STOP-1]`: presets are frozen (W71, walk Q15 of S5). It builds no
~~~~

~~~~text
preset entry (§S6-13 STOP-1): presets are frozen (W71, walk Q15 of S5). It builds no
~~~~

### Edit 3: design/SPEC_w14s2_s6_kits.md

~~~~text
6. §S6-7's closing line `[STOP-3]`.
~~~~

~~~~text
6. §S6-7's closing line.
~~~~

### Edit 4: design/SPEC_w14s2_s6_kits.md

~~~~text
The rail title stays "Plate plan" and the buttons that name it stay "Continue to Plate
plan" (step 5, once Minted) and "Back to Plate plan" (none: step 7 is disabled)
`[STOP-2]`.
~~~~

~~~~text
The rail's sixth title is "Backup kits" too, in place of "Plate plan", so step 5's primary
once Minted reads "Continue to Backup kits" (it is built from the rail title, as today). No
"Back to" button names it: step 7 is disabled. The preset entry's rail keeps "Plate plan"
(§S6-13 STOP-1, STOP-2).
~~~~

### Edit 5: design/SPEC_w14s2_s6_kits.md

~~~~text
its replace question and its failure text "Refugium could not write <path>: <error>.")
`[STOP-4 c]`, starting at `<home>/kit-notes-<set id>-<token>.txt`, or
`<home>/kit-notes-<set id>-<token>-<role>.txt` for a person with more than one kit
(`<role>` as mr prints it: `creator`, `co-signer`, `heir`, `helper`) `[STOP-4 a]`. It writes
~~~~

~~~~text
its replace question and its failure text "Refugium could not write <path>: <error>."),
starting at `<home>/kit-notes-<set id>-<token>.txt`, or
`<home>/kit-notes-<set id>-<token>-<role>.txt` for a person with more than one kit,
`<token>` and `<role>` as the kit's header line `kit <token> (<role>):` prints them
(`<role>` one of `creator`, `co-signer`, `heir`, `helper`). No name goes in a file name.
It writes
~~~~

### Edit 6: design/SPEC_w14s2_s6_kits.md

~~~~text
form). A plain "Kit" card gets the button too and writes its block `[STOP-4 f]`.
~~~~

~~~~text
form). A plain "Kit" card gets the button too, under its block (it has no "Show this kit's
notes"); its file name comes from its header line the same way, and it writes its block.
~~~~

### Edit 7: design/SPEC_w14s2_s6_kits.md

~~~~text
in `ice`, a selectable block, as the whole-file line) `[STOP-4 e]`. The button stays
enabled; a later save replaces the path `[STOP-4 c]`. Its gate is the whole-file Save's (the
same reason, disabled while a consent waits) `[STOP-4 b]`. Its saved state goes when the
card's saved state would go (the kept card leaves the screen or a Mint gives another card);
a Mint that gives the same card keeps it `[STOP-4 d]`. Each kit's state is its own.
~~~~

~~~~text
in `ice`, a selectable block, as the whole-file line). The button stays enabled; a later
save replaces the path. Its gate is the whole-file Save's: while a consent the card was
minted under is unticked, it is disabled with the same reason and keeps its label, and as
every disabled action it shows the not-allowed cursor and ignores clicks. Its saved state
goes when the card's saved state would go (the kept card leaves the screen or a Mint gives
another card); a Mint that gives the same card keeps it (a change that alters a kit's
lines, such as an Heir row's card mode, clears the card first; the same card minted again
at a later tip differs only in the re-mint line's `--height` and `--time`, and the saved
line still re-makes that card). Each kit's state is its own.
~~~~

### Edit 8: design/SPEC_w14s2_s6_kits.md

~~~~text
Placement `[STOP-3]`: directly under item 6's note ("Create ends here in this version: …"),
~~~~

~~~~text
Placement (§S6-13 STOP-3): last, directly under item 6's note ("Create ends here in this version: …"),
~~~~

### Edit 9: design/SPEC_w14s2_s6_kits.md

~~~~text
step 6's title is "Backup kits" and its intro §S6-2's. Why: "Use proposed text."
~~~~

~~~~text
step 6's page title and its rail title are "Backup kits" (so "Continue to Backup kits") and its intro §S6-2's. Why: "Use proposed text." (the rail title: §S6-13 STOP-2, W56).
~~~~

### Edit 10: design/SPEC_w14s2_s6_kits.md

~~~~text
follows that note `[STOP-3]`. Why: Brian "(A)".
~~~~

~~~~text
follows that note (§S6-13 STOP-3). Why: Brian "(A)".
~~~~

### Edit 11: design/SPEC_w14s2_s6_kits.md

~~~~text
| refugium-view create_menu::s4_rail_ten_steps | §S6-2: page title 6 is "Backup kits" (it asserts "What each kit gets") |
~~~~

~~~~text
| refugium-view create_menu::s4_rail_ten_steps | §S6-2: page title 6 is "Backup kits" (it asserts "What each kit gets"), and so is the rail's sixth title (it asserts "Plate plan") |
~~~~

### Edit 12: design/SPEC_w14s2_s6_kits.md

~~~~text
| refugium-view create_menu::s2_bmo_rail_gates_pages_and_bar | §S6-2: it asserts `m.page_intro(6) == preset.page_intro(5)`; step 6's intro is now §S6-2's, the preset's stays |

**Existing tests that change if `[STOP-2]` is answered (b)** (the rail title "Backup kits"):

| Test | Why |
|---|---|
| refugium-view create_menu::s4_rail_ten_steps | the rail's sixth title "Plate plan" |
| refugium-view create_menu::s2_bmo_rail_gates_pages_and_bar | "Continue to Plate plan" |
| mr-gui create_menu_behaviour::s4c_bmo_step5_mint_button_mints | "Continue to Plate plan" |
~~~~

~~~~text
| refugium-view create_menu::s2_bmo_rail_gates_pages_and_bar | §S6-2: it asserts `m.page_intro(6) == preset.page_intro(5)`; step 6's intro is now §S6-2's, the preset's stays; and it asserts "Continue to Plate plan", now "Continue to Backup kits" |
| mr-gui create_menu_behaviour::s4c_bmo_step5_mint_button_mints | §S6-2: it presses "Continue to Plate plan", now "Continue to Backup kits" |
~~~~

### Edit 13: design/SPEC_w14s2_s6_kits.md

~~~~text
and every preset-entry test (`[STOP-1]`).
~~~~

~~~~text
and every preset-entry test (§S6-13 STOP-1).
~~~~

### Edit 14: design/SPEC_w14s2_s6_kits.md

~~~~text
the to-do save line, the close question and the whole-file label are unchanged; disabled with the whole-file reason while a consent waits |
~~~~

~~~~text
the to-do save line, the close question and the whole-file label are unchanged; disabled with the whole-file reason, keeping its label, while a consent waits; a Mint giving another card restores "Save this kit's notes" and drops the card's "Saved to" line, a Mint giving the same card keeps both; a plain "Kit" card's button starts at its header's token and writes its block |
~~~~

### Edit 15: design/SPEC_w14s2_s6_kits.md

~~~~text
   coordinator, at landing; precedent `s4-close-c11-wording-review`).
~~~~

~~~~text
   coordinator, at landing; precedent `s4-close-c11-wording-review`).
6. (`deferred`, Preset multi-role phase) `s6-preset-kit-save`: whether the preset entry's
   step 5 takes K5's per-kit Save and saved states and K6's closing line (§S6-13 STOP-1).
~~~~

### Edit 16: design/SPEC_w14s2_s6_kits.md

~~~~text
## S6-13 STOPs

Each needs an answer before the plan. The draft writes each recommendation.
~~~~

~~~~text
## S6-13 STOPs (ruled)

The architect ruled each (design/agent-reports/architect-s6-spec-stops.md); the sections
above carry the ruled text. Rulings: STOP-1 (a), with §S6-12 item 6 for the preset entry;
STOP-2 (b), §S6-2; STOP-3 (b), §S6-7; STOP-4 (a) to (f) as recommended, §S6-6. The
questions as the draft put them:
~~~~

### Edit 17: design/SPEC_w14s2_s6_kits.md

~~~~text
  draft keeps (a) until answered.
~~~~

~~~~text
  Ruled (b).
~~~~

### Edit 18: design/FOLLOWUPS.md

~~~~text
`kit-notes-<set id>-<token>-<role>.txt` (pending STOP-4 a); S6-W4 "Save this kit's notes" (Brian's words, walk K5) opens a dialog yet carries no "…", unlike "Save as text file…". Also on the list as drafted text: K3's line placement on the Creator's kit card (§S6-4, PROVISIONAL layout).
~~~~

~~~~text
`kit-notes-<set id>-<token>-<role>.txt`; S6-W4 "Save this kit's notes" (Brian's words, walk K5) opens a dialog yet carries no "…", unlike "Save as text file…". Also on the list as drafted text: K3's line placement on the Creator's kit card (§S6-4, PROVISIONAL layout).
~~~~

### Edit 19: design/FOLLOWUPS.md, append at end of file

~~~~text

## s6-preset-kit-save

- Tier: S6 follow-up (mr-gui Create, preset entry step 5)
- Status: deferred
- Owning phase: Preset multi-role phase
- Source: design/agent-reports/architect-s6-spec-stops.md STOP-1; design/SPEC_w14s2_s6_kits.md §S6-12 item 6, §S6-13
- Owed: S6 gives walk K5 (per-kit "Save this kit's notes", saved states) and K6 (the closing line) to Build my own only; the preset entry's step 5 keeps today's whole-file Save. That phase's spec decides whether its step 5 takes them: K5's reason (an heir handed the whole file holds every kit's notes) holds there too, more so once a preset person can hold two kits.
~~~~

### Edit 20: design/SPEC_w14s2_s6_kits.md

~~~~text
- every test name in §S6-11's "Existing tests that change", and the three of `[STOP-2]`;
~~~~

~~~~text
- every test name in §S6-11's "Existing tests that change";
~~~~

### Edit 21: design/SPEC_w14s2_s6_kits.md

~~~~text
not exist yet); the STOPs' answers; the save dialog's behaviour (it is today's, not re-run);
~~~~

~~~~text
not exist yet); the STOP rulings; the save dialog's behaviour (it is today's, not re-run);
~~~~

### Step T

~~~~sh
grep -n 'STOP-[0-9]\]\|STOP-4 [a-f]\]\|pending STOP' design/SPEC_w14s2_s6_kits.md design/FOLLOWUPS.md && exit 1 || true
~~~~

## Essential files

- rw design/agent-reports/arch-s6-stops-final/design/SPEC_w14s2_s6_kits.md:1-8, 98-105, 205-262, 447-460, 462-547
  (the ruled text; the fold is `cmp` of the worktree's files against this copy after applying)
- rw design/agent-reports/arch-s6-stops-final/design/FOLLOWUPS.md:2807-2821 (S6-W3, new s6-preset-kit-save)
- rw crates/refugium-view/src/create/menu/mod.rs:36-48, 90-94 (rail titles, Continue label)
- rw crates/refugium-view/src/create/mod.rs:665-729, 1813-1817, 3102-3108, 3695-3697 (card clearing, same-card keep)

Critical 0 · Important 0 · Minor 0 · Nit 0 · STOP rulings 4 (STOP-4: 6 sub-points) · prior rulings changed 0

