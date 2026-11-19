**⚠ 1 Important finding (I1: the boards' "12-month wait" texts are replaced by mr's day count; Brian should confirm).**

Claude Opus 5.5 (claude-opus-5-5), spec author, 2026-11-18. Brief: coordinator `briefs/author-screens-plan-spec.md`.

# Report: SPEC_screens_plan.md, author

## What was made

- `design/SPEC_screens_plan.md` (commit d76f450a, "Spec: screens plan (author)"), on branch `spec/screens-plan`, based on rw origin/main 331d9c50. It has sections SP-0 to SP-22: scope, rulings table, terms and the epoch rule, shell, entry, crumb and Esc, dashboard, Recheck balance, wallet screen, Receive, Send, Refresh the wait and Move forward, saved-PSBT note, Finding your way and the Recovery manual and glossary, 109 texts, 38 quote rows, 8 mr output rows, errata E1-E9, 12 author decisions, the tests that change, 18 TRACE rows, 2 STOPs and the not-in-this-spec list.
- `scripts/spec-gate-screens-plan.sh` and its `scripts/README.md` row, in the same commit. It takes the spec path as an argument, so it names no docs file and `ci/code-docs-check.sh` stays green without editing `.github/` or CODE_DOCS.

## Gate output (run, not described)

- Gate, first run (RED on real defects): exit 1 with 20 FAIL lines. Three quote rows had wrong lines: Q-12, Q-13, and Q-29. Eleven T-FW ids, Q-27, and M-01, M-02, M-05, M-06 and M-08 were never named outside their tables. The log is /scratch/cache/scp-gate-run1.log. Every one was fixed.
- Gate, final run: "counts: cites 44, quotes 38, mr lines 8, texts 109, quote ids 38, mr ids 8, trace rows 18, stops 2" and "spec-gate-screens-plan: PASS" (exit 0).
- Self-test: all 9 plants were caught, so each check can fail. The planted faults: a cite out of range; a quote that does not match; an mr line not in the run; an undefined text id; a duplicate TRACE name; a STOP numbering gap; a fenced code block; a hedge word; "Epoch I (epoch 0 in mr)". Ended "self-test: every plant caught".
- The mr run: the gate builds mr at 3815bb4e in the scratch worktree /scratch/cache/wt-mr-screens-gate, adds the test file tests/zz_screens_gate.rs there, and runs `cargo nextest run --locked -p mr-cli --test zz_screens_gate --no-capture`. Its output is in /scratch/cache/wt-mr-screens-gate.out. All 8 SP-16 lines were found.
- CI jobs this change touches:
  - `ci/run-decision-test.sh`: "run-decision tests: 81 passed, 0 failed".
  - `ci/code-docs-check.sh`: "ok (271 code files, 644 docs files, 27 listed as code)".
  - No Rust, toml or slint file changed, so the linux, windows, xvfb and regtest jobs build the same tree as origin/main. I did not re-run them.
  - Log: /scratch/cache/scp-final-gate.log.
- The gate does NOT check (from its header):
  - that a text reads well or is the right decision;
  - that a TRACE row's expected output is achievable (the build's RED/GREEN);
  - that the SP-17 errata are complete (only their quoted old text is checked, via SP-15);
  - cites to coordinator files (rulings are cited by number);
  - that SP-19's list of changing tests is complete (it was made by `git grep` at 331d9c50);
  - the boards' drawings;
  - mr behaviour beyond the SP-16 lines.

## Findings

- **I1 (Important, wording versus spec): "12-month wait" against UI §5.4.**
  - The ruled pass 2 Q9 texts and the R5 texts say "12 months" or "12-month wait".
  - UI §5.4 forbids the UI's own block-to-time conversion. The built `wait_text` (mr's `days_text` at 9 minutes a block) gives "328 days" for 52,560 blocks (Q-22).
  - The spec uses `<WAIT>` = `wait_text(N)` everywhere, and SP-18 item 4 says why: the boards' "12 months" was example data. I rephrased each ruled template to fit a "328 days" value (for example T-DB-05 "Opens <WAIT> after each deposit, or on a date").
  - Brian should see this, because the holder will read "328 days", not "12 months".
