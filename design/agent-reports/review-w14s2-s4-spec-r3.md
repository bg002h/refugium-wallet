**⚠** r3: 0C/9I/5M/1N

# S4 spec review r3 (final): design/SPEC_w14s2_s4_create.md at 175c2d8 (PR #69)

Reviewer: Sonnet, independent. Method: whole-spec read; case table per rule; advice lens on every
refusal/warning/lead; every probe row run through `scripts/s4-spec-gate.sh <probe file>` against the
installed `mr 0.1.0-alpha.1 (34e5a635)` (probe files in the reviewer scratch dir; the spec's own rows
not re-run, the brief says they are machine-checked: failures 1 = S4-M16).
Fold accounting: the r2 fold 3e3979e touched only L285 (pill unchosen), L690 (W84 item 4), L1139 and L1157
(tests). Every finding below is [pre-existing] unless tagged; none comes from 3e3979e (architect fold, model
and effort not stated in the repo). The fix text of each finding is an exact "anchor -> replacement" with no
choice left; none prints a command, so no command was owed a run. Where a fix needs a mr behaviour I ran it.

## IMPORTANT

### I-1 [pre-existing] Secondary heir "Not before" cannot be unticked: the spec is silent (Brian 2026-11-05)
Location: L349-351 (editor item 6), L360-361 (field table), L492-514 (gate), L1141 (s4_editor_field_refusals),
L1159 (mr-gui s4_editor_on_screen).
Failure: an implementer builds the one checkbox for every type. Unticking it on a Secondary heir path gives
a path with only a 65,535-block wait: U9's "not before" guarantee is lost and Warning B / gate item 7 / the W84
sentence all change meaning (a Secondary heir with a wait only is an ordinary early heir).
Fix (4 edits).
1. Anchor `6. **"Not before"**, a checkbox, then the pills "Blocks after Mint" and "Date (UTC)",
   then a field. The field and pills show while the box is ticked; the default pill is
   Blocks after Mint.`
   -> same text followed by: ` On a Secondary heir path the box is always ticked and cannot be unticked: it is drawn ticked and disabled, shows the not-allowed cursor and ignores clicks and the Space key, and the hint "A secondary heir's path always has a Not before." (hint role) stands under it. On every other type the box unticks as above.`
2. Anchor `Each number field takes a whole number written with or without commas.`
   -> `Each number field takes a whole number written with or without commas. An empty field on a Secondary heir path's Not before is refused with that row's Secondary heir refusal (for the Date pill, its Date refusal); the box cannot be unticked to avoid it.`
3. Anchor `4. "Spending path <j> of <refuge name>: <the field's refusal>" for the first path, in
   plane then path order, with a refusing field`
   -> `4. "Spending path <j> of <refuge name>: <the field's refusal>" for the first path, in
   plane then path order, with a refusing field (a Secondary heir path's Not before is always on, so its field is checked on every such path)`
4. Tests. Anchor `on a Secondary heir path 65,534 refused with its text |`
   -> `on a Secondary heir path 65,534 refused with its text, and an empty field refused; on a Secondary heir path the Not before box is ticked and unticking it changes nothing, on every other type it unticks |`
   and in the `mr-gui s4_editor_on_screen` row, anchor `S4-5: the editor's parts in order |` -> `S4-5: the editor's parts in order; a Secondary heir's Not before box drawn ticked and disabled with the not-allowed cursor and its hint |`.

