# SPEC: Create steps 6 to 9, the ready note, the first-open explainer and the hover definitions (mr-gui)

Status: spec draft 1, 2026-11-21. Author: Claude Opus 5.5 (claude-opus-5-5). Branch `spec/create-6-9`, base rw
origin/main ae4f190. Machine gate: `scripts/spec-gate-create-6-9.sh design/SPEC_create_6_9.md` (what it checks and
does not check: its header and C9-22).

## C9-0 Status, base and scope

- **Why.** Brian 2026-11-21 ruled that Create steps 6 to 9, the first-open explainer and the hover definitions are v1
  (C:memory/v1-scope-screens-1121.md@f3746d9c7:L12). None is built. Create's finish moves to the last step with them
  (design/SPEC_screens_plan.md@ae4f190:L565).
- **Sources and cites.** A cite `FILE@COMMIT:Lnnn[-mmm]` is in this repository at ae4f190; `mr:` is in
  mnemonic-refugium (code at the pin 3815bb4e, design docs at master da1115c1); `C:` is in the coordinator;
  `CC:` is Coldcard's Edge firmware at 825ab7d (tag 2026-11-17T1904-v6.6.2X); `I:` is a board in the chosen-screens
  canvas (I:D7-entry-links.dc.html, I:HoverDefsRuledV2.dc.html). "UI" = design/SPEC_ui_refugium_wallet.md, "SP" =
  design/SPEC_screens_plan.md, "GR" = design/SPEC_grid.md, "W2" = design/SPEC_w2_mr_gui_sitting.md. Quoted spec
  and code text is in rows Q-n (C9-13), board text in rows B-n (C9-13); new holder-visible texts are T-CE and T-HD
  ids (C9-12; the explainer's texts are all board text); TRACE rows are `c69_` names (C9-17).
- **STOPs.** C9-18 lists STOP-1 to STOP-13. All are ruled in the architect's report C:agent-reports/architect-create-6-9.md
  (2026-11-21). STOP-1, 2, 5, 8, 10, 11, 12 and 13 stand as recommended. STOP-3, 4, 6, 7 and 9 stand with the folds F-1
  to F-6 of that report, which this spec carries. A `[STOP-n]` marker names the ruling in C9-18 that governs that text.
- **Not in this spec** (C9-19): step 6's kit payload plan and its ticks (design/SPEC_create_6_engrave.md, E-K1), a signer transport over USB, the Signers and Plates
  contents, the Recovery manual and glossary pages, the glossary holder-sentence pass for words other than "refuge",
  the calendar export, the hot wallet.

## C9-1 Journey: from step 5 to the dashboard

Two holders walk this. Both have a Minted card and a synced node.

**A preset holder** (for example `owner-heir`, rail of 9 steps, I:D7-entry-links.dc.html frame 3):

1. **Step 5 Plate plan.** Today Create stops here: the finish block (T-EN-01 and what Restore shows under it) is
   below the content, and the end note Q-5 says Create ends. New: the end note and the finish block leave step 5.
   The action bar's primary button reads "Continue to Engrave", and "Save as text file…" moves to a secondary
   button on its left (C9-3).
2. **Step 6 Engrave.** A list of every public plate of every kit, each with a tick (C9-4) `[STOP-1]`.
3. **Step 7 Closing sitting.** mr's closing checklist with a tick per item, then a spot-check of every public
   plate (C9-5) `[STOP-2]`. The preset card has no sitting, so there is no W2 closing check block.
4. **Step 8 Register signers.** One registration file for the wallet step 9 hands out, with ticks per seat (C9-6)
   `[STOP-3]`. After the first "Registered" tick the setup is live and steps 1 to 5 are read-only `[STOP-7]`. Steps 6,
   7 and 8 run in mr-gui where the card was minted (at v1 the `mr-sitting-stick`). The holder saves, opens the saved
   Create item in mr-gui on the online computer, and runs step 9 there. Step 8 asks for two saves: the copy that goes to the online computer, and a copy on a drive that never leaves the offline computer. If step 9 finds the epoch too close, it records nothing and shows the chain's tip; the holder opens the offline copy on the stick, types that tip at step 8 and registers the new wallet `[STOP-9]`.
5. **Step 9 First address.** The address, a tick against the signer, the ready note, the Watching block and "Open
   your Refugium" (C9-7, C9-8) `[STOP-4, STOP-8]`.
6. **Dashboard.** This Refugium's first dashboard open on this computer shows "How Refugium works" over it (C9-9).

**A Build my own holder** (rail of 10 steps):

1. **Step 5 Check and mint**, then **step 6 Backup kits.** Step 6 shows the built W2 closing check (W2-C-01 to
   W2-C-09), the spend-or-watch question (W2-W-01 to W2-W-06), the kits, and today the finish block. New: the finish
   block and the end note leave step 6. Its bar reads "Continue to Engrave", with "Save as text file…" to its left.
2. **Steps 7 Engrave, 8 Closing sitting, 9 Register signers, 10 First address.** These are the preset's steps 6 to
   9 with the same content. Step 8 also shows the W2 closing check block (C9-5 part 1).
3. **Dashboard**, as for the preset.

**Divergences**, each with its class:

| # | Where | Preset | Build my own | Class |
|---|---|---|---|---|
| D-1 | step numbers | 6 to 9 of 9 | 7 to 10 of 10 (the built 10-step rail, Q-8) | default: the built rails. The board draws only "step 9 of 9" (documentation only) |
| D-2 | closing sitting | no W2 block (no sitting, no phone wallet) | W2-12's closing check shown again (C9-5 part 1) | not our concern for the preset |
| D-3 | finish reason T-EN-03 | never applies (no phone wallet) | applies while the exchange is incomplete (W2-13, as built) | default (built) |
| D-4 | which wallet steps 8 and 9 serve | the card's one refuge | up to 8 refuges, chosen at step 8 `[STOP-4]` | question |
| D-5 | ms1 seed plates | made by their holders outside Refugium Wallet | engraved in the sitting (W1) | default: every seed plate is a letter-only row in step 6's Part 1 (design/SPEC_create_6_engrave.md E6-3 item 1, E-K2) |
| D-6 | root 1's label plate (W2-11) | none | listed at step 6 when added, with its tick optional (C9-4) | default |
| D-7 | a plate still `verified no` (W2-10) | none | W2-V-01 shown on steps 7 to 10 as at step 6. It is a warning, not a refusal | warning |
| D-8 | Restore-opened Refugium | has no Create steps. The explainer's first open applies the same way | same | not our concern |

## C9-2 Rulings applied, and the spec text each one affects

| Ruling | This spec | Spec text affected |
|---|---|---|
| v1 scope 11-21 (C:memory/v1-scope-screens-1121.md@f3746d9c7:L12) | all | SP-22 line Q-3; GR-26 lines Q-11, Q-12: errata E-C1, E-C2 |
| walk Q1, Q5, Q10 (b), Q11 (a) on D7 (B-1 to B-4) | C9-7, C9-8 | SP-4 item 3 (Q-2): erratum E-C3 |
| 11-17 Q7, explainer once and from the header (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L176) | C9-9 | GR-26 (Q-12): E-C2; SP-13 (Q-4): E-C4 |
| backlog 6 Q5 to Q12 (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L207-213) | C9-10 | GR-8.3 (Q-10): E-C5 `[STOP-10]` |
| refuge holder definition (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L218-221) | C9-10, T-GR-60, T-GR-61 | no spec text affected |
| M9, the signer check moves to registration (mr:design/DESIGN_refugium_os.md@da1115c1:L424-426) | C9-6 | UI §8 step 8 (Q-15): E-C6 `[STOP-3]` |
| architect rulings STOP-1 to STOP-13, folds F-1 to F-9 (C:agent-reports/architect-create-6-9.md) | C9-6, C9-7, C9-8, C9-18, C9-20 | UI §8 step 8 and step 9 (Q-15, Q-22): E-C6 |
| W1T ST-END-14 and the record-seat ruling (mr:design/SPEC_w1t_mr_sitting_tui.md@da1115c1:L2233-2235) | C9-6 | no spec text affected (this spec builds what that text needs) |

## C9-3 Common rules for steps 6 to 9

1. **Numbering.** "Step S" means preset step S and Build my own step S + 1, for S from 6 to 9. Kickers, rail discs
   and spoken forms follow the built rules: "CREATE A REFUGIUM · STEP <n> OF 9" for a preset, "CREATE A REFUGIUM · STEP <n> OF 10" for Build my own (UI §8.3
   "Numerals"; Q-8).
2. **Rail.** The rail's steps 6 to 9 (preset) or 7 to 10 (Build my own) lose the reason Q-6 and become reachable
   steps. A step opens when the step before it is done `[STOP-6]`. A locked step shows the built locked disc and,
   in the rail's reason line, T-CE-40 with `<step>` = the rail title of the first step before it that is not done.
   Statuses: each of steps 6 to 9 is **done** while its own "done" rule below holds and the step before it is done (the step
   before step 6 is done while a card is Minted and its card check, item 7, is ticked), so step 9 done means every step 1 to 9 is done. A step whose own rule holds
   but whose step before is not done is locked and shows no status but "needs attention"; its ticks and fields are kept. It **needs attention** while a step 7
   spot-check has found a misengraving (C9-5 part 3) or a step 8 registration is ticked "Refused" (C9-6). Steps 6 to 9
   carry no other status. The rail note (Q-9) is unchanged `[STOP-7]`.
3. **Action bar.** The built bar (UI §8.3 "The action bar"). Left: "Back to <the previous step's rail title>". Right
   on steps 6, 7 and 8: "Continue to <the next step's rail title>", enabled when this step is done, otherwise
   disabled with T-CE-40 as its reason, `<step>` being this step's title. On step 9 the right button is T-EN-01
   (C9-8). On the step before step 6 (preset step 5, Build my own step 6) the primary is "Continue to Engrave",
   enabled while a card is Minted and its card check (item 7) is ticked, with the reason "Mint the Refugium first."
   (T-CE-41) with no card, and with a card Save's own reason, else T-CE-56, while the card check is not ticked. "Save as text
   file…" moves to a secondary button on its left, keeping its gate and reason.
4. **Page head.** Each of steps 6 to 9 starts with the kicker, the page title and the intro (C9-4 to C9-7), in §5.2's
   roles. As the board draws for step 9 (B-5), the page title is the rail title.
5. **What leaves step 5 (preset) and step 6 (Build my own).** The end note Q-5, the closing line Q-7 (Build my own)
   and the finish block (Q-13) leave. Q-7 is replaced on Build my own's step 6 by T-CE-42. The to-do Q-14 becomes
   T-CE-43.
6. **Held inputs.** Every step reads the Minted card and kits that step 5 shows. A new Mint, or a change that
   clears the Minted card, clears every tick and field of steps 6 to 9 `[STOP-7]`. After step 8 makes the setup live,
   such a change cannot happen (C9-6 item 6).
7. **The card check, before engraving** (re-review 2026-11-26 I1, recommended option, owed to Brian's ruling). mr's
   card-check line (mr errata E101) says "before engraving: … if that check fails, engrave nothing". So the step
   before step 6 (preset step 5, Build my own step 6), with a Minted card whose closing checklist holds that line
   (the C9-5 item 3 row that starts with `mr_codec::guard::CARD_CHECK_HEAD`), shows under the kit cards: heading
   T-CE-54; mr's line, verbatim, as a selectable block (§5.5); mr's role table, the same lines as C9-5 item 3 cuts,
   as a selectable block; T-CE-53 when the line holds the re-mint check; and a tick labelled T-CE-55, its
   accessible name "<the line>, <T-CE-55>". Step 6 opens only once that tick is ticked (item 2; with no such
   line, as before), and "Continue to Engrave" waits with T-CE-56 (item 3). Unticking it locks step 6 again and
   keeps steps 6 to 9's ticks. The tick is held with steps 6 to 9's (item 6): a new Mint, or a change that clears
   the card, clears it; it is saved in the step record (C9-20 item 6, "card_checked"), a tick being work due like
   the others. Continue on a reopened item (C9-8 item 6, SL-11), and its question's step name, is the step
   before step 6 while the tick is not ticked. The closing step's row (C9-5 item 3) stays as the repeat after
   engraving. On a live setup (C9-6 item 6; also an item whose step record does not parse, or holds two, read as
   live) the card check counts as done: its tick shows ticked and cannot be pressed, its reason T-CE-25, like
   steps 1 to 5's other inputs, and the question's step name counts it as done too (re-review 2 M1).

## C9-4 Step 6 Engrave `[STOP-1]`

**Amended 2026-11-22 (E-K3, design/SPEC_create_6_engrave.md E6-13).** Items 1, 2, 4 and 5 below are replaced by design/SPEC_create_6_engrave.md E6-3 and E6-4; item 3 (the label plate) stands; the string titles of item 2 stay as step 7's block titles (E6-8 item 2).

1. **Head.** Title "Engrave" (B-6, the rail title). Intro T-CE-01.
2. **The list.** One group per kit, in the built kit-card order of step 5 (preset) or step 6 (Build my own). The
   group heading is the kit card's built title. Under it, one row per public plate of that kit, in the kit card's
   tile order: every tile of kind MR1 (the kit's copy of the card, one row per card string) and every tile of kind
   MK1. Tiles of kind MS1 are not listed (D-5). There is one row per string: for the MR1 tile, each card string i of n,
   titled "<kit title>, card string <i> of <n>"; for each MK1 tile, of seat @<s> (the seat its kit's `mk1 plates:` line names,
   crates/refugium-view/src/create/kits.rs@ae4f190:L133-150) and mark L, each mk1 string j of m of seat @<s>'s plate,
   titled "<kit title>, key <L>, string <j> of <m>". Seat @<s>'s plate is the value `api::record_plates` gives, called
   as `finish::held_inputs` calls it (crates/refugium-view/src/create/finish.rs@ae4f190:L53-69) on the Minted card and
   `finish_source.keys`, whose binding is `@<s>=`, with that `@<s>=` dropped and the rest split at spaces: an mk1 plate
   as given, or the plate `mk encode` mints for a `[fingerprint/path]xpub` record
   (mr:crates/mr-codec/src/api.rs@da1115c1:L276-317). Every seat has such a value: Mint needs a key record at every
   seat (crates/refugium-view/src/create/mod.rs@ae4f190:L3359-3361), a sitting seat's being the hand-back's `record`
   line (crates/refugium-view/src/create/sitting.rs@ae4f190:L1232-1252). If `api::record_plates` refuses, mr's panel
   shows in place of the list and step 6 is not done. `<kit title>` is the kit card's built title. A row's string never holds a space. A row shows the tile's kind
   mark and the row's title, then a tick box labelled T-CE-02. The tick's accessible name is "<the row's title>,
   <T-CE-02>".
3. **Root 1's label plate** (Build my own, W2-11). When it has been added, it is listed last in the Creator's group,
   with its tick and T-CE-03 beside it. Its tick does not count towards "done" (W2-11: "engraved last and can wait").
4. **Done** when every listed tick except the label plate's is ticked. Unticking a row whose step 7 spot-check block exists gives that row a new block
   with new ranges and empty fields (C9-5 item 4), as a misengraving does; ticking it again keeps the new block.
5. **Below the list:** T-CE-04 (hint role).

## C9-5 Step 7 Closing sitting `[STOP-2]`

**What is built today** (W2-12, W2-13; Build my own only): when Mint gives a card, step 5 writes the closing file
I8 and shows W2-C-01 and W2-C-02 with "Read the closing result". Reading I9 shows W2-C-03 to W2-C-09. W2-C-05 leads
to the spend-or-watch question. W2-C-01 stays on steps 5 and 6 while no result is read (Q-16). The exchange is
complete as Q-17 says, and Create's finish waits for it (T-EN-03). The preset has none of this.

**What step 7 adds:**

1. **Head.** Title "Closing sitting". Intro T-CE-05.
2. **Part 1, the wallet check** (Build my own only). The same block W2-12 shows on step 6, with its texts and actions
   ("Read the closing result", "Write the closing file again"), in its current state. A result read here is the same
   result as on step 6 (one result per card).
3. **Part 2, mr's closing checklist.** Heading T-CE-06. One row per line of the closing checklist the built step 5
   shows under "Show the closing checklist": each line that follows mr's line `closing checklist:` and starts with
   `  - `, shown without that prefix, verbatim, except each signer-screen line: a line that starts `before the first deposit to ` and holds `'s policy on a signer and check its first `. Steps 8 and 9 do that (T-CE-27 is its tick), so it is no row, and when one was left out T-CE-52 shows under the rows (hint role). mr's card-check row (mr errata E101: the row that starts with `mr_codec::guard::CARD_CHECK_HEAD`) shows, beside its line, mr's role table verbatim: the lines of the Mint's stdout from the first one that starts `role table (` through the one that starts `from now on, in the stored numbering` (none when either is missing). The end line is included on purpose: it is mr's stored `--keys` line, and it tells the reader the numbering (stored `@i`) the table's lines use; mr's design/FIX_seat_swap_verify_step.md §10 stops before it, and the FOLLOWUP's "up to" is read as "through". The table shows beside the row since the row's first-create check reads that table and step 5's kit cards hold only the lines from the first `kit ` line on. Item 7 of C9-3 shows the same line, table and note before engraving; this row is the repeat after it. When the row holds the re-mint check (`mr verify MR1_CARD --network <net> --digest KIT_DIGEST`; a `--root` run's row does not), T-CE-53 shows under the table: the check runs on the offline computer, before engraving (C9-3 item 7) and again here, MR1_CARD typed from the steel here and KIT_DIGEST from the kit sheet of the lost card (made before this Mint), never the digest this Mint printed, and the row is ticked by hand like the others (FOLLOWUP rw-mrgui-card-check-row). Each row has a tick box labelled T-CE-07. The tick's accessible name is
   "<the line>, <T-CE-07>". The row is a selectable block (§5.5). For Build my own, each W2-V-01 warning (a plate
   still `verified no`) shows above Part 2 with its three actions, as at step 6 (D-7).
4. **Part 3, the plate spot-check** (UI §8 step 7 "Checks outside the Sitting image", Q-18; amended by E-K5: one block per string of each step 6 card, titles and the one-character clear as design/SPEC_create_6_engrave.md E6-8). Heading T-CE-08, lead
   T-CE-09. One block per row of step 6's list (label plate included when listed). For each row, Refugium Wallet
   picks two ranges of 4 characters from the row's string's data part (the characters after its last `1`), not
   overlapping, chosen at random when step 7 first opens for this card, and kept until the card changes. Positions
   are counted from the string's first character, 1-based. `<plate title>` in T-CE-10 and T-CE-14 to T-CE-16 is the
   row's title (C9-4 item 2). Each range has a field labelled T-CE-10. Matching: the typed text with spaces removed,
   lower-cased, equal to the range's characters. On a match the field shows the built check icon and T-CE-11.
   - **First mismatch** of a range: T-CE-12 under the field, and the field stays editable.
   - **Second mismatch** of the same range: T-CE-13 and a field labelled T-CE-14 for the whole string. The typed
     text (spaces removed, lower-cased) is compared with the row's string character by character, and a length
     difference counts as differing characters. 0 differing: the row's block shows T-CE-11. Exactly 1: T-CE-15, the
     row's step 6 tick is cleared, step 6 and step 7 need attention, and that row's block is reset with new ranges.
     2 or more: T-CE-16, and the block stays as it is. The holder can type it again.
   - **Done** for Part 3 when every row's block shows T-CE-11.
5. **Done** for step 7 when every Part 2 tick is ticked, Part 3 is done and, for Build my own, the exchange is
   complete (Q-17).

## C9-6 Step 8 Register signers `[STOP-3]`

1. **Head.** Title "Register signers". Intro T-CE-17.
2. **The wallet.** Line T-CE-18. `<WALLET>` is wallet (k, e) (C9-7 item 2) in SP-9's built form "<R>, <E>"
   (`ReceiveCall.name`), `<NAME>` is the registration name. The name is the set id's first 8 characters, then
   `-r<k>e<e>s0` with `<k>` the refuge and `<e>` the epoch in decimal (UI §4.3: letters, digits, `-` and `_`, at most
   30 characters).
3. **The file.** Button T-CE-19. It saves, from the Minted card this Create item holds and with no node call, with the built save dialog (its folder memory and replace question), the
   wallet's BIP 388 policy as mr-codec's `api::member_policy` gives it (C9-20 item 7), called on a `mr_codec::par::STACK_BYTES`
   thread with the card, as `keys.keys` the plates and as `seat_checks` the seat checks (each through
   `seatcheck::parse`) that `finish::held_inputs` gives for `finish_source`
   (crates/refugium-view/src/create/finish.rs@ae4f190:L26-69: `api::record_plates`' plates of the Minted card and
   `finish_source.keys`, and the Mint's `--seat-check` values of this set), never `finish_source.keys` itself
   (`mr member --as policy` refuses a seat's key record, and a plate no seat check ties; a refusal of
   `api::record_plates` is mr refusing, below), shape k (`None` for 0), epoch e, slot 0 and the tip
   e was computed at (item 8), with `guards.min_lead` 180, every guard consent false (`open_slot`, `accept_clamped`,
   `reorder_slot`, `lockup_slot`, `lockup_no_window`, `accept_deadline`, `beyond_horizon`), `tip.accept_tip` false and
   every other field at its default, as SP-9's request has them
   (crates/refugium-view/src/balance/receive.rs@ae4f190:L219-250). Its desc_template and keys_info fill the Coldcard file form {"name": <NAME>,
   "desc_template": …, "keys_info": […]} (CC:shared/wallet.py@825ab7d:L541-547). The default file name is
   `<NAME>.json`. After a save, T-CE-20 names the path. When mr refuses, mr's panel shows under the button and no file
   is written. The build fact-checks the file form (C9-20 item 3).
   3a. Step 8 runs in mr-gui where the card was minted (at v1 the `mr-sitting-stick`, STOP-9). The file goes from that
   computer to each signer's microSD card and never passes through the online computer.
   3b. **The offline copy.** When step 8 opens on a Create item that was not minted in this session (it was opened
   from a save), the tick T-CE-47 shows above T-CE-19, unticked, and T-CE-19 is disabled with T-CE-50 as its reason
   until it is ticked. The tick is not saved. On an item minted in this session there is no tick.
   3c. **Two saves.** Once every seat is "Registered", T-CE-51 shows under the rows (hint role).
4. **One row per seat** of that wallet, in seat order: the seat's name as the built glance card shows it, its holder
   ("Held by"), then two radios, T-CE-21 and T-CE-22, with none chosen at first. "Refused" shows T-CE-23 under the
   row and makes step 8 need attention. A seat a typed key record fills (no seed in Refugium's sitting) has the same
   row.
5. **Seats line.** While a seat is not "Registered", T-CE-24 shows under the rows.
6. **Live.** The first "Registered" makes the setup live (UI §8.2, Q-19): steps 1 to 5 (preset) or 1 to 6 (Build my
   own) become read-only. Their fields are disabled, with T-CE-25 shown once at the top of each of those pages. Mint
   is disabled with T-CE-25 as its reason `[STOP-7]`. Live, once set, stays: a radio changed back does not end it.
7. **Done** when every seat is "Registered".
8. **e.** When step 8 first opens for this card, it computes e = `api::first_receivable_epoch` for shape k (`None` for
   0) at the Mint's tip (the Mint replay record's) with `min_lead` 180, and keeps e with that tip (C9-20 item 6). It
   computes e again only when the refuge changes (at the kept tip) or a tip is typed here. Under the rows, the fields
   T-CE-45 and T-CE-46 (digits only) and the button T-CE-48 take the tip First address shows (T-CE-44). A tip whose
   height or median time is below the kept tip's is refused with T-CE-49 under the fields, and e is kept. When e
   changes, every seat's radio is cleared, step 8 is not done, and T-CE-18 names the new wallet and its name; the live
   lock stays. When e changes, T-CE-27 is cleared, step 9 is not done, the step record's "first_address" is false
   (C9-20 item 6), and step 9 shows no address until T-CE-26 runs again on the new e. The tip fields and T-CE-48 show
   only while item 3b does not hold T-CE-19 back (the item was minted in this session, or T-CE-47 is ticked). When mr
   answers no epoch or refuses, step 8 shows mr's answer and panel, and T-CE-19 is disabled with
   mr's line as its reason, except that when the answer is to a tip typed at T-CE-48, e, the kept tip and the rows stay as they were and mr's answer and panel show under the fields.

## C9-7 Step 9 First address `[STOP-4]`

1. **Head.** Title "First address" (B-5). Intro T-CE-31 `[STOP-4]`.
2. **The wallet.** Step 8 fixes it: refuge k (preset k = 0; Build my own with more than one refuge chooses at step 8,
   one radio per refuge in shape order, refuge 0 chosen at first; choosing again clears step 8's rows; the radios are
   disabled once the setup is live) at epoch e (C9-6 item 8), slot 0. Step 9 hands out on (k, e) only. Its job (item 3)
   first asks `api::first_receivable_epoch` for shape k at the online tip with `min_lead` 180. An answer after e means e
   is too close: step 9 shows mr's panel and T-CE-44 with that tip's height and median time (`<H>` the height and `<T>` the median time in Unix
   seconds, both as digits only, exactly as T-CE-45 and T-CE-46 take them), shows no address, is not
   done, and records nothing in the Create item `[STOP-4, STOP-9]`. An answer of e or before goes on. No epoch, or a
   refusal, shows mr's answer and panel, and step 9 is not done.
3. **The address.** Button T-CE-26 runs the first-address job (C9-20 item 8), a node job whose mr calls run on a
   `mr_codec::par::STACK_BYTES` thread: `getblockchaininfo` (the tip); item 2's `api::first_receivable_epoch` at that
   tip; `api::export` of the Minted card and its keys (`finish_source`, as the finish gives them to Restore) at that tip;
   `deriveaddresses` of wallet (k, e)'s receive descriptor (SP-2's `wallet_descriptor`) for index 0, naming no node
   wallet (none exists before the finish); then `api::address` with `epoch` e, `slot` 0, `shape` k (`None` for 0),
   `index` 0, `change` false, that tip, `guards.min_lead` 180 and `guards.accept_deadline` false (SP-9's request). The
   address shows only when mr's value equals Core's (SP-9's Ready); otherwise SP-9's T-RH-05 (they disagree) or T-RH-06
   (no descriptor for (k, e)) or mr's refusal shows, with SP-9's amber lines and mr's panel with every line it printed.
   The address shows in the built read-only box, with T-CE-32 under it. Under them is a tick box T-CE-27. "Copy" is disabled with reason T-CE-28 until the tick is ticked (UI §8 step 9:
   "the on-screen text and Copy unlock only then"; here only Copy waits) `[STOP-4]`. The clipboard rule is the built
   one (excluded from history, cleared after 60 seconds).
4. **The limits.** mr's panel shows them. No new composed sentence `[STOP-5: calendar]`.
5. **Done** when the tick is ticked and step 8 is done (C9-3 item 2). A seat set "Refused" after this makes step 9 not done and keeps the tick; only a new e clears it (C9-6 item 8).

## C9-8 The ready note and the finish `[STOP-8]`

1. **Order on step 9** (B-5, B-8, B-9): the body (C9-7), then the ready note, then the Watching block, then the action
   bar with "Back to Register signers" and T-EN-01.
2. **The finish's run.** SP-4 item 3's run (record_plates, Restore's Check, then step 6's run, with its texts, actions
   and failure paths) starts by itself, once per opening of the item in this window, at the first moment when step 9
   is done and SP-4 item 3's enabling conditions hold: when the tick is ticked, when the item opens with step 9 done,
   or when the conditions come to hold. After it has started, only its own actions (Try again, Retry, Check again)
   start it again. A step becoming not done does not stop the run or start it again; the ready note and T-EN-01 follow step 9 done (items 3 and 4). While step 9 is not done, T-EN-01 is disabled with T-CE-40 (`<step>` = 'First address'). When step 9 is done and the conditions do not hold, T-EN-01's first applicable reason shows on the bar. The run's output is the Watching block: Restore
   step 6's built lines for its state (B-9). Its failure states show their actions (Try again, Retry, Check again) in
   the block, as built.
3. **The ready note** (B-8): a notice with the built check icon in `ice`, title T-CE-29 and line T-CE-30. It shows
   while every step 1 to 9 is done and the run is at Watching.
4. **T-EN-01** "Open your Refugium" is enabled exactly while the ready note shows. It opens the dashboard and starts a
   Recheck balance read there (SP-4 item 1). The first open then shows the explainer (C9-9).
5. **The rest of SP-4 item 3 is unchanged**: Restore given these inputs is not Restore input for save-load, Restore's
   steps 2 to 4 show them read-only with T-EN-04, T-EN-05 for 'Checked, not every seat tied', and "Watch this
   Refugium" disabled while the finish holds the inputs.
6. **Receive waits** `[STOP-7]`. While the Create item open in this window, or an item of the save file open in this
   window that holds a Create draft and the watched Refugium's card text (found as `receive_warnings` finds them,
   crates/refugium-view/src/balance/receive.rs@ae4f190:L108-147), has step 9 not done, every hand-out on that Refugium
   (Receive here, the sidebar Receive, Move forward's target) is disabled. Its reason is T-CE-40 with `<step>` =
   'First address'. An item with no step record (C9-20 item 6; every file saved before this build) counts as step 9
   not done, and its Continue opens the first of steps 6 to 9 that is not done (Engrave, for such an item). The rule
   holds while step 9 is not done (C9-3 item 2), also when an earlier step becomes not done after step 9 was done; for a saved item it reads the step record's "done" flags (C9-20 item 6). The wait is per card. Steps 8 and 9 serve one wallet (C9-7 item 2); once its step 9 is done (with its check run in
   memory while its Create item is open, Astra Q10), every hand-out on the card is released, its other refuges and later
   epochs included. Those wallets are neither registered at step 8 nor checked at step 9; each of their hand-outs runs
   Receive's own comparison of Core's address with mr's. A per-wallet gate is UI §7 Receive's "Register this member",
   not built yet (architect-rw241-i1-1204).

## C9-9 The first-open explainer "How Refugium works"

1. **Form** (B-10 to B-14). A modal dialog over the dashboard with the built scrim. Title "How Refugium works" and a
   close button at the top right (an × icon, accessible name "Close", T-NV-02). Below them comes the three-panel intro
   (walk intro, Brian 2026-11-22, replacing the one T-NV-01 of STOP-11): three equal panels side by side, all shown at
   once (canvas C3d ruling 1, 2026-11-25; the one-panel-at-a-time stepper is gone), each a rounded card with a short
   title, one sentence and a drawing (`crates/mr-gui-ui/ui/intro.slint` `IntroPanels`, `IntroPanel`). There is no step mark, no Skip,
   Back, Next or Done, and no arrow-key navigation. The dialog is 980 px wide (`crates/mr-gui-ui/ui/help.slint:419`). Then come three buttons in a row, "Finding your way", "Recovery manual" and "Glossary" `[STOP-12]`, a 1 px
   `line` separator, then the sliders icon and the line B-14, shown always, whether definitions are on or off.
2. **Shown by itself** once, on the Start screen, the first time the app launches on this computer (`intro_seen` in
   `app-settings`, C9-11; never in a `.refugium` file); it is recorded as shown when it opens. The dashboard
   no longer shows it by itself (walk intro). Start has a "How Refugium works" button that opens it at any
   time.
3. **From the header.** The dashboard's "How Refugium works" button opens it at any time. Route::Tour's page (SP-13's
   T-NV-01 page) is replaced by this modal.
4. **Keyboard and focus.** Focus moves to Close (the × button) when it opens (`crates/mr-gui-ui/ui/help.slint:420`), and Tab cycles
   inside the modal: Close, Finding your way, Recovery manual, Glossary. Close or Esc closes it. Focus then returns to the
   button it opened from (the dashboard's or Start's "How Refugium works"); after the automatic showing it goes to
   Start's first action, "Create a Refugium". Each panel has the accessible name of its title, "<title>" (a group; `crates/mr-gui-ui/ui/intro.slint`
   `IntroPanel`), and each drawing an accessible name of its own.
5. **Its buttons.** "Finding your way" closes the modal and opens the built page. That page's Close and Esc return to
   the dashboard with the modal open again (SP-13: "return to where it was opened from"). "Recovery manual" and
   "Glossary" open their T-NV-01 pages, whose Close and Esc return the same way.

## C9-10 Hover definitions and "Help while you learn" `[STOP-10]`

1. **Which words** (B-15). Only "refuge" in v1. Its underline goes on the first occurrence on a screen, and never
   inside a button, tag or hover card. The grid's panel heading T-GR-01 ("refuges") carries it on the dashboard
   (GR-8.3). Where else it goes is `[STOP-10]`. Every other word gets no underline and no card (B-16).
2. **The word's looks** (B-17 to B-19). At rest it has a dotted underline in its own text colour. With the pointer on
   it, it has a solid `ice` underline, the hover shade and a 44 px hit area. With keyboard focus it has the 2 px focus
   ring and its card opens at once. It is a Tab stop. Its accessible role is `button`, its name the word, and its
   description T-GR-60.
3. **The card** (B-20). Eyebrow T-HD-01, then the word in bold ("refuge"), then T-GR-60. The More button T-GR-62
   (with a chevron) adds T-GR-61 below and then reads T-GR-63. Then the source line T-GR-64, a 1 px separator, and the
   link T-GR-65 with the sliders icon. The card opens below the word with its point aimed at the word, or above it
   when there is no room below, with no animation (B-21). It opens on pointer rest after 500 ms (author) or at once on
   focus. It closes on Esc (focus stays on the word), on Tab away, or when the pointer leaves both the word and the card
   (B-22). With More open the card is a dialog: focus can enter it, and it stays open while the pointer or focus is
   inside it. At most one card shows.
4. **The link** T-GR-65 opens Settings with keyboard focus on the switch (B-23).
5. **Settings** (the rail's Settings, which replaces SP-13's T-NV-01 page; B-24 to B-28). Kicker "SETTINGS", title
   "Settings". One card holds the heading "Help while you learn", a row with the label "Show definitions of Refugium
   words", its description B-26 and a switch whose state text reads "On" or "Off" beside it, then the line B-27 (hint
   role), then the built rows "Recovery manual" and "Glossary" (a chevron drawn at the right; G5-N7), each opening its T-NV-01 page. T-NV-01 and the
   page's Close button leave Settings. Esc returns to the dashboard (rail target, SP-13). The default is On.
6. **Turning it off** (B-29 to B-33). Each time the switch goes from On to Off, it shows Off and the modal opens at
   once: title "Definitions are off", body B-30, bold line "To turn them back on", then the numbered steps B-31 and
   B-32, then the buttons "Turn them back on" (secondary) and "Keep them off" (primary, focused). Enter or Esc means
   "Keep them off": it closes the modal and focus returns to the switch. "Turn them back on" sets the switch to On and
   closes the modal. Turning the switch on shows nothing.
7. **Off** means no underline, no card and no Tab stop on any word.
8. **T-FW-05 changes** to T-HD-02 (Finding your way's Settings item, which is now not the whole truth).

## C9-11 Local settings

One file, `app-settings`, in the app-data folder (`config_dir`, beside `grid-settings`). It is written as SL-2 writes
(`.tmp`, flush, rename), and a failure is silent (a convenience, as GR-21 item 6). The content is UTF-8 JSON,
{"v":1,"definitions":true|false,"explained":["<hex>",...]}. An "explained" entry is SHA-256("refugium-explained\n" ||
the set id as mr prints it), lowercase hex, so the file names no set id in clear. A file that does not parse is read
as {"v":1,"definitions":true,"explained":[]} and is replaced at the next write. Nothing of it goes into a save file, a
plate or a backup (backlog 6 Q9). Its folder is the one the grid's settings use, so `mr_gui::grid_round::set_settings_dir`
sets it for tests too; with no folder (`set_settings_dir(None)`) the file is kept in memory and never written.
`mr_gui::app_settings::mark_explained(set_id)` records a set id as explained: the explainer's opening calls it, and
tests call it to open a dashboard with no explainer.

## C9-12 Texts (every new or changed holder-visible text)

| Id | Where | Text | Source |
|---|---|---|---|
| T-CE-01 | step 6 intro | Replaced by T-KE-01 (design/SPEC_create_6_engrave.md, E-K4). | author |
| T-CE-02 | step 6 tick | Engraved | author |
| T-CE-03 | step 6, label plate | Optional: it can be engraved later. | author, from W2-11 |
| T-CE-04 | step 6, under the list | Removed (E-K4): T-KE-02 and T-KE-03 take its place. | author |
| T-CE-05 | step 7 intro | Check every plate before the first deposit: do each item of mr's closing checklist on your offline computer and tick it, then type back a few characters from each plate. | author |
| T-CE-06 | step 7 part 2 heading | mr's closing checklist | author |
| T-CE-07 | step 7 part 2 tick | Done | author |
| T-CE-08 | step 7 part 3 heading | Read back each plate | author |
| T-CE-09 | step 7 part 3 lead | Read these characters from the steel, not from this screen. Refugium Wallet made these plates, so this reveals nothing new. | author, from UI §8 step 7 |
| T-CE-10 | step 7 part 3 field | <plate title>: characters <A> to <B> | author |
| T-CE-11 | step 7 part 3, match | Matches the plate Refugium Wallet made. | author |
| T-CE-12 | step 7 part 3, first mismatch | These characters differ from the plate Refugium Wallet made. Read them again from the steel. | author, from UI §8 step 7 |
| T-CE-13 | step 7 part 3, second mismatch | They still differ. Type the whole plate as it is on the steel. | author |
| T-CE-14 | step 7 part 3, whole-plate field | <plate title>, the whole plate | author |
| T-CE-15 | step 7 part 3, one character | One character differs: <plate title> is misengraved. Destroy it, engrave it again, tick it again at Engrave, then check it here again. | author, from UI §8 step 7 |
| T-CE-16 | step 7 part 3, two or more | <N> characters differ from the plate Refugium Wallet made. Check that this is <plate title>, then type it again. Make no deposit until every plate matches. | author |
| T-CE-17 | step 8 intro | Register this Refugium's first deposit wallet on each signer, so that each signer checks its own key before any deposit. | author, from mr ST-END-14 |
| T-CE-18 | step 8 wallet line | Wallet: <WALLET>. Its name on each signer: <NAME>. | author |
| T-CE-19 | step 8 button | Save the registration file… | author |
| T-CE-20 | step 8 after a save | Saved to <path>. From this computer, copy it to each signer's microSD card and import it on the signer. | author |
| T-CE-21 | step 8 seat radio | Registered | author |
| T-CE-22 | step 8 seat radio | Refused | author |
| T-CE-23 | step 8 refused | The signer refused it. If it says "missing in descriptor" or "wrong pubkey", this signer's seed or passphrase is not the one this seat was made with: load the right seed with its passphrase on a new or empty signer, and not on this one unless its own seed is backed up, check the fingerprint on the Coldcard's main screen, then register again. If it says "wrong chain", turn on Danger Zone > Testnet Mode (Testnet4 on signet), then register again. If it says a wallet with this name already exists, delete that wallet on the signer, then import this file again. Make no deposit until every seat is registered. | author, from mr ST-END-14 and Coldcard's messages (C9-15 item 7) |
| T-CE-24 | step 8 seats line | No address is offered until every seat is registered: each signer checks its own key only. | author, from UI §8 step 8 |
| T-CE-25 | steps 1 to 5 once live | This setup is live: a signer has registered it, so it can no longer change. To change it, make a new setup and move to it. | author, from UI §8.2 |
| T-CE-26 | step 9 button | Show the first address | author |
| T-CE-27 | step 9 tick | My signer shows this same address | author `[STOP-4]` |
| T-CE-28 | step 9 Copy reason | Copy waits until your signer shows this same address. | author |
| T-CE-29 | ready note title | Your Refugium is ready | B-8 |
| T-CE-30 | ready note line | Every step is done. The dashboard shows where your bitcoin rests and what needs you next. | B-8 |
| T-CE-31 | step 9 intro | The first deposit address of this Refugium, shown on a registered signer and checked against this screen. | B-7, changed (F-3) |
| T-CE-32 | step 9, under the address | On your signer: Address Explorer, then <NAME>. Its first address (index 0) must be this one. | author (r1 I-9) |
| T-CE-44 | step 9, epoch too close | This wallet's first deadline is now too close to hand out an address: the chain is at height <H>, median time <T>. On the offline computer, open the copy you kept there, type this height and time at Register signers, and register the new wallet on every signer. | author (r1 C-1) |
| T-CE-45 | step 8 tip field | Height from First address | author (r1 C-1) |
| T-CE-46 | step 8 tip field | Median time from First address | author (r1 C-1) |
| T-CE-47 | step 8 offline-copy tick | I opened the copy that never left this offline computer | author (r1 C-1) |
| T-CE-48 | step 8 tip button | Use this tip | author (r1 C-1) |
| T-CE-49 | step 8 tip refused | This tip is older than the one this wallet was worked out at. Type the height and time First address shows. | author (r1 C-1) |
| T-CE-50 | step 8 file button reason | Tick that this is the copy that never left this computer. | author (r1 C-1) |
| T-CE-51 | step 8 once every seat is registered | Save this work twice: one copy for the online computer, and one on a drive that never leaves this offline computer. If First address sends you back, open the second one here. | author (r1 C-1) |
| T-CE-52 | step 7 part 2, under the rows | mr's line about registering on a signer and checking its first address is not listed: Register signers and First address do it. | author |
| T-CE-53 | step 5 (C9-3 item 7) and step 7 part 2, beside mr's card check (off `--root`) | Do this check on the offline computer before you engrave any plate, and again at the closing step once every plate is engraved: if you made this card again because one was lost, run the `mr verify` command above there, with MR1_CARD this Mint's card (now, as this screen or the saved file shows it; at the closing step, from the steel) and KIT_DIGEST from the kit sheet of the lost card, made before this Mint, never the digest this Mint printed; otherwise, read mr's role table above against your plan. | author (FOLLOWUP rw-mrgui-card-check-row; re-review 2026-11-26) |
| T-CE-54 | step 5, the card check's heading (C9-3 item 7) | Check the card before engraving | author |
| T-CE-55 | step 5, the card check's tick (C9-3 item 7) | I did this check before engraving | author |
| T-CE-56 | step 5, "Continue to Engrave" while the card check is not ticked (C9-3 item 3) | Do the card check above first: engrave nothing until it passes. | author |
| T-CE-40 | locked step and disabled Continue | Finish <step> first. | author |
| T-CE-41 | "Continue to Engrave" disabled | Mint the Refugium first. | author |
| T-CE-42 | Build my own step 6, in place of Q-7 | Next: engrave each plate, check each kit, register your signers and show the first address. Each is a step of its own, in the rail. | author |
| T-CE-43 | the to-do, in place of Q-14 | Engrave the Refugium plate and each kit's plates (Engrave), and do every item of the closing checklist (Closing sitting). | author |
| T-HD-01 | definition card eyebrow | DEFINITION | B-20 |
| T-HD-02 | T-FW-05, changed | Settings. This computer's settings: Help while you learn, and rows for the Recovery manual and the glossary. | author, from T-FW-05 |

The board texts used as they stand (B-rows): "Engrave" and "First address" as titles; B-10 to B-14 and
B-24 to B-33. B-7 is used changed, as T-CE-31. T-GR-60 to T-GR-65 keep their GR-18 texts. Every author text is logged for the wording walk.

## C9-13 Quote rows

Spec and code text this spec quotes (the gate finds each, whitespace-normalised, in its cited lines):

| Id | Cite | Quote |
|---|---|---|
| Q-1 | design/SPEC_ui_refugium_wallet.md@ae4f190:L4270 | A queue of the public plates: each kit's copy of the card and the mk1 plates |
| Q-2 | design/SPEC_screens_plan.md@ae4f190:L97 | Create step 9 when steps 6 to 9 are built, SP-22 |
| Q-3 | design/SPEC_screens_plan.md@ae4f190:L565 | Create steps 6-9; Create's finish moves to step 9 with them (SP-4 item 3). |
| Q-4 | design/SPEC_screens_plan.md@ae4f190:L190 | Each is replaced by its own content when its spec is built. |
| Q-5 | crates/refugium-view/src/create/texts.rs@ae4f190:L627-628 | Create ends here in this version: engraving, the closing sitting, \ |
| Q-6 | crates/refugium-view/src/create/texts.rs@ae4f190:L14-15 | Engraving, the closing sitting, signer registration and the \ |
| Q-7 | crates/refugium-view/src/create/menu/mod.rs@ae4f190:L95 | Next, on the offline computer: engrave each plate, check each kit with `mr verify`, then hand each person their kit. |
| Q-8 | crates/refugium-view/src/create/mod.rs@ae4f190:L3519-3522 | Entry::Preset => (9u8, 6u8), |
| Q-9 | design/SPEC_ui_refugium_wallet.md@ae4f190:L4444 | Go back to any step you have reached: what you entered is kept, also through Back to start, until you close Refugium Wallet. |
| Q-10 | design/SPEC_grid.md@ae4f190:L149 | Not built with this spec: the ruling puts the glossary holder-sentence pass before any underline ships |
| Q-11 | design/SPEC_grid.md@ae4f190:L609 | The definitions underline and cards (GR-8.3): built with the glossary holder-sentence pass and the Settings screen. |
| Q-12 | design/SPEC_grid.md@ae4f190:L610 | The three-panel explainer's automatic first show (11-17 Q7): with the tour |
| Q-13 | crates/mr-gui/ui/round/create.slint@ae4f190:L2827-2830 | component FinishBlock inherits VerticalLayout { |
| Q-14 | crates/refugium-view/src/create/texts.rs@ae4f190:L503 | Engrave the Refugium plate and each kit's plates, and do every item of the closing checklist: step 5 shows both. |
| Q-15 | design/SPEC_ui_refugium_wallet.md@ae4f190:L4272 | Step 8 makes the setup **live** (§8.2). |
| Q-16 | design/SPEC_w2_mr_gui_sitting.md@ae4f190:L534 | while none is read, W2-C-01 stays on steps 5 and 6. |
| Q-17 | design/SPEC_w2_mr_gui_sitting.md@ae4f190:L551-554 | Create's finish (SPEC_screens_plan SP-4 item 3) waits for it. |
| Q-18 | design/SPEC_ui_refugium_wallet.md@ae4f190:L4271 | it is the one check of a public plate that a bad Sitting image cannot answer |
| Q-19 | design/SPEC_ui_refugium_wallet.md@ae4f190:L4334-4336 | A setup becomes live at its first registration in step 8 or later |
| Q-20 | design/SPEC_ui_refugium_wallet.md@ae4f190:L4317-4319 | so the holders' sittings mr requires before the first deposit cannot be skipped |
| Q-21 | design/SPEC_ui_refugium_wallet.md@ae4f190:L4364-4374 | This round has no SeedHammer fork, Sitting image or signer transport, |
| Q-22 | design/SPEC_ui_refugium_wallet.md@ae4f190:L4273 | ticked against the check sheet; the on-screen text and Copy unlock only then |
| Q-23 | mr:design/SPEC_w1t_mr_sitting_tui.md@da1115c1:L1311 | from mr-gui, register this Refugium wallet on the Coldcard, with its Skip Checks setting off |
| Q-24 | mr:design/DESIGN_refugium_os.md@da1115c1:L424-426 | required before the first address is |
| Q-25 | CC:shared/wallet.py@825ab7d:L544-547 | wal = cls.from_bip388_wallet_policy(config["name"], config["desc_template"], |
| Q-26 | crates/refugium-view/src/texts.rs@ae4f190:L144 | Settings. This computer's settings, with rows for the Recovery manual and the glossary. |

Board text this spec takes as decided (the gate finds each in the board's text, tags removed):

| Id | Board | Text |
|---|---|---|
| B-1 | I:D7-entry-links.dc.html | Create's finish lands on the grid (against the planner's Q1 rec); |
| B-2 | I:D7-entry-links.dc.html | Create keeps its 1-9 rail (built titles). The finish note and the button Open your Refugium are NEW (W-D7-2, W-D7-3). |
| B-3 | I:D7-entry-links.dc.html | Create's finish runs Restore's watch step itself, then opens the grid: the Watching line (step 6's built lines) shows above Open your Refugium. |
| B-4 | I:D7-entry-links.dc.html | the last step's button names the grid: "Open your Refugium" (was Continue). |
| B-5 | I:D7-entry-links.dc.html | Create a Refugium · step 9 of 9 · example data |
| B-6 | I:D7-entry-links.dc.html | Engrave |
| B-7 | I:D7-entry-links.dc.html | The first deposit address of this Refugium, shown on a signer and ticked against the check sheet. |
| B-8 | I:D7-entry-links.dc.html | Every step is done. The dashboard shows where your bitcoin rests and what needs you next. |
| B-9 | I:D7-entry-links.dc.html | [step 6's built lines for the state Watching: wallet name, scan record, elapsed time] |
| B-10 | I:D7-entry-links.dc.html | shown once automatically on the first dashboard open of a Refugium, and from the header button; the three panels are the tour; |
| B-11 | I:D7-entry-links.dc.html | [Panel 1 of the three-panel explainer, backlog item 1, not drawn yet] |
| B-12 | I:D7-entry-links.dc.html | three links under the panels: Finding your way, Recovery manual, Glossary (each opens its page; not drawn here). |
| B-13 | I:D7-entry-links.dc.html | How Refugium works |
| B-14 | I:HoverDefsRuledV2.dc.html | Turned off the definitions of Refugium words? Turn them back on in Settings, under Help while you learn. |
| B-15 | I:HoverDefsRuledV2.dc.html | Ruling 7: only the first time a defined word appears on a screen |
| B-16 | I:HoverDefsRuledV2.dc.html | Every other word gets its underline and card only when the glossary pass writes its holder sentence (11-18 Q12). |
| B-17 | I:HoverDefsRuledV2.dc.html | A dotted underline, same colour as its text. |
| B-18 | I:HoverDefsRuledV2.dc.html | Solid ice underline, shaded; the dashed box is the 44px hit area. |
| B-19 | I:HoverDefsRuledV2.dc.html | The focus ring; the card opens at once. |
| B-20 | I:HoverDefsRuledV2.dc.html | Definition |
| B-21 | I:HoverDefsRuledV2.dc.html | On pointer rest (after a short pause) or at once on keyboard focus, below the word with its point aimed at the word, above when there is no room below; no animation. |
| B-22 | I:HoverDefsRuledV2.dc.html | Esc (focus stays on the word), Tab away, or the pointer leaving both the word and the card; the card stays while the pointer is on it, so its link can be clicked. |
| B-23 | I:HoverDefsRuledV2.dc.html | The link opens this screen with keyboard focus on the switch (drawn), so one Space turns definitions off. |
| B-24 | I:HoverDefsRuledV2.dc.html | Help while you learn |
| B-25 | I:HoverDefsRuledV2.dc.html | Show definitions of Refugium words |
| B-26 | I:HoverDefsRuledV2.dc.html | Words such as refuge carry a dotted underline. Point at one, or tab to it, to see what it means. |
| B-27 | I:HoverDefsRuledV2.dc.html | Kept on this computer, for every Refugium you open here. Never on a plate or a backup. |
| B-28 | I:HoverDefsRuledV2.dc.html | App-wide, kept on this computer only, never on a plate or backup. Default On. |
| B-29 | I:HoverDefsRuledV2.dc.html | Definitions are off |
| B-30 | I:HoverDefsRuledV2.dc.html | Words such as refuge no longer show what they mean when you point at them or tab to them. |
| B-31 | I:HoverDefsRuledV2.dc.html | Choose Settings in the menu. |
| B-32 | I:HoverDefsRuledV2.dc.html | Under Help while you learn, turn on Show definitions of Refugium words. |
| B-33 | I:HoverDefsRuledV2.dc.html | Keep them off (focused, the default: Enter or Esc) closes the modal and returns focus to the switch. Turn them back on sets the switch to On and closes the modal. |

## C9-14 Errata (applied with the build that implements this spec)

- **E-C1 (SP-22, Q-3).** Replace the line with: "Create steps 6-9: design/SPEC_create_6_9.md; Create's finish is on
  its last step (preset step 9, Build my own step 10)." Why: the v1 scope ruling of 11-21.
- **E-C2 (GR-26, Q-11 and Q-12).** Replace both lines with: "The definitions underline and cards, the Settings switch
  and the three-panel explainer's automatic first show: design/SPEC_create_6_9.md C9-9 and C9-10." Why: the same ruling.
- **E-C3 (SP-4 item 3, Q-2).** Replace "(Plate plan, step 5, for a preset; Backup kits, step 6, for Build my own;
  Create step 9 when steps 6 to 9 are built, SP-22)" with "(First address: step 9 for a preset, step 10 for Build my
  own; design/SPEC_create_6_9.md C9-8)". After "It then runs Restore's Check" insert "when that step becomes done
  (design/SPEC_create_6_9.md C9-8 item 2)" `[STOP-8]`. Why: D7 frame 3 (B-3) and the ruling.
- **E-C4 (SP-13, Q-4).** In "Unbuilt targets", remove Settings and "How Refugium works" from the T-NV-01 pages. Their
  entry points stay as they are. Why: C9-9 and C9-10 build them.
- **E-C5 (GR-8.3, Q-10).** Replace "Not built with this spec: … unbuilt (parent SP-13, T-NV-01)." with "Built by
  design/SPEC_create_6_9.md C9-10." `[STOP-10]`. Why: HoverDefsRuledV2 rulings 7 and 8 (B-16).
- **E-C6 (UI §8 step 8 and step 9, Q-15, Q-22; §8.3 Q-21).** The §8.3 paragraph's last sentence (steps 6 to 9 disabled)
  is replaced by "Steps 6 to 9 are design/SPEC_create_6_9.md's." §8 step 8's registration by device transport is
  this round's file registration (C9-6), and step 9's check-sheet tick becomes the tick against a signer registered
  from the card's own computer (C9-6 item 3a, C9-7) `[STOP-3, STOP-4]`.
- **E-C7 (W2-12, Q-16).** "on steps 5 and 6" becomes "on steps 5, 6 and 8" (C9-5 part 1).
- **E-C8 (save-load spec, design/SPEC_gui_save_load_v0.md kinds table).** Add kind 0x000D, the step record of
  C9-20 item 6: home tier 2, one of the kinds a save replaces. Why: STOP-7 (a) and the r1 ruling (I-8).

## C9-15 Decided by the author (technical mapping, each with its reason)

1. Page titles of steps 6 to 9 are the rail titles, because the board draws step 9's that way (B-5).
2. The spot-check counts characters from the string's start, not by "the plate's printed grouping" (UI §8 step 7):
   this round's plates have no fixed engraved grouping, and the engraving method is `[STOP-1]`.
3. The registration name `<set id first 8>-r<k>e<e>s0` follows UI §4.3's example form (`FamVault-e3s0`) with the
   refuge added: names must be unique per member, and Coldcard refuses a second wallet of the same name
   (CC:shared/wallet.py@825ab7d:L607-613). mr has no `registration_name` at 3815bb4e, and the set id is the one name
   each kit already carries.
4. `app-settings` is a new file rather than new keys in `grid-settings`. The grid file's parser (GR-21 item 6) needs
   "order", "yours" and "dismissed" in each entry, and app-wide values do not belong per Refugium.
5. The explainer is recorded as shown when it opens, not when it closes, so a quit with it open does not show it again.
6. The definition card's pointer-rest delay is 500 ms. The board says "after a short pause".
7. "Refused" at step 8 is the holder's report, since mr-gui has no signer transport. T-CE-23 names the Coldcard's own
   refusal messages (CC:shared/descriptor.py@825ab7d:L196, CC:shared/desc_utils.py@825ab7d:L297,
   CC:shared/desc_utils.py@825ab7d:L339, CC:shared/wallet.py@825ab7d:L607-613) and keeps mr's ST-END-14 wording (Q-23)
   for the seed case.

## C9-16 Tests that change (each with its new expected value)

Every mr-gui test that opens the dashboard and is not a c69_explainer row calls `set_settings_dir` with a fresh
folder (or `None`) and `mark_explained` with its set id first (C9-11); "the same" below means that change only.

| File | Test | New expected value |
|---|---|---|
| crates/refugium-view/tests/create_round.rs | create_steps_6_to_9_disabled | renamed `create_steps_6_to_9_gated`: with a Minted card and nothing ticked, step 6 opens and steps 7 to 9 are locked with T-CE-40 ("Finish Engrave first.") |
| crates/refugium-view/tests/create_menu.rs | s4_rail_ten_steps | steps 7 to 10 carry T-CE-40 (no Q-6 text). Step 7 opens once a card is Minted |
| crates/mr-gui/tests/create_round_behaviour.rs | create_screens_render_model | Q-6's line is not shown. "Finish Engrave first." shows in the rail's reason line |
| crates/mr-gui/tests/round_screens.rs | create_rail_on_screen | the note is measured under T-CE-40's reason line |
| crates/mr-gui/tests/round_screens.rs | create_step5_kits_on_screen | no END_NOTE text on step 5 |
| crates/mr-gui/tests/create_menu_behaviour.rs | s6_kit_page_on_screen | no END_NOTE. T-CE-42 in place of KITS_CLOSING_LINE |
| crates/refugium-view/tests/create_menu.rs | s6_closing_line | T-CE-42 (its const `S6_T8` becomes T-CE-42's text) |
| crates/refugium-view/tests/create_round.rs | create_pr3_texts_are_the_specs, minted_todo_list, create_step4_save_text_file, step5_kit_cards_example | T-CE-43 in place of Q-14. No END_NOTE |
| crates/refugium-view/tests/create_round.rs | create_action_bar, step5_bar_save_gate | step 5's primary is "Continue to Engrave", and "Save as text file…" is the secondary with its gate unchanged |
| crates/refugium-view/tests/create_menu.rs | s4_action_bar_texts, s2_bmo_rail_gates_pages_and_bar | Build my own step 6's primary is "Continue to Engrave" |
| crates/mr-gui/tests/round_screens.rs | create_action_bar_on_screen, create_step5_bar_save_on_screen | the same two buttons on screen, with "Save as text file…" left of "Continue to Engrave" |
| crates/mr-gui/tests/scp_create_finish.rs | scp_create_finish_opens_dashboard, scp_create_finish_not_restore_input, scp_create_finish_stays_on_failure, scp_create_finish_refuses_unmatched_seat_check, scp_create_finish_not_tied_stays, scp_create_finish_keys_pinned_at_mint, scp_create_finish_not_tied_offers_no_watch, scp_create_finish_drops_foreign_seat_check | each reaches step 9 through the c69 fixture helper (steps 6 to 8 ticked), and the run starts when step 9 is done, not on a press `[STOP-8]`. Each calls `mark_explained` with its set id before the dashboard opens. A test that pins the scripted Core's calls also expects step 9's `getblockchaininfo` and `deriveaddresses` (index 0, no wallet) before the finish's. Expected outcomes are otherwise unchanged |
| crates/mr-gui/tests/w2_sitting_wiring.rs | scp_create_finish_bmo_step6, scp_create_finish_bmo_keys_survive_export | renamed `scp_create_finish_bmo_step10` and `…_keys_survive_export` reaching step 10 |
| crates/mr-gui/tests/screens_plan_behaviour.rs | scp_unbuilt_target_page | Settings and "How Refugium works" are no longer T-NV-01 pages; Plates and Signers still are |
| crates/mr-gui/tests/screens_plan_behaviour.rs | scpp_finding_your_way_page | opened from the modal; Close returns to the dashboard with the modal open; T-FW-05 reads T-HD-02 |
| crates/mr-gui/tests/screens_plan_behaviour.rs | scpp_dashboard_header_buttons | "How Refugium works" opens the modal (Route stays Dashboard) |
| crates/mr-gui/tests/grid_behaviour.rs | dashboard_at | calls `mark_explained` with its set id before the dashboard opens; otherwise unchanged |
| crates/mr-gui/tests/balance_behaviour.rs | receive_copy_clipboard_rule | the same |
| crates/mr-gui/tests/send_behaviour.rs | to_balance, send_screen_builds_and_saves, send_replace_writes_only_the_file_asked | the same, each with a fresh settings folder (`set_settings_dir`) |
| crates/mr-gui/tests/monkey.rs | prepare | the same |
| crates/mr-gui/tests/round_screens.rs | balance, round_entry_points, round_no_call_on_mock_time | the same |
| crates/mr-gui/tests/restore_behaviour.rs | rescan_ruling_offer_on_step6, restore_every_step_last_control_reachable, restore_rail_six_steps | the same |
| crates/mr-gui/tests/screens_plan_behaviour.rs | dashboard_two, dashboard_with, wait_wallet_at, scpp_dashboard_header, scpp_recheck_dims_and_disabled, scpp_walk_refresh, scp_step6_opens_dashboard, scpp_open_saved_work_lands_on_dashboard, scpp_walk_start_to_finish | the same |
| crates/mr-gui/tests/w2_receive_warns_screen.rs | to_receive | the same |
| crates/mr-gui/tests/w2_receive_warns_screen.rs | w2_receive_warns_on_screen | the file's finished setup gets a step record with step 9 done, so Receive shows its warnings as before (C9-8 item 6) |

## C9-17 TRACE rows (new tests; the test function carries the row name)

| Row | Section | Rule (the expected output) |
|---|---|---|
| c69_journey_preset | C9-1 | a preset with a Minted card: step 5's bar shows "Continue to Engrave", then steps 6, 7, 8, 9 are reached in order with their titles and kickers "CREATE A REFUGIUM · STEP 6 OF 9" … "CREATE A REFUGIUM · STEP 9 OF 9"; T-EN-01 opens Route::Dashboard with the explainer modal shown |
| c69_journey_bmo | C9-1 | Build my own: kickers "CREATE A REFUGIUM · STEP 7 OF 10" … "CREATE A REFUGIUM · STEP 10 OF 10"; step 8 shows the W2 closing block; the finish is on step 10 |
| c69_step5_bar | C9-3 item 3 | preset step 5 Minted: primary "Continue to Engrave" enabled, secondary "Save as text file…"; with no Minted card the primary is disabled with "Mint the Refugium first." |
| c69_end_note_gone | C9-3 item 5 | no Q-5 text and no T-EN-01 on step 5 (preset) or step 6 (Build my own) |
| c69_rail_locked_reason | C9-3 item 2 | step 7 locked with "Finish Engrave first." while any step 6 tick is unticked; opens when all are ticked |
| c69_engrave_list | C9-4 | owner-heir example card: one group per kit in kit order, rows for every MR1 and MK1 tile, none for MS1; each tick's accessible name "<title>, Engraved"; T-KE-03 in place of T-CE-04 (E-K4) |
| c69_engrave_label_optional | C9-4 item 3 | Build my own with root 1's label plate added: its row is last in the Creator's group with T-CE-03; step 6 is done with it unticked |
| c69_closing_checklist_rows | C9-5 item 3 | the rows equal mr's `  - ` lines after `closing checklist:` of the fixture Mint, prefix removed, in order, less each signer-screen line, for which T-CE-52 shows; step 7 not done until each is ticked. Plan leg: a card with two seats gives two signer-screen lines in mr's list and both are left out, T-CE-52 shows once (not per line); step 7 is done with every other row ticked |
| c69_card_check_row | C9-5 item 3 | the fixture Mint's rows hold exactly one card-check row, its line holding `` `mr verify MR1_CARD --network signet --digest KIT_DIGEST` ``; its role table equals the Mint's stdout from the `role table (` line through the `from now on, in the stored numbering` line, and its note is T-CE-53; every other row has neither. Plan leg: with no end line the table is empty; a `--root` card-check line takes no T-CE-53 |
| c69_card_check_row_shown | C9-5 item 3, mr-gui | the preset minted through the screens, step 7 open: the card-check row's bridge data carries the role table (lines joined by newlines) and T-CE-53, every other row neither; each role-table line and T-CE-53 are on the screen |
| c69_step5_card_check | C9-3 items 2, 3, 7 | the fixture Mint: step 5 shows the card check (T-CE-54, the line and role table equal to the closing step's row, T-CE-53, T-CE-55 unticked, accessible name "<line>, <T-CE-55>"); step 6 locked, "Continue to Engrave" disabled with T-CE-56, step 6's ticks alone leave it not done and the record's step-6 flag false; ticked: step 6 opens and is done, the record holds "card_checked" true and reads back equal; unticked: locked again; a new Mint clears the tick |
| c69_step_record_card_checked_legacy | C9-20 item 6 | a record without "card_checked": no step 6 tick reads as not ticked, an "engraved" or a "seeds" tick as ticked; a record with the key keeps it, and an opened item takes it |
| c69_step5_card_check_live | C9-3 item 7 | a Minted card not live: the tick can be pressed; then a step record that does not parse, and no bytes (two records): live, the tick ticked and not pressable with T-CE-25, step 6 opens, unticking is ignored, Continue and the question's preview give step 6; a parsed live record without "card_checked": the same |
| c69_step5_card_check_shown | C9-3 item 7, mr-gui | the preset minted through the screens, step 5: the bridge carries the line, the role table (joined by newlines), T-CE-53 and the tick unticked; each line of the table and T-CE-53 are on the screen; step 6 does not open; pressing the tick (by its accessible name) ticks it and step 6 opens |
| c69_spotcheck_match | C9-5 item 4 | a seeded range pick; typing the range's characters in upper case with spaces gives T-CE-11. Plan leg: the field label reads T-CE-10 with `<A>` and `<B>` the 1-based positions counted from the string's first character; the two ranges lie in the data part and do not overlap |
| c69_spotcheck_mismatch_twice | C9-5 item 4 | two wrong entries in one range: T-CE-12, then T-CE-13 and the whole-plate field |
| c69_spotcheck_one_char | C9-5 item 4 | a whole plate with one character changed: T-CE-15; the plate's step 6 tick is cleared; steps 6 and 7 show "needs attention" |
| c69_spotcheck_many_chars | C9-5 item 4 | two characters changed: T-CE-16 with N = 2; the step 6 tick stays |
| c69_closing_bmo_block | C9-5 item 2 | Build my own: W2-C-01 and "Read the closing result" on step 8; a W2-C-05 read there shows on step 6 too |
| c69_closing_done_needs_exchange | C9-5 item 5 | Build my own with all ticks and checks but no account kept (W2-W-05): step 8 not done |
| c69_register_file | C9-6 item 3 | "Save the registration file…" writes `<NAME>.json` whose "name" is `<set id first 8>-r0e<e>s0`, and whose desc_template and keys_info equal `api::member_policy`'s for that card, the plates and seat checks `finish::held_inputs` gives (C9-6 item 3), shape, e, slot 0 and the kept tip, on a Create minted from `[fingerprint/path]xpub` records (so `finish_source.keys` holds records) with `guards.min_lead` 180 and every consent false; with the epoch seam answering an e whose first deadline at the kept tip is under 180 days away and over 30, no file is written and mr's panel shows; T-CE-20 names the path |
| c69_register_file_no_node | C9-6 item 3 | step 8 writes the file with no node configured; the file's keys equal the Minted card's |
| c69_register_rows | C9-6 item 4 | one row per seat of the wallet, in seat order, with "Registered" and "Refused", none chosen |
| c69_register_refused | C9-6 item 4 | "Refused" on a seat: T-CE-23 under it; step 8 needs attention |
| c69_register_every_seat_line | C9-6 item 5 | a 2of3 preset with two seats Registered still shows T-CE-24, and the line is gone at three |
| c69_register_makes_live | C9-6 item 6 | after the first "Registered": steps 1 to 5 fields disabled, T-CE-25 at each page top, Mint disabled with T-CE-25 |
| c69_first_address_handout | C9-7 item 3 | "Show the first address" on wallet (0, e): the scripted Core sees getblockchaininfo, then deriveaddresses of (0, e)'s receive descriptor at [0, 0], and no call names a node wallet; api::address is called with epoch e, slot 0, index 0, min_lead 180; the address shows with T-CE-32 naming `<NAME>`; Copy disabled with T-CE-28 |
| c69_first_address_tick_unlocks_copy | C9-7 item 3 | after T-CE-27 is ticked, Copy is enabled and copies the address |
| c69_first_address_epoch_refused | C9-7 item 2 | the epoch seam answers e + 1 at the scripted tip: T-CE-44 shows that tip's height and median time as the digits of the scripted getblockchaininfo's `blocks` and `mediantime`, no address and no api::address call, step 9 is not done, and the item's step record is unchanged |
| c69_register_refuge_choice_bmo | C9-7 item 2 | Build my own with two refuges, on step 9 (Register signers): one radio per refuge in shape order, refuge 0 chosen at first; choosing refuge 1 sets the wallet line to refuge 1's and clears step 8's rows; refuge 1's file is named `…-r1e<e>s0` and equals `api::member_policy` for shape 1 on C9-6 item 3's inputs; once a seat is Registered the refuge radios are disabled |
| c69_receive_waits_for_step9 | C9-8 item 6 | a save file holding a finished setup with its Create draft and a step record with step 8 done and step 9 not done, opened (SP-4 item 2), then Restore to Watching: Receive here is disabled with "Finish First address first."; with step 9 done in the record it is enabled |
| c69_ticks_saved_reopen | C9-20 item 6 | save at step 8 with two seats Registered, reopen: the same step, the same radios, e kept, steps 1 to 5 read-only |
| c69_done_chain_untick_engrave | C9-3 item 2 | all of steps 6 to 9 done, then a step 6 tick unticked: step 6 reads not done and steps 7, 8 and 9 read "needs attention" (not done) with their ticks and fields kept; ticking it again makes them done |
| c69_done_chain_untick_closing | C9-3 item 2 | all done, then a step 7 closing line unticked: step 7 and every step after it read not done; step 6 stays done |
| c69_done_chain_seat_refused | C9-7 item 5 | all done, then a seat set "Refused": step 8 and step 9 read not done, the step 9 tick stays ticked; only a new e clears the tick |
| c69_untick_engraved_resets_spot | C9-4 item 4 | a step 6 row with a step 7 spot-check block unticked: that row gets a new block with new ranges and empty fields; ticking it again keeps the new block |
| c69_misengraved_saved_reopen | C9-20 item 6 | a save taken with a misengraved row and the step record's "done" flags and "misengraved" rows, reopened: Continue opens Engrave, the step not done, and the row shows as needing attention with T-CE-15 |
| c69_finish_runs_on_reopen_same_window | C9-8 item 2 | the same item with step 9 done opened a second time in one window: the finish run starts again on that opening |
| c69_receive_waits_legacy | C9-8 item 6 | a finished setup with its Create draft and no step record, opened then Restore to Watching: Receive here is disabled with "Finish First address first."; its Continue opens Engrave |
| c69_step_record_unparsable | C9-20 item 6 | an item whose 0x000D record does not parse: steps 1 to 5 read-only (live), steps 6 to 9 not done |
| c69_register_typed_tip | C9-6 item 8 | e computed at the Mint's tip; typing a later tip at which the epoch seam answers e + 1 and pressing T-CE-48: T-CE-18 names e + 1 and `…-r0e<e+1>s0`, every radio is cleared, step 8 is not done, live stays; a tip below the kept one shows T-CE-49 and keeps e; with step 9 done before the tip is typed, a change of e clears T-CE-27, step 9 is not done, step 9 shows no address and a save writes "first_address":false; on an item opened from a save, the tip fields and T-CE-48 show only once T-CE-47 is ticked |
| c69_register_offline_copy_tick | C9-6 item 3b | step 8 on an item opened from a save: T-CE-19 is disabled with T-CE-50 until T-CE-47 is ticked; on an item minted in this session no T-CE-47 shows; after every seat is Registered T-CE-51 shows |
| c69_register_epoch_refused_at_mint_tip | C9-6 item 8 | the epoch seam refuses at the Mint's tip: mr's panel shows and T-CE-19 is disabled with mr's line |
| c69_engrave_rows_per_string | C9-4 item 2 | a kit whose MK1 plate holds two mk1 strings: two rows, "<kit title>, key <L>, string 1 of 2" and "… string 2 of 2"; a spot-check whole-string entry of the first string with 0 differing shows T-CE-11; a seat whose key was typed as a `[fingerprint/path]xpub` record gives one row per string of `api::record_plates`' plate for that seat, no row's string holding `@` or `[` |
| c69_finish_runs_on_reopen | C9-8 item 2 | an item saved with step 9 done, reopened with the node Synced: the run starts with no press; a failed run does not start again by itself |
| c69_finish_order | C9-8 item 1 | step 9 at Watching: the body, then T-CE-29 with T-CE-30, then the Watching block, then the bar, in screen order top to bottom |
| c69_finish_runs_when_done | C9-8 item 2 | ticking T-CE-27 with the node Synced starts record_plates and Restore's Check (scripted Core sees the calls); no press needed |
| c69_ready_only_at_watching | C9-8 items 3 and 4 | at a run failure (Try again shown) there is no ready note and T-EN-01 is disabled; at Watching both show and T-EN-01 is enabled; with the tick unticked T-EN-01 is disabled with "Finish First address first." |
| c69_explainer_first_open | C9-9 item 2 | the dashboard's first open shows no modal and records nothing; the Recheck balance read runs (walk intro: the intro shows once, on Start, rows intro_a to intro_e and intro_i in tests/intro_3panel.rs) |
| c69_explainer_header | C9-9 item 3 | the header button opens the modal over Route::Dashboard; Esc closes it with focus on the header button |
| c69_explainer_line_always | C9-9 item 1 | B-14 shows in the modal with definitions On and with definitions Off |
| c69_explainer_finding_your_way | C9-9 item 5 | "Finding your way" opens its page; Close returns to the dashboard with the modal open; "Recovery manual" and "Glossary" return to the modal the same way |
| c69_def_first_occurrence | C9-10 item 1 | definitions On: "refuges" in T-GR-01 is a Tab stop with role button and description T-GR-60; no other text on the dashboard is; the accessible name is the word |
| c69_def_card_more | C9-10 item 3 | focus on the word opens the card with T-HD-01, "refuge", T-GR-60, "More", T-GR-64, T-GR-65; "More" adds T-GR-61 and reads "Less" |
| c69_def_card_closes | C9-10 item 3 | Esc closes the card with focus on the word; Tab away closes it |
| c69_def_link_focuses_switch | C9-10 item 4 | T-GR-65 opens Route::RailSettings with focus on the switch |
| c69_settings_page | C9-10 item 5 | Settings shows "SETTINGS", "Settings", B-24, B-25, B-26, "On", B-27, "Recovery manual", "Glossary"; no T-NV-01 |
| c69_off_modal | C9-10 item 6 | switch to Off: modal B-29, B-30, "To turn them back on", B-31, B-32; "Keep them off" focused; Enter closes it with focus on the switch and the setting Off; Esc closes it like Enter, "Keep them off" |
| c69_off_turn_back_on | C9-10 item 6 | "Turn them back on": the switch On, modal closed; switching On shows no modal |
| c69_off_no_underline | C9-10 item 7 | definitions Off: "refuges" in T-GR-01 is not a Tab stop and no card opens |
| c69_app_settings_file | C9-11 | after Off and one explained Refugium: the file parses to {"v":1,"definitions":false,"explained":[<64 hex>]}; the set id does not occur in it; an unparsable file reads as defaults |
| c69_fw_settings_item | C9-10 item 8 | Finding your way's Settings item reads T-HD-02 |

## C9-18 STOPs (each ruled in C:agent-reports/architect-create-6-9.md, 2026-11-21; the ruling is the last paragraph of each)

### STOP-1 What step 6 "Engrave" is in v1 (funds: a plate missed is a backup missing)
This round has no SeedHammer job (W6) and no Sitting image (Q-21). UI §8 step 6 is a SeedHammer queue with digest
checks and a wipe.
- (a) A checklist step: Refugium Wallet lists every public plate of every kit, and the holder ticks each one engraved,
  by whatever means they engrave. No engraver is driven.
- (b) Step 6 waits for W6: it stays disabled in v1 with today's reason.
- (c) Step 6 is dropped from v1's rail, and step 7 lists the plates.
- Recommendation (a). It is buildable now, it is what the boards' rail names, and the plates are public.

**Ruled: (a) stands, no fold.** A checklist of public plates is all v1 can do without W6 (Q-21); it keeps a missed plate visible.

Reversed 2026-11-22 by Q17: step 6 drives the SeedHammer through a kit payload plan (design/SPEC_create_6_engrave.md) (E-K3).

### STOP-2 What step 7 "Closing sitting" checks in v1 (safety)
There is no Sitting image to run UI §4.6.5's closing runs.
- (a) mr's closing checklist as ticks, plus the plate spot-check (UI §8 step 7 "Checks outside the Sitting image",
  which needs only the strings Refugium Wallet minted), plus, for Build my own, the built W2 wallet check.
- (b) (a) without the spot-check.
- (c) Only the built W2 check, repeated, and the checklist shown as text with no ticks.
- Recommendation (a). The spot-check is "the one check of a public plate that a bad Sitting image cannot answer"
  (Q-18), and it needs nothing unbuilt.

**Ruled: (a) stands, no fold.** The spot-check is UI §8 step 7's own and needs nothing unbuilt. The builder may add to T-CE-16 the UI sentence that two or more differing characters condemn the engraver, and logs it in the wording walk.

### STOP-3 What step 8 registers, where and how (funds and safety)
mr's sitting already tells holders "from mr-gui, register this Refugium wallet on the Coldcard" and to make no deposit
until it is registered (Q-23). That registration is the only check that a signer's seed matches its seat (M9, Q-24).
mr-gui has no signer transport.
- What: (a) the one wallet step 9 hands out (refuge k, epoch d(k), slot 0); (b) every epoch of every refuge up to some
  horizon.
- How: (a) a file the holder saves and imports by microSD: the BIP 388 JSON form Coldcard Edge reads (Q-25), filled
  from mr's `bip388_policy`; (b) a descriptor text file; (c) instructions only, no file; (d) wait for a USB transport.
- Confirmation: (a) the holder's own "Registered" or "Refused" per seat (C9-6); (b) more (a code from the device:
  Coldcard shows none that this spec knows of).
- Recommendation: what (a), how (a), confirmation (a). The build fact-checks the JSON form against Coldcard's source
  before it writes a file (C9-20 item 3).

**Ruled: what (a) and confirmation (a) stand. How (a) stands with one change (F-1, a funds correction): the file is made where the card is held.** Each Coldcard checks only the keys that claim its own fingerprint (CC:shared/desc_utils.py), so an online app that wrote the file could add its own key on a spending path and every signer would register it. The registered policy must come from the computer that minted the card (at v1 mr-gui on the stick) and reach the signer's microSD from that computer; the online app never touches it (C9-6 item 3, item 3a, T-CE-20). Step 8 needs no node: its epoch is e at a tip the Create item already holds (C9-7 item 2).

### STOP-4 What the first address hands out, from which epoch, and what it is ticked against (funds)
UI §8 step 9 hands out "the member and index fixed at step 4" and ticks it "against the check sheet; the on-screen
text and Copy unlock only then" (Q-22). This round fixes no member at step 4 and has no check sheet, yet the board's
intro names one (B-7).
- Which wallet: (a) refuge k at d(k), slot 0 (SP-7's d(k), min_lead 180), with the picker for Build my own with
  several refuges (C9-7 item 2); (b) always refuge 0.
- Ticked against: (a) the screen. The holder compares the signer's address with the one shown, and only Copy waits
  for the tick. This is weaker than UI §8: a compromised online app chooses both. (b) The address the offline
  `mr-sitting` shows (a W1 change). (c) The registered signers' address explorer at the same index on two signers.
- The intro B-7 then reads, under (a): "The first deposit address of this Refugium, shown on a signer and ticked
  against this screen." (author), or it keeps "check sheet" if a check sheet is added.
- Recommendation: which (a); ticked against (a), as C9-7 is written. (c) is stronger, and it needs a tick per
  registered seat in place of T-CE-27. Brian should weigh this: it is the deposit path.

**Ruled: which (a) with a fixed epoch e (F-2); ticked against (a), now sound (F-3).** After F-1 the registered signer holds the card's own policy, so its Address Explorer is a trusted anchor. One tick, "My signer shows this same address", checks the online screen against that anchor (T-CE-27, T-CE-31, E-C6). No tick per seat.

### STOP-5 The calendar export and the hot-child tab of step 9
UI §8 step 9 names both. Neither exists (§11 is unbuilt; mr-gui has no hot wallet, W2-13 STOP-4).
- (a) Not in v1 step 9: mr's panel carries the limits. (b) Build the calendar export with step 9.
- Recommendation (a).

**Ruled: (a) stands, no fold.** Neither exists; mr's panel carries the limits.

### STOP-6 Can a step be skipped (safety)
UI §8.1 gates every step and has no "continue without verifying" (Q-20).
- (a) Strict: each step opens only when the one before it is done, and "Open your Refugium" needs every step done
  (C9-3 item 2, C9-8 item 4).
- (b) Steps open freely and an undone step shows "needs attention". "Open your Refugium" is enabled anyway, with a
  warning naming the undone steps.
- (c) Strict for steps 8 and 9 only.
- Recommendation (a).

**Ruled: (a) stands, with F-4 (a wrong text).** UI §8.1 has no "continue without verifying" and M9 requires every seat's registration before the first address, so T-CE-24 and C9-6 item 5 say every seat, not a quorum.

### STOP-7 Quitting mid-step, saving the ticks, and the live lock (funds)
Today Create's entries live in memory until the app closes (Q-9), and Save writes the item.
- Ticks of steps 6 to 9: (a) kept in the saved Create item (a save-load change: new fields, kinds table), and a reopen
  returns to the step; (b) memory only, so a quit loses them and they are ticked again.
- Live lock after the first registration (UI §8.2): (a) steps 1 to 5 read-only (C9-6 item 6); (b) no lock.
- Does Receive (SP-9) wait for step 9 on a Refugium Create made (UI §8.1, Q-20)? (a) Yes, for a saved Create item
  whose step 9 is not done; (b) no, a warning line on Receive; (c) no change.
- Recommendation: ticks (a), lock (a), Receive (a).

**Ruled: ticks (a), lock (a), Receive (a) all stand, with F-5.** Ticks are saved because the item moves stick, online, and (on an epoch refusal) stick. Receive waits for step 9 (C9-8 item 6); the step record carries e, k and the tip e was computed at (C9-20 item 6).

### STOP-8 When the finish's watch run starts
B-3 draws the Watching line above "Open your Refugium", as Restore step 6 does. Today one press runs and opens the
dashboard at Watching, so Watching is never seen beside the button.
- (a) The run starts by itself when step 9 is done. "Open your Refugium" is enabled at Watching and opens the
  dashboard (C9-8).
- (b) As built: the press runs, and the dashboard opens at Watching. The ready note shows only before the press.
- Recommendation (a), as drawn.

**Ruled: (a) stands, no fold.** It is as drawn (B-3). A stray tick only starts watching, which is harmless.

### STOP-9 Where steps 8 and 9 run at v1
Steps 6, 7 and 8 run in mr-gui where the card was minted (at v1 the `mr-sitting-stick`). The holder saves, opens the
saved Create item in mr-gui on the online computer, and runs step 9 there. Step 8 asks for two saves: the copy that goes to the online computer, and a copy on a drive that never leaves the offline computer. If step 9 finds the epoch too close, it records nothing and shows the chain's tip; the holder opens the offline copy on the stick, types that tip at step 8 and registers the new wallet. Before v1 everything runs on one host, so this changes nothing in
the walks, and the build needs no two-machine test. Why: step 8 needs no node (C9-7 item 2), and only the card's own
computer can make a trusted file (STOP-3). It needs STOP-7's ticks (a).

**Ruled: replaced (F-6), part of the funds correction F-1.** The text above is the ruling; the options it replaces are dropped. Its return path is the r1 ruling's (C:agent-reports/architect-create-6-9-r1.md, C-1): step 9 records nothing in the item, and step 8 reopens from the offline copy (C9-6 item 3b) with the tip typed (C9-6 item 8).

### STOP-10 Hover definitions before the glossary pass, and on which screens
Backlog 6 Q12's record says the mr glossary pass comes "before any underline ships" (Q-10). HoverDefsRuledV2's later
note says every other word waits for the pass, while "refuge" carries Brian's text now (B-16).
- (a) "refuge" ships in v1, and every other word waits. (b) Nothing ships until the pass.
- Screens: (a) every screen, first occurrence (ruling 7, B-15); (b) the dashboard grid only (GR-8.3).
- Recommendation (a) and screens (a). Under screens (a), the build lists each screen's first "refuge" by a test that
  walks every route (owed, C9-20 item 5).

**Ruled: (a) and (a) stand, no fold.** HoverDefsRuledV2 (B-15, B-16) comes later than the backlog 6 record (Q-10). It is GUI-only.

### STOP-11 The three panels' content
The boards draw placeholders ("backlog item 1, not drawn yet", B-11). The architect's proposal is three pictures
with captions (C:agent-reports/architect-plane-vocabulary.md@783a8f658:L170-180).
- (a) Three text panels with the architect's captions, reworded to the ruled terms (the refuge definition, "Refugium
  plate"), with no drawing. The author writes them and logs them for the wording walk.
- (b) Wait for a drawn board, and v1 ships the modal with T-NV-01 in the panel area.
- (c) The pictures are drawn in the build.
- Recommendation (b) for this spec: the panels need design work Brian asked for (P8). The modal, its automatic first
  show, its links and its line ship now.

**Ruled: (b) stands, no fold.** The modal ships with T-NV-01 in the panel area; the drawings are Brian's design item.

### STOP-12 The explainer's three links: buttons or text links
D7 frame 4 draws outlined buttons. HoverDefsRuledV2 draws underlined text links.
- (a) Buttons (D7). (b) Text links (HoverDefsRuledV2).
- Recommendation (a): D7 is the board of the explainer itself, and buttons match the built entries.

**Ruled: (a) buttons stands (a tie; D7 is the explainer's own board), no fold.**

### STOP-13 The board's short forms against the built ones
The board's kicker reads "Create a Refugium · step 9 of 9" and its bar's left button "Back". The built forms are
"STEP 9 OF 9" and "Back to Register signers". C3d item 5 below supersedes the kicker with "CREATE A REFUGIUM · STEP 9 OF 9".
- (a) Keep the built forms (this spec). (b) Change every Create and Restore step to the board's forms (a
  wizard-wide change, its own spec).
- Recommendation (a).

**Ruled: (a) stands, no fold.** Option (b) is a wizard-wide change with no ruling behind it.

(2026-11-25, canvas C3d item 5, boards win: the kickers now carry the flow's name before the step mark, "CREATE A REFUGIUM · STEP <n> OF 9" (Build my own: "OF 10") and, on Restore, "OPEN A REFUGIUM FROM ITS PLATES · STEP <n> OF 6": `create/texts.rs:382`, `create/menu/mod.rs:100`, `restore/texts.rs:300` in refugium-view. The spoken forms and the Back button text are as ruled above.)

## C9-19 Not in this spec

Step 6's kit payload plan and its ticks: design/SPEC_create_6_engrave.md (E-K1). A USB signer transport and USB show-address. The Signers screen's registrations of later
epochs. The Plates and Signers contents. The Recovery manual and glossary pages. The glossary pass for words other
than "refuge". The calendar export (§11). The hot wallet. The explainer's panel drawings `[STOP-11]`.

## C9-20 Build impact

1. Phase A, rails and moves (C9-3), with the tests of C9-16's first eleven rows.
2. Phase B, steps 6 and 7 (C9-4, C9-5) `[STOP-1, STOP-2]`.
3. Phase C, step 8 (C9-6) `[STOP-3]`. Before any file is written, the build fact-checks the BIP 388 JSON form, the
   multipath key form and the name rule against Coldcard Edge's source at 825ab7d (wallet.py, descriptor.py) and
   mr-codec's `render::bip388_policy`, and records the facts in a report.
4. Phase D, step 9 and the finish (C9-7, C9-8) `[STOP-4, STOP-8]`. Its new TRACE rows, each shown failing before it
   passes: c69_register_file_no_node, c69_first_address_epoch_refused, c69_register_refuge_choice_bmo,
   c69_receive_waits_for_step9, c69_ticks_saved_reopen, c69_receive_waits_legacy, c69_step_record_unparsable,
   c69_register_typed_tip, c69_register_offline_copy_tick, c69_register_epoch_refused_at_mint_tip,
   c69_engrave_rows_per_string and c69_finish_runs_on_reopen (the code they need is not built at ae4f190).
5. Phase E, the explainer, the definitions, Settings and `app-settings` (C9-9 to C9-11) `[STOP-10 to STOP-12]`.
6. **The step record** `[STOP-7]` (amended by E-K5: it also keeps "seeds", "md1" and "end", design/SPEC_create_6_engrave.md E6-9). A Create-made finished setup item (item kind 3) gains one record, kind 0x000D
   (0x000B is the saved-PSBT note's, SP E11; 0x000C is held for the Restore roles record, rw FOLLOWUPS
   `screens-plan-r1-m8-kind-0x000b-collision`), home tier 2, added to `KNOWN_KINDS` so a save replaces it (E-C8).
   Every save of the item writes it. Its bytes are UTF-8 JSON: {"v":1, "engraved":[[<kit>,"<string>"],…],
   "closing":["<line>",…], "spot":[{"kit":<kit>,"string":"<string>","ranges":[[<a>,<b>],[<c>,<d>]],
   "misses":[<m>,<m>],"matched":true|false},…], "k":<k>, "e":<e>|null, "tip":[<height>,<median time>]|null,
   "seats":["registered"|"refused"|null,…], "first_address":true|false, "live":true|false, "done":[true|false,true|false,true|false,true|false],
   "misengraved":[[<kit>,"<string>"],…], "card_checked":true|false}. `<kit>` is the kit's
   0-based place in step 6's list; `<string>` is the row's string (C9-4 item 2), `label` for the label plate;
   "closing" holds the ticked lines of step 7 Part 2; `<m>` is a range's mismatch count, 0 to 2; "tip" is the tip e
   was computed at (C9-6 item 8); "seats" is in seat order. "done" holds steps 6 to 9 done (C9-3 item 2)
   in step order as the save found them; a reader without the card (C9-8 item 6, Continue's step) takes step n as done only while
   its flag and every earlier flag are true, and step 8 also needs "e" and every seat "registered", step 9 also "first_address".
   "misengraved" holds the rows a spot-check found misengraved and not yet ticked again (C9-5 item 4); the opened item shows
   them as needing attention with T-CE-15. Both keys are required. "card_checked" is the card check's tick (C9-3 item 7); a
   record without it (written before it) reads as ticked when "engraved" or "seeds" holds a tick, since engraving had
   begun and the closing step repeats the check, and as not ticked otherwise. An item with no such record has nothing of steps 6 to 9
   done and is not live. A record that does not parse is read as live with nothing of steps 6 to 9 done.
7. **One mr change, before phase C** (UI §4.1: a library grows what the GUI needs first,
   design/SPEC_ui_refugium_wallet.md@ae4f190:L1336-1341). mr-codec gains `api::member_policy`: `mr member --as policy`
   as a library call. Its request holds `MemberArgs`' fields less `--as` and `--for-spend`; its value is the
   desc_template and keys_info `Bip388Policy::for_registration` gave (mr:crates/mr-codec/src/render.rs@3815bb4e:L405);
   it prints what `mr member --as policy` prints and refuses where it refuses, a shape k > 0 through
   `Seating::bip388_policy_shape` (mr:crates/mr-codec/src/seating.rs@3815bb4e:L1373). `mr member` then calls it with no
   change to its flags or printed text, so the toolkit manual does not change. Owner: the mr work item
   `mr-api-member-policy` (its own spec, build and review in mnemonic-refugium); rw's mr pin moves to its merge before
   phase C starts.
8. **The first-address job (phase D).** refugium-view gains the job C9-7 item 3 runs (`create::first_address`, with
   call, run and done types as `balance::receive` has them), built from `restore::check::Inputs::export_request`,
   `wallet::wallet_descriptor`, `balance::receive::request` and the `AddressApi` seam with its
   `first_receivable_epoch`. No mr change.

## C9-21 What the gate checks

Every cite resolves. Every Q row occurs in its lines. Every B row occurs in its board. Every T-CE and T-HD id
named is defined once, and each defined one is named outside the table. TRACE names are unique `c69_` names. STOP ids
run without a gap, and each is named outside C9-18. Every test C9-16 names exists at ae4f190. There are no fenced code
blocks and no hedge words in C9-12.

## C9-22 What the gate does not check

That a text reads well or is the right decision. That a STOP's options are complete. That a TRACE row is achievable.
That C9-16 lists every test that changes (made with `git grep` at ae4f190). Board geometry. Coldcard behaviour (owed
to the build, C9-20 item 3).