- **M1 (Minor): two gloss forms.** UI §5.4 writes "(mr epoch 3)" for commands and kit notes. Ruling 11-17 Q5 writes "(epoch 3 in mr)" on wallet screens. Erratum E1 keeps both, each in its own place.
- **M2 (Minor): built Receive is also fixed at epoch 0** (Q-27, receive.rs), not only Send's change. SP-9 moves it to d(k), and erratum E4 covers it.
- **M3 (Minor, owed outside this repo): the coordinator catalog needs a row for the gate script.** The row goes in `scripts/catalog/refugium-wallet.tsv`. I did not add it, because that file is in the coordinator repository and outside this brief's commits.
- **M4 (Minor, scope): many v1 screens remain unspecified.** These are the grid body, the variants and move-in, the Plates, Signers and Settings contents, the wallet visuals, Create steps 6-9 and the How Refugium works tour (SP-22). The v1 screen set needs these specs before the build is whole.

## Rulings against the UI spec (one line per ruling; detail in SP-1 and SP-17)

- GRID WALK Q1 → E2, E3. Q2 → E4. Q3 → E2. Q4 → no spec text affected. Q5 and Q6 → E2. Q7 → E8. Q8 → no spec text affected.
- Pass 1:
  - Q1 and Q2 → E4.
  - Q3 → no spec text affected.
  - Q4 → E5, E6.
  - Q5 RULED, Q6, Q7 → no spec text affected.
  - Q8 → not this spec's.
  - Q9 → E9, pending STOP-1.
  - Q10 → E3.
  - Q11, Q12, Q16, Q17 → no spec text affected here.
  - Q18 → E7.
  - Q19 → no spec text affected; follow-up recorded.
  - Q20 → E7.
- Pass 2:
  - Q1 → E1.
  - Q2 → E5, E6.
  - Q3 and Q4 → E7.
  - Q5 to Q10 → no spec text affected.
  - Q11 → not this spec's.
  - Q12 → no spec text affected.
  - Q13 → E2.

## Decided by the author (SP-18; with cites in the spec)

1. **Deposit epoch.** `first_receivable_epoch` at `min_lead` 180 (the UI lead). Every hand-out passes `guards.min_lead` 180.
2. **Open versus inside the lead.** A second `first_receivable_epoch` call at `min_lead` 0 (o) decides it. The GUI never parses a refusal and never does its own height arithmetic.
3. **`--accept-deadline`.** It is `guards.accept_deadline`, which I found at request.rs@3815bb4e:L653-654; the pass 2 designer could not find it. It is set only on the acknowledged refresh hand-out, at Continue.
4. **Wait lengths.** They use the built `wait_text` ("328 days"): see I1.
5. **Dates.** They use the built `when()`: "block H, estimated between A and B".
6. **Address checks.** Change, refresh and move targets each go through Receive's steps 1 to 4, so Core's address check guards every new output.
7. **Recheck balance on a wallet screen** that shows an address also re-runs the Receive read.
8. **The Receive here button reads "Show the next address".**
9. **A Refugium with one refuge skips the picker.**
10. **Move forward from an epoch later than d goes to e + 1.**
11. **Routes.** `Route::Dashboard` replaces Balance. `Route::Wallet` and `Route::Action` are new. `Route::RoundReceive` is removed and `Route::RoundSend` stays.
12. **The typed match.** It ignores letter case (Unicode lower case) and uses `split_whitespace`.

## STOPs (2)

- **STOP-1. Where the saved-PSBT note is kept between sessions.** The ruling says "local settings", but UI §10.3 says everything is kept in encrypted save files.
  - (a) The save item, encrypted. **Recommended.**
  - (b) A plain config file.
  - (c) This session only.