### I-2 [pre-existing] A Decaying multisig's summary line states the wrong wait when the path's own wait is longer than the decay wait
Location: L406-408 (summary), vs L437-438 (phase 2's w is the larger) and L606.
Failure (run, probe P4): template `wsh(and_v(v:thresh(2,pk(@0),s:pk(@1),s:pk(@2),sln:older(52560)),older(65535)))`
mints, and mr prints both paths "409 days after each deposit". The spec's summary would read
"2 of Alice, Bob and Dave 65,535 blocks (about 409 days) after each deposit, then 1 of them once a coin has waited 52,560 blocks": the heir/co-signer
is told the one-key path opens at 52,560 blocks when it opens at 65,535. Reachable by ticking the wait box on a Decaying multisig (item 5 allows it) with a value above the decay wait.
Fix. Anchor `once a coin has waited <decay wait>". \`<when0>\` is the path's own \`<when>\`, so "any
time" when the path has no lock.`
-> `once a coin has waited <w1>". \`<when0>\` is the path's own \`<when>\`, so "any
time" when the path has no lock. \`<w1>\` is the second phase's wait of Warning A, the larger of the path's wait and the decay wait, written as \`<wait>\` is.`

### I-3 [pre-existing] Default seed letter rule can give two seeds one letter, against "Two seeds never share a letter"
Location: L550-551.
Failure: "starts on the first letter, from A, that no earlier seed has" looks only at seeds before it in S4-7 order
(mains in row order, then emergency seeds). Alice main = A, Alice emergency = B; back at step 2 add Carol and put her on a path:
Carol's main seed comes before Alice's emergency seed in the order, "no earlier seed has" B, so Carol defaults to B, which Alice's emergency seed already holds.
Two seeds on one letter: to mr they are one seed (L553), the key records of two seeds then fail mr's row-3 lead at Mint.
Fix. Anchor `Each seed starts on the first letter, from A, that no earlier
   seed has.` -> `A seed that has no letter yet starts on the first letter, from A, that no other seed on the card has; a seed that has a letter keeps it when other seeds appear or go.`

### I-4 [pre-existing] Inherited holder-facing texts still say "step 3" where the key records now live at step 4 (or are not covered)
Location: S4-7 L573-579 ("today's Cleared text"), S4-9 L667-674, S4-2 L122-130.
Failure: the spec renumbers only Mint's leads and step 5's intro. Three more shown texts are inherited unchanged
(SPEC_ui:4634-4643 and 5114): (a) the cleared-keys notice, "A change at step 1 cleared every key record at step 3: paste each again there."
and "A change cleared the key record of <seat names, by the current preset's names> at step 3 ..." shown at steps 1 and 2: in this entry
step 3 is Refuges and a step 3 change (adding a path that adds a seat, removing a refuge) also clears key fields, so the notice neither appears there nor
names the right step or seats; (b) Mint's gate reason "Mint waits for your answer about other cards (step 3)." sends the holder to Refuges;
(c) "Any change to steps 1 to 3 clears a Minted card" (SPEC_ui:5132) is silent about key edits, which are now step 4. The implementer must decide each.
Fix. Insert after the paragraph ending `**Key fields after a change** ... keeps every field.` (anchor: the last bullet
`  and adding or removing a path that adds or removes no seat.`) this paragraph:
`**Inherited texts for this entry.** Each step number below reads one more than today's text: the cleared-keys notice (at design/SPEC_ui_refugium_wallet.md:4634 "Cleared keys notice") says "at step 4" in both its texts, shows at steps 1, 2 and 3 (any change that clears a key field that held text, as S4-7 lists them) until step 4 is next opened, and names the seats by their S4-7 seat names; Mint's gate reason reads "Mint waits for your answer about other cards (step 4)."; a change at steps 1 to 4 clears a Minted card and a code 1 or 2 result (a key field edit included), and a change at step 4 keeps a result as today's step 3 does.`

### I-5 [pre-existing] The hot_cold_seed tick label leaves "<seed title>" undefined when more than one seed is affected
Location: L648-652.
Failure: the rule (L648) covers every seed that spends alone with no lock and is also a key of a multi-key path
(the Creator in "Everyday" + M2, and a Co-signer in a Vault's "<name> alone, any time" + a multisig in the same card). One tick sets one boolean for all of them, but the label names one seed;
the text does not say which (mr's refusal names only the first seat). The holder accepts risk on a seed the label does not name.
Fix. Anchor `- Its tick label is "I accept: <seed title> can spend alone at once, and is also one key of a multisig." (PROVISIONAL, Q12)`
-> `- Its tick label, for the one seed that the rule above names, is "I accept: <seed title> can spend alone at once, and is also one key of a multisig."; for two or more seeds it is "I accept: <seed titles, joined by ', ' with ' and ' before the last> can each spend alone at once, and each is also one key of a multisig." The seeds are those the rule above names, computed by the wallet from the paths (step 4's seed titles). (PROVISIONAL, Q12)`

### I-6 [pre-existing] Default refuge names can collide after a removal
Location: L239-240.
Failure: "<band>" for the first refuge of that band, then "<band> 2" ... is by position or by count added, not stated. Add Vault, Vault 2; remove "Vault"; add another: by position it is the second Vault refuge, "Vault 2", which a refuge already holds; name refusal 5 (L259) shows on a name the holder never typed.
Fix. Anchor `The default is the band's name for
  the first refuge of that band, then "<band> 2", "<band> 3", …` -> `The default is the first of "<band>", "<band> 2", "<band> 3", … that no refuge on the card is named`.

### I-7 [pre-existing] The removal notice is undefined for n = 0 and for two removals in a row
Location: L181-189.
Failure: removing a row that is on no path (the common case: "Add a person", then "Remove") gives "Removing New participant removed 0 spending path(s), from ." (empty refuge list). Two removals before step 3 is opened: one notice or two is not stated. "Removing X removed ..." is also false for a person who stays with Executor as their only role.
Fix. Anchor `  "Removing <row title> removed <n> spending path(s), from <refuge names joined by ', '>."
  The notice says "spending path" for n = 1 and "spending paths" otherwise.`
-> `  "Removing <row title> removed <n> spending path(s), from <refuge names joined by ', '>."
  The notice says "spending path" for n = 1 and "spending paths" otherwise. "<row title>" is the row title before the change. When the person stays with Executor as their only role the notice reads "<row title> is now only an executor, so <n> spending path(s) were removed, from <refuge names joined by ', '>." Nothing shows when n = 0. Each such change adds its own notice below the earlier ones, in the order made, and all go at the next change at step 3.`

### I-8 [pre-existing] Gate item 7 names one "<row title>" for a path that can let several heirs spend alone
Location: L508-511 vs L465 ("one warning per (heir, path)").
Failure: a Multisig needing 1 key of the Creator and two heirs, no lock: Warning B names each heir, gate item 7 has one "<row title>" slot, so the implementer picks which heir.
Fix. replace `(a path with no lock that lets
   an Heir spend alone, as Warning B reads "lets an Heir spend alone"; this matches mr's` with `(a path with no lock that lets
   an Heir spend alone, as Warning B reads "lets an Heir spend alone"; "<row title>" is the first such heir in step 2's order; this matches mr's`.

### I-9 [pre-existing] Step 5's pre-Mint "What Mint makes" card is preset-built and never specified for Build my own
Location: S4-9 L665-706 (only Minted's item 3 is rewritten); SPEC_ui:4739-4780.
Failure: today's card item 1 is "The preset's card title ... step 1's Lines" (Build my own has no preset), item 2's "Held by" and the first-word checks' "(<the row titles of the kits that hold L>)" list kits, and item 4 says "<k> kits" = "the number of step 2's rows". With multi-role people mr makes one kit per role (run: P5 and S4-M15 print one `kit` per role, helper included): a person who is Co-signer and Heir shows "Bob, Bob", and a card of 3 rows and 4 roles says "3 kits" while mr's notes have 4. The implementer must invent item 1.
Fix. Insert in S4-9, before `**Minted, item 3 "Who can spend, and when"**`:
`**Before Mint, "What Mint makes"** (at design/SPEC_ui_refugium_wallet.md:4739 "The summary before Mint") is built for this entry. Its item 1 is, for each refuge in plane order, the refuge name (body role, weight 600) and under it one body-role line per spending path, "Spending path <j>: <the path's summary>" (S4-5), with no dots. Its item 2 has one row per S4-7 seat, in seat order, with S4-7's seat names; "Held by" is the holder's one row title (never a list). The first-word checks read "Seed <L> (<holder's row title>): ..." and have one tick per distinct letter, as today. Item 4's <k> is the number of roles ticked over all rows (one kit per role, rows S4-M15, S4-M15b), "1 kit" when it is one. Item 5's Copy text has each refuge name and its path lines where it has the preset's title and spending lines. Items 3 and the rest are today's.`
and add to S4-12's new tests: `| s4_what_mint_makes | S4-9: item 1's refuge and path lines, a seat row's one holder, <k> counting roles ("3 kits" for Creator, Bob Heir, Dave Co-signer and Executor ticked on Dave: 4 kits) |`.

## MINOR / NIT (one line each; FOLLOWUPS entry text proposed)
- M1 s4-spec-r3-1 [pre-existing] L498-499 gate item 4 does not say which field of a path is reported when several refuse; say "in the editor's order (keys, decay wait, wait after each deposit, Not before)". Fails closed.
- M2 s4-spec-r3-2 [pre-existing] L676-679 and L361: "at least 455 days after the current block's time" while the check is 39,321,000 s = 455.1 days: a date 455.05 days out is refused with text that says it is fine; reachable only when Mint is days after step 3 (two unusual conditions). Say "at least 455 days and 2 hours".
- M3 s4-spec-r3-3 [pre-existing] L690-693 W84's "mr's epoch move line above says when": with two Not-before paths mr's single epoch move line (probe P1) names one pair of paths, not necessarily the heir's; text still true, wording only.
- M4 s4-spec-r3-4 [fold 3e3979e] L285 "or of roles at step 2": roles cannot change at step 2 while step 3's picker is open; the clause is dead.
- M5 s4-spec-r3-5 [pre-existing] L534 / L550: a Creator whose only path is an Emergency key gets no main-seed block and `creator=creator:<emergency letter>` (probe P2 mints). Undecided whether intended; file the case or add it to gate item 9.
- N1 s4-spec-r3-6 [pre-existing] L181-186 the notice says "Removing" for the Executor-only case; covered by I-7's fix, nit if I-7 is declined.

## Checked, no finding
- Request fields vs `CreateRequest`/probes: both deltas in one refuge (P1), height after + days older (Q1), date after + blocks/days older (Q2, Q3), Executor-only person (P5), out-of-ascending seat order across refuges (R1) all mint on the installed mr. A `multi(1,@0,@1)` heir with no lock is refused by mr "kit spends today" (P3): gate item 7's text matches.
- Dominance formula, tie rule, days encoding (388 d = 4259779), majority table, 457-day margin, seat derivation and the Vault template (S4-M01) re-derived by hand: correct.
- Brian 2026-11-05 role ruling, W84 (b) and I-1 rulings implemented as ruled.

0C / 9I / 5M / 1N