- **STOP-2. Controls whose targets are not built.** These are Plates, Signers, Settings, the Recovery manual, the glossary, and the How Refugium works tour with Finding your way.
  - (a) Each control opens a page that says only "Not in this version yet." **Recommended.**
  - (b) Hide each control until its target is built.
  - (c) Build this spec only after the content specs exist.

## WORDING_REVIEW lines (every new or changed text; not added to WORDING_REVIEW.md)

- T-SH-01 (rail captions, in order; GRID WALK Q6): Dashboard · Plates · Signers · Node · Settings
- T-SH-02 (crumb first part; pass 1 board D3): All refuges
- T-SH-03 (beside the crumb; pass 1 board D3): Esc up one level
- T-EN-01 (Restore step 6 last button; Create's finish; pass 1 Q10): Open your Refugium
- T-EN-02 (dashboard panel, no kept results; author): Open Restore, step 5
- T-DB-01 (dashboard title; author (the rail caption)): Dashboard
- T-DB-02 (dashboard total line; pass 1 board D1, author): Total in this Refugium: <TOTAL>, of which <UNCONFIRMED> unconfirmed
- T-DB-03 (dashboard total line, no read with amounts; pass 1 W-D2-3): Total in this Refugium: not read yet
- T-DB-04 (wait wallet cell with an epoch date; pass 2 Q9 (a)): opens <EPOCH WHEN> at the latest
- T-DB-05 (key line, wait wallets, some with a date; pass 2 Q9 (a)): Opens <WAIT> after each deposit, or on a date
- T-DB-06 (key line, wait wallets, none with a date; author, from T-DB-05): Opens <WAIT> after each deposit
- T-RB-01 (the read button; pass 1 Q4): Recheck balance
- T-RB-02 (read line; pass 2 W-R3-2): Read from Bitcoin Core at <hh:mm>, block <blocks>. Press Recheck balance to read again.
- T-RB-03 (§12.2 item 8; pass 2 W-R3-4): Press Recheck balance to read this Refugium's amounts.
- T-RB-04 (§12.2 item 6; pass 2 W-R3-4): Bitcoin Core is scanning this Refugium's wallet: <p> %. Press Recheck balance when it has finished.
- T-RB-05 (row R14, Syncing, a Balance read; author, from Q-11): Your node is still syncing (block <blocks> of <headers>). Press Recheck balance when it has caught up.
- T-RB-06 (under a shown address; pass 2 W-R3-3): Shown until a payment to it arrives. Before you give it to a second payer, press Recheck balance: once Bitcoin Core sees the first payment, Recheck balance gives a new address.
- T-RC-01 (picker title; pass 1 board D1): Receive into which refuge?
- T-RC-02 (picker lead; pass 1 board D1): Refugium gives you the next address of the epoch that takes deposits now, on that epoch's screen.
- T-RC-03 (picker row, date wallet; pass 1 board D1): <R>: deposits go to <E>, which opens to your heirs at <EPOCH WHEN>.
- T-RC-04 (picker row, wait wallet with a date; pass 2 Q9 (a)): <R>: deposits go to <E>. Each deposit opens to your heirs <WAIT> after it arrives, or at <EPOCH WHEN> if that comes first.
- T-RC-05 (picker row, wait wallet, no date; pass 1 board D1): <R>: deposits go to <E>. Each deposit opens to your heirs <WAIT> after it arrives.
- T-RC-06 (picker row, neither; author): <R>: deposits go to <E>.
- T-WS-01 (subtitle kind; pass 2 W-R5-1): opens <WAIT> after each deposit or on its date
- T-WS-02 (subtitle kind; pass 2 W-R5-1): opens <WAIT> after each deposit
- T-WS-03 (subtitle kind; pass 1 board D4): opens on a date
- T-WS-04 (open note heading; pass 2 W-R5-2): Your heirs can spend these coins now
- T-WS-05 (open note body; pass 1 W-D4-1, pass 2 W-R5-2): <E> opened to your heirs at <HEIGHT>, and it stays open: coins sent here later are open to your heirs at once. Move them forward to put them back under a later date.
- T-WS-06 (inside-the-lead note; author, from pass 1 W-D5-2): <E> opens to your heirs at <EPOCH WHEN>, about <DAYS TO DATE> from now, inside your lead time. Move these coins forward before then.
- T-WS-07 (wait card; author, from pass 2 W-R5-3): The oldest coins here open to your heirs at <OLDEST WHEN>.
- T-WS-08 (wait card, epoch date first; author, from pass 2 W-R5-3): <E> itself opens to your heirs at <EPOCH WHEN>, before that.
- T-WS-09 (date card; pass 1 board D4): Every coin in this wallet opens to your heirs at <EPOCH WHEN>.
- T-WS-10 (card, no coins; author): This wallet holds no coins.
- T-WS-11 (deposits lead; author, from pass 2 W-R5-3): Every deposit into this wallet opens to your heirs <WAIT> after it confirms.
- T-WS-12 (deposits lead, epoch date; pass 2 W-R5-3): Every deposit in this epoch is also open to your heirs from <EPOCH WHEN>.
- T-WS-13 (deposit row, confirmed; author): <AMOUNT> · opens to your heirs at <OPEN WHEN>
- T-WS-14 (deposit row, unconfirmed; author): <AMOUNT> · not confirmed yet: its wait starts when it confirms
- T-WS-15 (actions foot; pass 1 W-D3-1): Each shows you what changes and the fee, then saves the transaction for signing. Nothing moves until it is signed and sent.
- T-WS-16 (Receive off, not the deposit epoch; pass 1 W-D3-3): <R> takes deposits in <D> now, not here.
- T-WS-17 (button beside T-WS-16; pass 1 W-D3-3): Open <D>
- T-WS-18 (under T-WS-16; pass 1 W-D3-3): Refugium hands out each refuge's addresses in one epoch at a time.
- T-WS-19 (d(k) unknown; author): Refugium Wallet cannot tell which epoch of <R> takes deposits: mr refused, as shown below.
- T-WS-20 (Send, Refresh, Move off: no confirmed coins; author): This wallet has no confirmed coins yet.
- T-RH-01 (section heading; pass 1 Q2): Receive here
- T-RH-02 (section button; pass 1 Q2 (b)): Show the next address
- T-RH-03 (empty address box; author): Press Show the next address to see where to send coins into this wallet.
- T-RH-04 (No unused address; author, from Q-16): Every address 0 to 999 of <W> has received a payment. This version cannot hand out another.
- T-RH-05 (Addresses disagree; author, from Q-17): Refugium Wallet (mr) and Bitcoin Core derived different addresses for <W>, address <i>. Do not deposit to either. This is a bug in Refugium Wallet.
- T-RH-06 (No member; author, from Q-18): mr listed no receive descriptor for <W>. This version cannot hand out an address for it.
- T-SD-01 (Send crumb part and title; built): Send
- T-SD-02 (Send lead; pass 2 W-R1-1): Refugium builds the transaction and saves it as an unsigned PSBT file. Sign it on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version.
- T-SD-03 (From card; pass 2 W-R1-2): <W>, Main wallet: <CONFIRMED>
- T-SD-04 (under the From card; pass 2 W-R1-2): Send spends only from this wallet. To send from another one, open it from the dashboard.
- T-SD-05 (stays line, per variant with coins; pass 2 W-R1-3, Q3): Variant <s>'s <AMOUNT> in this epoch stays where it is.
- T-SD-06 (the everything choice; pass 2 Q3): Send everything from this wallet
- T-SD-07 (after a save; pass 1 Q18 (a)): A PSBT you build before this one confirms spends the same coins: only one of them can confirm.
- T-SD-08 (coins gone; pass 1 Q18 (a)): Balance's latest read no longer shows every coin this PSBT spends as confirmed. If this PSBT was signed and sent, that payment spent them: do not build it again. Otherwise this PSBT, and any copy saved, is refused by Bitcoin Core; build a new one.
- T-AC-01 (refresh crumb part and title; P14): Refresh the wait
- T-AC-02 (move crumb part and title; built boards): Move forward
- T-AC-03 (Refresh line; author, from pass 2 W-R5-4): Your coins stay in <E>, and each coin's wait starts again when the refresh confirms.
- T-AC-04 (Refresh line, open epoch; pass 2 W-R5-4): <E> stays open to your heirs.
- T-AC-05 (Refresh off, date wallet; pass 1 W-D4-2): <R> opens by date, so there is no wait to start again. Move forward moves these coins to a later date.
- T-AC-06 (Move line, target d; pass 2 W-R5-4): Your coins go to <GLOSS d>, the wallet that takes deposits now, with a later date.
- T-AC-07 (Move line, target e + 1; author): Your coins go to <GLOSS e+1>, the next epoch, with a later date.
- T-AC-08 (Move off, no epoch axis; author): <R> has one epoch only, so there is no later date to move to.
- T-AC-09 (step 1, unconfirmed coins; author): <UNCONFIRMED> not confirmed yet stays here. Once it confirms, do this again for it.
- T-AC-10 (stepper; pass 1 board D5): What changes · Save for signing
- T-AC-11 (step 1 lead, refresh; pass 2 W-R5-8): All <CONFIRMED> of confirmed coins in this wallet go to a new address of <E>, so each coin's wait starts again.
- T-AC-12 (step 1 lead, move; author): All <CONFIRMED> of confirmed coins in this wallet go to a new address of <GLOSS t>.
- T-AC-13 (box heading; pass 1 board D5): Signing and sending
- T-AC-14 (box line 1; pass 1 W-D5-1): When you continue, Refugium saves this transaction as an unsigned PSBT file. Sign it on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version.
- T-AC-15 (box line 2; pass 1 W-D5-1 (<PATHS> as the built not_signed)): It can be signed only by a path that spends at any time: <PATHS>.
- T-AC-16 (box line 3; pass 1 board D5): Nothing changes until the transaction is signed and sent.
- T-AC-17 (open block heading; pass 2 W-R5-5): Your heirs can spend these coins now, and this refresh does not change that
- T-AC-18 (open block body; pass 2 W-R5-5): <E> opened to your heirs at <HEIGHT>. A refresh keeps the coins in <E>: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms.
- T-AC-19 (open and inside-lead blocks; pass 2 W-R5-5, W-R5-9): To keep these coins closed to your heirs for a full wait, move them forward to <D>, the epoch that takes deposits now.
- T-AC-20 (block button; pass 2 W-R5-6): Move forward to <D> instead
- T-AC-21 (field label; pass 2 W-R5-7): To refresh anyway, type this sentence:
- T-AC-22 (the sentence; pass 1 Q5 RULED (Brian's words, binding)): I know my heir can spend this immediately
- T-AC-23 (under the field, no match; author, pass 2 Q6): Type the sentence above. Letter case and extra spaces do not matter.
- T-AC-24 (under the field, match; pass 2 W-R5-7): The sentence matches.
- T-AC-25 (beside Continue, open; pass 2 W-R5-7): Continue turns on when the sentence matches.
- T-AC-26 (inside-lead heading; pass 2 W-R5-9): <E> opens to your heirs at <EPOCH WHEN>, before this new wait ends
- T-AC-27 (inside-lead body; pass 2 W-R5-9, Q8): <E> opens to your heirs at <EPOCH WHEN>, about <DAYS TO DATE> from now, whatever the wait. A refresh starts each coin's <WAIT> wait again, but from <HEIGHT> your heirs can spend these coins, before that wait ends.
- T-AC-28 (the tick box; author, pass 2 Q8): I know my heir can spend this from <HEIGHT>, about <DAYS TO DATE> from now.
- T-AC-29 (beside Continue, inside lead; author): Continue turns on when the box is ticked.
- T-AC-30 (step 2 output mark; pass 1 W-D6-2): (<W>)
- T-AC-31 (after a save; pass 1 W-D6-4): Back to <E>
- T-AC-32 (step 2 before a save; pass 1 board D6): Back to What changes
- T-PN-01 (note heading, Send; pass 2 W-R1-5): You saved a PSBT that sends <AMOUNT> from this wallet
- T-PN-02 (note heading, refresh; author): You saved a PSBT that refreshes <AMOUNT> in this wallet
- T-PN-03 (note heading, move; pass 1 W-D6-5): You saved a PSBT that moves <AMOUNT> to <T>
- T-PN-04 (note body, Send and refresh; pass 2 W-R1-5): Until it is signed and sent, and its transaction confirms, its coins stay in this wallet. A PSBT you build before this one confirms spends the same coins: only one of them can confirm.
- T-PN-05 (note body, move; pass 1 W-D6-5): Until it is signed and sent, and its transaction confirms, these coins stay here. Once it confirms, they show in <T>. A PSBT you build before this one confirms spends the same coins: only one of them can confirm.
- T-FW-01 (page title; pass 2 W-R2-1): Finding your way in Refugium Wallet
- T-FW-02 (page lead; pass 2 W-R2-1): Everything starts at the dashboard. The rail on the left takes you to the five places of your Refugium. A click on a cell takes you into one wallet. The path at the top of a wallet screen, or the Esc key, takes you back up.
- T-FW-03 (item 1; pass 2 W-R2-2): Dashboard: home. Every time you open your Refugium you land here. It shows each refuge on one time line, and what needs you next.
- T-FW-04 (item 2; pass 2 W-R2-2): Plates. Every plate of your Refugium and when it was last checked. The Recovery manual button is at the top of this page.
- T-FW-05 (item 3; pass 2 W-R2-2): Signers. Which signer has each wallet's policy registered, as this app recorded it.
- T-FW-06 (item 4; pass 2 W-R2-2): Node. Your Bitcoin Core node. The mark at the foot of the rail says whether it is synced: amounts and addresses need it.
- T-FW-07 (item 5; pass 2 W-R2-2): Settings. This computer's settings, with rows for the Recovery manual and the glossary.
- T-FW-08 (item 6; pass 2 W-R2-2): Any cell opens its wallet. Click a cell to open that wallet: its balance, its wait or its date, and what you can do with it. Empty cells open too.
- T-FW-09 (item 7; pass 2 W-R2-2): Recheck balance. Reads this Refugium from your node again. The time of the last read is beside it.
- T-FW-10 (item 8; pass 2 W-R2-2): Receive. Pick a refuge, and Refugium opens the wallet that takes deposits now, with its next address.
- T-FW-11 (item 9; pass 2 W-R2-2): How Refugium works. The short tour of Refugium. The Recovery manual and the glossary open from it too.
- T-FW-12 (item 10; pass 2 W-R2-2): The path: where you are. All refuges, then the refuge, then the epoch. Click All refuges to go back to the dashboard, or the refuge's name to go back with its row picked out.
- T-FW-13 (item 11; pass 2 W-R2-2): Esc goes up one level. From an action to its wallet, from a wallet to the dashboard.
- T-FW-14 (item 12; pass 2 W-R2-2): This wallet's actions. Refresh the wait and Move forward each open a screen of two steps: what changes, then save for signing. When you finish, you come back to this wallet.
- T-FW-15 (item 13; pass 2 W-R2-2): Send. Sends from this wallet only, the same way: build, save for signing, then back here.

Counts: Critical 0 · Important 1 · Minor 4 · Nit 0 · STOPs 2 (Claude Opus 5.5, claude-opus-5-5)
