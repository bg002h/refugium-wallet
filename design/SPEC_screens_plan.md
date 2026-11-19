# SPEC: screens plan, the v1 screen set in the new shell (mr-gui)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-18. Workstream "screens-plan" (Brian 2026-11-18: "Screens-plan is a good name").

## SP-0 Status, base and scope

- Base: refugium-wallet `331d9c50` (origin/main, PR #135). mr-codec pin `3815bb4e` (Cargo.lock). Every rw cite is `path@331d9c50:Lnnn[-mmm]`; every mr cite is `mr:path@3815bb4e:Lnnn[-mmm]`. `scripts/spec-gate-screens-plan.sh design/SPEC_screens_plan.md` (and `--self-test design/SPEC_screens_plan.md`) resolves every cite, checks every quote row (SP-15) against its cited lines, runs `mr` at the pin for every mr output row (SP-16), and checks this document's ids, rows and STOPs.
- Status: DRAFT with 2 STOPs open (SP-21). Text marked "STOP-n" is not built until Brian answers.
- Inputs (binding, newest wins): coordinator `status/screens-designer-qs.md` (pass 1 Q1-Q20, Q5 RULED, pass 2 Q1-Q13, I1 withdrawn); `status/design-pre-brainstorm-visual.md` GRID WALK Q1-Q9 (Q9 reopened, then pass 2 Q13); boards pass 1 (D1-D9) and pass 2 (R1-R5), which are drafts that rulings beat; `agent-reports/recon-screens-epoch-rules.md`. Rulings are cited by their number in those files (the gate does not read them).
- Naming: mr epoch 0 is "Origin", mr epoch n is "Epoch <Roman n>" (built `epoch_title`, Q-01; UI §5.4). The boards' "Epoch I" for the first epoch is a board defect (pass 2 I1 withdrawn): this spec says Origin, and every other epoch carries mr's own n.
- In this spec: the shell (icon rail, top bar, window minimum), the ways into the dashboard, breadcrumb and Esc, the dashboard as home (its header, its no-sums panel, cell clicks, the Rainy-day date texts), Recheck balance, the wallet screen (header, notes, cards' texts, actions, Receive here), Receive (dashboard header and wallet), Send in the new shell and its change, Refresh the wait and Move forward (confirm step 1, the acknowledgements, step 2 save), the saved-PSBT note, the "Finding your way" page, and where the Recovery manual and the glossary are reached.
- Not in this spec (owner in SP-22): the grid body (cell faces, rings, bars, tags, hover card, order menu and reorder, arrival banner, key, footer totals), the variant stack and "Move them into this wallet", the contents of Plates, Signers and Settings, the "How Refugium works" tour panels, the Recovery manual pages, the glossary, Create steps 6-9, the narrow-window details beyond SP-3.

## SP-1 Rulings applied, and the UI spec text each one affects

| ruling | applied in | UI spec text affected |
|---|---|---|
| GRID WALK Q1 (grid is home; Balance becomes the wallet screen) | SP-4, SP-6, SP-8 | E2, E3 |
| GRID WALK Q2 (Receive in both places, standing rule's epoch) | SP-9 | E4 |
| GRID WALK Q3 (return to the same wallet; breadcrumb; Esc up) | SP-5, SP-10, SP-11 | E2 |
| GRID WALK Q4 (empty cell opens its wallet) | SP-6 | no spec text affected |
| GRID WALK Q5, Q6 (icon rail, five items) | SP-3 | E2 |
| GRID WALK Q7 (Refresh / Move forward save a PSBT) | SP-11 | E7, E8 |
| GRID WALK Q8 (a) wallet Receive scrolls and focuses; (c) no All addresses; (d) hover glossary line plain; (e) one Refugium per window | SP-8, SP-9 | no spec text affected |
| pass 1 Q1 (header Receive opens the wallet with Receive pressed) | SP-9 | E4 |
| pass 1 Q2 (Receive here order: heading, new-address control, address box, warnings and mr output) | SP-9 | E4 |
| pass 1 Q3 (crumb refuge part: grid with that row focused) | SP-5 | no spec text affected |
| pass 1 Q4 and pass 2 Q2 ("Recheck balance", dashboard and every wallet header) | SP-7 | E5, E6 |
| pass 1 Q5 RULED (refresh an older epoch after a warning and a typed acknowledgement; --accept-deadline) | SP-11 | no spec text affected (no UI spec text covers it) |
| pass 1 Q6 (Move forward goes to the epoch that takes deposits now) | SP-11 | no spec text affected |
| pass 1 Q7 (action screens add a fourth crumb part; rail screens none) | SP-5 | no spec text affected |
| pass 1 Q8 (move-in registration line) | not this spec's (SP-22, move-in) | none here |
| pass 1 Q9 (saved-PSBT note kept until its coins move or dismissed) | SP-12 | E9 (pending STOP-1) |
| pass 1 Q10 (Restore step 6 last button "Open your Refugium") | SP-4 | E3 |
| pass 1 Q11 (Create's finish runs the watch step, opens the grid) | SP-4 (recorded for Create step 9) | no spec text affected here |
| pass 1 Q12 (Recovery manual from Plates, Settings, How Refugium works; glossary from Settings and How Refugium works) | SP-13 | no spec text affected |
| pass 1 Q16 (13 px captions) | SP-3 | E2 |
| pass 1 Q17 (grid with no sums: lines and actions only) | SP-6 | no spec text affected |
| pass 1 Q18 (a) (SAME_COINS_TEXT and COINS_GONE_TEXT rewrites) | SP-10 | E7 |
| pass 1 Q19 (deposit epoch = mr's current behaviour; follow-up to test it) | SP-2, SP-22 | no spec text affected |
| pass 1 Q20 (Send in the new shell; a navigation overview) | SP-10, SP-13 | E7 |
| pass 2 Q1 (gloss keeps the Roman value) | SP-8 | E1 |
| pass 2 Q3 ("Send everything from this wallet" and a stays line) | SP-10 | E7 |
| pass 2 Q4 (Send's change stays in its refuge, earliest epoch mr still hands out; built epoch-0 change is a defect) | SP-10 | E7 |
| pass 2 Q5 (Move forward on the deposit epoch goes to the next later epoch) | SP-11 | no spec text affected |
| pass 2 Q6 (typed match: ignore letter case and extra spaces, paste allowed, every refresh) | SP-11 | no spec text affected |
| pass 2 Q7 (sentence keeps "my heir"; warnings keep "your heirs") | SP-11 | no spec text affected |
| pass 2 Q8 (inside the lead: a tick box with an accurate warning) | SP-11 | no spec text affected |
| pass 2 Q9 (Rainy-day date on cells and picker) | SP-6, SP-9 | no spec text affected |
| pass 2 Q10 (Esc on rail screens goes to the dashboard) | SP-5 | no spec text affected |
| pass 2 Q11 (Activity's Opens column kept at 960 px) | not this spec's (wallet visuals, SP-22) | none here |
| pass 2 Q12 ("Finding your way" page from How Refugium works) | SP-13 | no spec text affected |
| pass 2 Q13 (top bar below 1200 px, window minimum 960 px, never auto-hides) | SP-3 | E2 |
| walk-1118 Q5 (a button dims while its own short job runs) | SP-7 | no spec text affected |
| warn-not-refuse, definite words | SP-11, SP-14 | no spec text affected |

## SP-2 Terms and the epoch rule

- **Refugium**: the card opened in this window (one per window, GRID WALK Q8 (e)). **Refuge k**: mr's shape k. **Epoch e**: mr epoch e (0 = Origin).
- **Wallet (k, e)**: the Main wallet of refuge k in epoch e, mr member (e, 0) of shape k: its receive `WatchDescriptor` is the one whose label begins `member (e, 0) ` and whose last `; ` part is `shape k (id ...)` (as the built change rule finds shape k's member, Q-20). Members (e, s) with s above 0 are refuge k's hidden variants in epoch e (v1 hidden-variants version); they are counted in the dashboard and named in Send's stays line (SP-10) only.
- **The lead L**: 180 days, the UI spec's default lead (Q-21). v1 has no lead editor.
- **The deposit epoch d(k)**: `api::first_receivable_epoch` with refuge k's `shape` (`None` for shape 0), the read's tip and `min_lead` 180 (mr:crates/mr-codec/src/api.rs@3815bb4e:L291-305; mr:crates/mr-codec/src/eval.rs@3815bb4e:L963-968): the smallest e whose every deadline is at least L after the tip. This is mr's current rule, `mr current --lead 180d` (recon Q19; run M-07). It is "the earliest epoch mr still hands out" at the lead.
- **The first unopened epoch o(k)**: the same call with `min_lead` 0. An epoch e below o(k) has a deadline the tip has passed (mr's "already past", mr:crates/mr-codec/src/guard.rs@3815bb4e:L2386-2390). On the SP-16 run, `address` refuses Origin with M-01 and names the override M-02, and refuses Epoch I at a 180-day min-lead with M-05: so o = 1 and d = 2 there.
- **Each epoch's kind** (from o and d only; the GUI never compares heights itself): **open** when e < o; **inside the lead** when o <= e < d; **takes deposits** when e = d; **later** when e > d.
- **A wait wallet**: its receive label has a part containing `each UTXO's confirmation + ` (mr's relative lock text, mr:crates/mr-codec/src/export.rs@3815bb4e:L951-958). Its **wait** N is that part's block count; `<WAIT>` is the built `wait_text(N)` ("328 days" for 52,560 blocks, Q-22). A wallet with no such part is a **date wallet**.
- **The epoch date**: the smallest `from height H` value among the receive label's parts (mr:crates/mr-codec/src/export.rs@3815bb4e:L940-949). `<EPOCH WHEN>` is the built `when(H, dating)` with the latest read's tip ("block 1,312,560, estimated between 2036-02-21 and 2036-02-28", Q-23). A label with no `from height` part has **no epoch date**. `<HEIGHT>` is `block(H)` ("block 1,260,000").
- **`<DAYS TO DATE>`**: `wait_text(H - blocks)`, blocks from the latest read: the same library rule mr uses for its lead (9 minutes a block), never the UI's own conversion.
- **`<E>`**: the built `epoch_title(e)` ("Origin", "Epoch II"). **`<GLOSS e>`**: "<E> (epoch e in mr)", for example "Epoch II (epoch 2 in mr)" and "Origin (epoch 0 in mr)". **`<R>`**: refuge k's built title part (its kit-note name, else its shape words, Q-24), as written, not in capitals. **`<W>`**: "<R>, <E>".
- **Amounts**: the built `sbtc` form, 8 decimals and "sBTC" (UI §5.4). `<CONFIRMED>` is the sum of wallet (k, e)'s counted outputs with 1 or more confirmations in the latest read; `<UNCONFIRMED>` the sum with 0.
- **A read with amounts**: a Balance read that UI §12.2 "What Balance shows" lets show amounts (renamed Recheck balance read, SP-7).

## SP-3 The shell

- An opened Refugium (the dashboard, every wallet screen, every action screen, Plates, Signers, Node and Settings reached from the rail) shows the **icon rail**: five items, top to bottom, with these captions under the icons: T-SH-01. Each caption is 13 px; the rail is 88 px wide. The node mark sits at the rail's foot: the built node state name (§4.2.1) beside an ice dot (Synced), an amber X (any state that needs the holder) or a dim dot (Not connected) (design rules Q1, walk Q2).
- Rail targets: Dashboard -> the dashboard (SP-6); Plates, Signers, Settings -> their screens (contents not this spec's, STOP-2); Node -> the built Node screen, whose "Continue" returns to the screen the rail left.
- The item of the screen shown is marked selected (bright border, `accessible-checked`); wallet and action screens mark Dashboard.
- **Width.** At 1200 px and wider the rail is on the left. Below 1200 px the same five items and the node mark move into a top bar, icon and caption side by side, the node mark at its right end. The rail never hides. The window's minimum width is 960 px (pass 2 Q13).
- Start, Create (its 1-9 step rail) and Restore (its 1-6 step rail) keep their own rails and never show the icon rail (GRID WALK Q5).

## SP-4 Ways into the dashboard

1. **Restore step 6.** Its last button reads T-EN-01 (was "Continue", Q-02). Enabled exactly when the built Continue is (the run ended at Watching). It opens the dashboard and starts a Recheck balance read there (as "Continue" started Balance's read).
2. **Open saved work, a Restore item.** Opening it lands on the dashboard (GRID WALK Q1). Without kept results the dashboard shows the no-sums panel (SP-6) with the built check-again text (Q-03) and the button T-EN-02, which opens Restore at step 5 with the item's inputs.
3. **Create's finish** (Create step 9, not built): its last button reads T-EN-01, runs Restore's watch step itself, then opens the dashboard (pass 1 Q11). It is built with Create step 9 (SP-22), not in this spec's build.
4. From the dashboard, Back to Start is the built close question path: the rail has no Start item; the window's built "Switch Refugium" path (`switch-profile`) stays where it is today.

## SP-5 Breadcrumb and Esc

- Every wallet screen shows the crumb "All refuges › <R> › <E>" (T-SH-02) at the top left, with T-SH-03 beside it. Every action screen (Send, Refresh the wait, Move forward) adds a fourth part: its title (T-SD-01, T-AC-01 or T-AC-02). The dashboard and the rail screens carry no crumb (pass 1 Q7).
- Every part except the last is a button: "All refuges" opens the dashboard; "<R>" opens the dashboard with refuge k's row focused (its first cell given keyboard focus and scrolled into view, pass 1 Q3); "<E>" (on an action screen) opens wallet (k, e).
- **Esc** goes up one level: action screen -> its wallet screen (as Cancel, SP-10 and SP-11); wallet screen -> dashboard; Plates, Signers, Node and Settings reached from the rail -> dashboard (pass 2 Q10); on the dashboard Esc does nothing. While a modal (the picker, a save dialog, a close question) is open, Esc closes that modal only. Esc on an action screen drops what the screen built and anything typed (a PSBT not yet saved is dropped, as a field change does today, UI §12.3).

## SP-6 The dashboard (home)

- **Header**, left: the title T-DB-01. Right, top to bottom: the total line T-DB-02 (amounts: confirmed plus unconfirmed of every counted output; the "of which" part only when the unconfirmed sum is above 0), under it the read line T-RB-02, then three stacked buttons: T-RB-01 (the only one with the bright border), "Receive", "How Refugium works" (pass 2 R3 F1 placement, pass 1 Q4 finding).
- **Without a read with amounts**, the total line reads T-DB-03, the read line is not shown, and the grid panel shows, in place of the grid, the first applicable text of UI §12.2 "What Balance shows" items 1 to 8 (texts as SP-7 renames them), with the elapsed-time display where that item has one. "Receive" is then disabled with that same text as its reason. Recheck balance is enabled exactly when Balance's built Refresh was. With no kept results the panel adds the button T-EN-02 (SP-4). Nothing else is drawn in the panel (pass 1 Q17).
- **With amounts**, the panel shows the grid (body not this spec's). A click, Enter or Space on any cell, empty or funded, opens wallet (k, e) (GRID WALK Q4).
- **The Rainy-day date texts (pass 2 Q9)**, for a wait wallet that has an epoch date: its cell adds the line T-DB-04; the key's line for wait wallets reads T-DB-05 when any wait wallet on the grid has an epoch date, else T-DB-06; the picker row is T-RC-04 (SP-9).
- **"How Refugium works"** opens the tour (not this spec's) and is the way to "Finding your way" (SP-13).
- The getbalances check line (Q-07) shows under the grid, as on Balance.

## SP-7 Recheck balance

- The read button is labelled T-RB-01 everywhere it was "Refresh" (Q-04). A Recheck balance read is the built Balance read, unchanged (UI §12.2 "Reads"): same calls, same conditions, never by itself. It runs when the dashboard opens from SP-4 item 1, and on a press.
- While its own read runs the button dims (walk-1118 Q5) and no other text appears. While another job runs it is disabled with that job's line (UI §4.2.1).
- Texts that change: Q-04 -> T-RB-01; Q-05 -> T-RB-03; Q-06 -> T-RB-04; Q-08 -> T-RB-02; Q-09 -> T-RB-06. The job button of a Balance read in row R14's texts becomes T-RB-01 (Q-10, Q-11), so the Syncing text reads T-RB-05.
- On a wallet screen, Recheck balance sits at the header's right with its read line, as on the dashboard. When that screen's Receive here shows an address, a press runs the Balance read and, when that read ends with amounts, the Receive read for the same wallet (the section's address is replaced by the read's result, SP-9). One press, two jobs in a row; the button stays dimmed until the second ends.

## SP-8 The wallet screen

Opened from a cell, the picker (SP-9), the crumb, or after an action (SP-10, SP-11). It shows wallet (k, e) in the shell, with the crumb (SP-5). Top to bottom:

1. **Header.** Title: <R>. Subtitle: "<GLOSS e> · Main wallet · <KIND>", where <KIND> is T-WS-01 (wait wallet with an epoch date), T-WS-02 (wait wallet without), T-WS-03 (date wallet with an epoch date), or nothing (and its " · " goes) for a wallet with neither. Right: Recheck balance and its read line (SP-7).
2. **Notes**, only one, by the epoch's kind: open: T-WS-04 (heading) and T-WS-05, amber, solid; inside the lead: T-WS-06, amber, outlined. Takes deposits and later: none.
3. **Saved-PSBT notes** of this wallet (SP-12).
4. **The wait or date card.** A wait wallet with counted confirmed outputs: T-WS-07, then T-WS-08 only when the epoch date's H is below the oldest coin's open height. A date wallet with coins and an epoch date: T-WS-09. Any wallet with no counted output: T-WS-10. The oldest coin is the confirmed counted output with the most confirmations c; its open height is (blocks - c + 1) + N.
5. **Deposits** (wait wallets only): the lead T-WS-11, then T-WS-12 only when the wallet has an epoch date; then one row per counted output, newest first: T-WS-13 (confirmed) or T-WS-14 (unconfirmed).
6. **Actions card**: the buttons "Receive", "Send", "Refresh the wait", "Move forward", each with its line or its off reason beside it (below), then the foot T-WS-15.
7. **Receive here** (SP-9).

Action lines and states (every off control is shown at 0.5 with its reason beside it, G3):

| control | on when | its line when on | off reason |
|---|---|---|---|
| Receive | a read with amounts, and e = d(k) | none | no read with amounts: the panel's text (SP-6); e is not d(k): T-WS-16, with the button T-WS-17 (opens wallet (k, d(k))) and T-WS-18; d(k) unknown (first_receivable_epoch refused): T-WS-19 and mr's panel |
| Send | a read with amounts, wallet (k, e) has confirmed counted outputs, its receive descriptor begins `wsh(`, and its label has a part ending ` any time` | none | no read with amounts: the panel's text; no confirmed outputs: T-WS-20; `tr(`: the built taproot text (Q-12); no any-time part: the built no-any-time text (Q-13) |
| Refresh the wait | as Send, and the wallet is a wait wallet | T-AC-03, and for an open epoch also T-AC-04 | as Send's; a date wallet: T-AC-05 |
| Move forward | as Send, and the target epoch (SP-11) exists | T-AC-06 (target d(k)) or T-AC-07 (target e + 1) | as Send's; the kept export lists no member of refuge k at any epoch but 0 (a card with no epoch axis, recon case C): T-AC-08. A target wallet missing from the export stops Continue with T-RH-06 |

## SP-9 Receive

**From the dashboard header.** "Receive" opens the picker (title T-RC-01, lead T-RC-02, one row per refuge in the grid's row order, then "Cancel"). A row names its deposit epoch: T-RC-03 (date wallet with an epoch date), T-RC-04 (wait wallet with an epoch date), T-RC-05 (wait wallet without), T-RC-06 (neither); a refuge whose d(k) is unknown shows T-WS-19, greyed. Choosing a row opens wallet (k, d(k)) with Receive pressed (pass 1 Q1). A Refugium with one refuge skips the picker: "Receive" opens wallet (0, d(0)) with Receive pressed (minimize-user-work).

**On the wallet screen.** The actions card's "Receive" scrolls to the Receive here section, focuses its button, and, when the section shows no address yet, presses it (GRID WALK Q8 (a)). The section, top to bottom (pass 1 Q2): the heading T-RH-01; the button T-RH-02; a read-only text box (IBM Plex Mono) holding the address, or at rest T-RH-03 in it, dim; "Copy" (built, the clipboard rule of §8 step 9); the amber lines (the built signer trailer, Q-14, and no-signer text, Q-15; after "Checked, not every seat tied", verify's last line); T-RB-06; then mr's panel (built `mr_panel`, every line the hand-out printed). Off (e is not d(k)): the section shows the Receive off reason (SP-8) instead of the button and box.

**The hand-out.** A press of T-RH-02 runs a Receive read (the built job, UI §12.2 "Receive" steps 1 to 4) on wallet (k, d(k)) instead of member (0, 0) (the built request is fixed at epoch 0, Q-27): step 1 takes wallet (k, d(k))'s receive descriptor (SP-2); step 3 runs `api::address` with `epoch` d(k), `slot` 0, `shape` k (`None` for 0), `index` i, `change` false, the read's tip and `guards.min_lead` 180, `guards.accept_deadline` false; every other field as built. Its states and texts are the built ones with the wallet named: No unused address T-RH-04 (was Q-16), Addresses disagree T-RH-05 (was Q-17), No member T-RH-06 (was Q-18). The address stays until the next Receive read or until the holder leaves the screen.

## SP-10 Send in the new shell

- Opened from wallet (k, e)'s "Send" (SP-8). The crumb's fourth part is T-SD-01. The lead T-SD-02 heads the screen.
- **From** is fixed, a card, not a list: T-SD-03, then T-SD-04. When refuge k's members (e, s), s above 0, hold counted coins, one line per such member: T-SD-05.
- The fields Pay to, Amount, the everything choice and Fee rate, Build, Review, Save and every refusal are the built ones (UI §12.3) with: the everything label T-SD-06 (was Q-19); the same-coins line T-SD-07 (was Q-25); the coins-gone text T-SD-08 (was Q-26).
- **Change** (pass 2 Q4; fixes the built epoch-0 change, Q-20): as UI §12.3 "Change address", on the change descriptor of wallet (k, d(k)) (d read by Build after its tip call, with that tip), with `api::address` given `epoch` d(k), `change` true, `shape` k (`None` for 0), `guards.min_lead` 180, `guards.accept_deadline` false and Build's tip. Its refusals and states stop Build as today, with T-RH-04 to T-RH-06 naming wallet (k, d(k)). The change mark stays the built "Change, back to this Refugium".
- "Back" (built) and "Cancel" are one button, "Back", which returns to wallet (k, e) (GRID WALK Q3); Esc does the same (SP-5). After a save, the same button returns there and the wallet shows the saved-PSBT note (SP-12).

## SP-11 Refresh the wait and Move forward

**What each moves.** All of wallet (k, e)'s counted outputs with 1 or more confirmations, as inputs, to one output (the inputs' sum, fee subtracted, `subtractFeeFromOutputs` [0]), with no change. Hidden variants' coins never move here. Unconfirmed outputs stay; when there are any, step 1 shows T-AC-09.

**The target.** Refresh the wait: wallet (k, e) itself. Move forward: wallet (k, d(k)) when e < d(k) (pass 1 Q6); wallet (k, e + 1) when e >= d(k) (pass 2 Q5).

**Step 1, "What changes"** (crumb part T-AC-01 or T-AC-02). The stepper reads T-AC-10. Top to bottom: the lead (T-AC-11 refresh, T-AC-12 move); T-AC-09 when it applies; the acknowledgement block (refresh only, below); the Fee rate field (the built field, refusal and rules, UI §12.3); the box headed T-AC-13 holding T-AC-14, T-AC-15 and T-AC-16; then "Cancel" and "Continue". Cancel and Esc return to wallet (k, e) and keep nothing.

**The acknowledgement block** (refresh only; Move forward never needs one, since its target is d(k) or later):

- **Open epoch** (e < o): amber block: heading T-AC-17, body T-AC-18, T-AC-19, the button T-AC-20 (opens Move forward's step 1 for this wallet), the field label T-AC-21, the sentence T-AC-22 shown once, a text field (empty on every open), and under it T-AC-23 until it matches, T-AC-24 once it matches. The field matches when its text, with leading and trailing white space removed and every run of white space inside made one space, equals T-AC-22 ignoring letter case (Unicode lower case of both). Paste is allowed. Beside Continue while off: T-AC-25 (pass 1 Q5 RULED; pass 2 Q6, Q7).
- **Inside the lead** (o <= e < d): amber block: heading T-AC-26, body T-AC-27, T-AC-19, the button T-AC-20, then one tick box labelled T-AC-28, unticked on every open. Beside Continue while off: T-AC-29 (pass 2 Q8).
- **Takes deposits or later**: no block.

**Continue** is on when the fee rate is accepted, the block (if any) is satisfied, and no job runs; otherwise off with the first that applies of: the running job's line, T-AC-25 or T-AC-29, the Fee rate refusal text. Continue runs one Build job (the built job, UI §12.3 order) with these differences: the target address replaces the change address step: Receive's steps 1 to 4 on the target wallet's receive descriptor, with `api::address` given `epoch` the target's, `slot` 0, `shape` k, `change` false, `guards.min_lead` 180, and `guards.accept_deadline` true exactly when the action is a refresh of an open or inside-the-lead epoch (else false); `walletcreatefundedpsbt` gets every confirmed output of wallet (k, e) as inputs, `outputs` [{target address: inputs' sum}], `subtractFeeFromOutputs` [0], no `changeAddress`; `getaddressinfo` and its own-address warning are not run (the target is always this Refugium's; pass 2 architect 6). The hand-out runs only at Continue, so a cancelled step 1 hands out nothing. A refusal or error leaves step 1 with that state's text under the buttons, its fields and the acknowledgement kept.

**Step 2, "Save for signing".** The built Review lines (outputs, fee, inputs, "Not signed"), with the one output marked T-AC-30 instead of the change mark; mr's panel with every line the hand-out printed (for an open epoch it carries mr's warnings, for example M-03 and M-04; for an inside-the-lead epoch M-06; for the deposit epoch only lines such as M-08); "Save unsigned PSBT…" (built save dialog). After a save: the built "Saved to <path>." and T-SD-07, then the button T-AC-31. Before a save the button T-AC-32 returns to step 1 with its fields and acknowledgement kept and the PSBT dropped; Esc does the same. After a save, T-AC-31 and Esc open wallet (k, e), which shows the saved-PSBT note (GRID WALK Q3, Q7).

## SP-12 The saved-PSBT note

- A save (Send, Refresh the wait, Move forward) adds a note to the From wallet's screen, newest first: heading T-PN-01 (Send), T-PN-02 (refresh) or T-PN-03 (move), the body T-PN-04 (Send, refresh) or T-PN-05 (move), and "Dismiss".
- It goes when the holder presses Dismiss, or when a read with amounts lists none of the PSBT's inputs (its coins moved). Nothing else removes it; a later save of another PSBT adds a second note.
- Where it is kept between sessions: STOP-1.

## SP-13 Finding your way, the Recovery manual and the glossary

- **"Finding your way"** is a page reached from "How Refugium works" (pass 2 Q12): title T-FW-01, lead T-FW-02, then thirteen items, each a bold name and a line, in this order: T-FW-03, T-FW-04, T-FW-05, T-FW-06, T-FW-07, T-FW-08, T-FW-09, T-FW-10, T-FW-11, T-FW-12, T-FW-13, T-FW-14, T-FW-15. It carries no crumb; Esc and its "Close" return to where it was opened from.
- **The Recovery manual** is reached from a "Recovery manual" button in the Plates header, a "Recovery manual" row in Settings, and a "Recovery manual" entry in "How Refugium works" (pass 1 Q12). **The glossary** is reached from a "Glossary" row in Settings and a "Glossary" entry in "How Refugium works". None of these targets is built (STOP-2).

## SP-14 Texts (every new or changed holder-visible text)

Placeholders are SP-2's. Every text is plain text in the build; "heading" marks a bold first line.

| id | where | text | source |
|---|---|---|---|
| T-SH-01 | rail captions, in order | Dashboard · Plates · Signers · Node · Settings | GRID WALK Q6 |
| T-SH-02 | crumb first part | All refuges | pass 1 board D3 |
| T-SH-03 | beside the crumb | Esc up one level | pass 1 board D3 |
| T-EN-01 | Restore step 6 last button; Create's finish | Open your Refugium | pass 1 Q10 |
| T-EN-02 | dashboard panel, no kept results | Open Restore, step 5 | author |
| T-DB-01 | dashboard title | Dashboard | author (the rail caption) |
| T-DB-02 | dashboard total line | Total in this Refugium: <TOTAL>, of which <UNCONFIRMED> unconfirmed | pass 1 board D1, author |
| T-DB-03 | dashboard total line, no read with amounts | Total in this Refugium: not read yet | pass 1 W-D2-3 |
| T-DB-04 | wait wallet cell with an epoch date | opens <EPOCH WHEN> at the latest | pass 2 Q9 (a) |
| T-DB-05 | key line, wait wallets, some with a date | Opens <WAIT> after each deposit, or on a date | pass 2 Q9 (a) |
| T-DB-06 | key line, wait wallets, none with a date | Opens <WAIT> after each deposit | author, from T-DB-05 |
| T-RB-01 | the read button | Recheck balance | pass 1 Q4 |
| T-RB-02 | read line | Read from Bitcoin Core at <hh:mm>, block <blocks>. Press Recheck balance to read again. | pass 2 W-R3-2 |
| T-RB-03 | §12.2 item 8 | Press Recheck balance to read this Refugium's amounts. | pass 2 W-R3-4 |
| T-RB-04 | §12.2 item 6 | Bitcoin Core is scanning this Refugium's wallet: <p> %. Press Recheck balance when it has finished. | pass 2 W-R3-4 |
| T-RB-05 | row R14, Syncing, a Balance read | Your node is still syncing (block <blocks> of <headers>). Press Recheck balance when it has caught up. | author, from Q-11 |
| T-RB-06 | under a shown address | Shown until a payment to it arrives. Before you give it to a second payer, press Recheck balance: once Bitcoin Core sees the first payment, Recheck balance gives a new address. | pass 2 W-R3-3 |
| T-RC-01 | picker title | Receive into which refuge? | pass 1 board D1 |
| T-RC-02 | picker lead | Refugium gives you the next address of the epoch that takes deposits now, on that epoch's screen. | pass 1 board D1 |
| T-RC-03 | picker row, date wallet | <R>: deposits go to <E>, which opens to your heirs at <EPOCH WHEN>. | pass 1 board D1 |
| T-RC-04 | picker row, wait wallet with a date | <R>: deposits go to <E>. Each deposit opens to your heirs <WAIT> after it arrives, or at <EPOCH WHEN> if that comes first. | pass 2 Q9 (a) |
| T-RC-05 | picker row, wait wallet, no date | <R>: deposits go to <E>. Each deposit opens to your heirs <WAIT> after it arrives. | pass 1 board D1 |
| T-RC-06 | picker row, neither | <R>: deposits go to <E>. | author |
| T-WS-01 | subtitle kind | opens <WAIT> after each deposit or on its date | pass 2 W-R5-1 |
| T-WS-02 | subtitle kind | opens <WAIT> after each deposit | pass 2 W-R5-1 |
| T-WS-03 | subtitle kind | opens on a date | pass 1 board D4 |
| T-WS-04 | open note heading | Your heirs can spend these coins now | pass 2 W-R5-2 |
| T-WS-05 | open note body | <E> opened to your heirs at <HEIGHT>, and it stays open: coins sent here later are open to your heirs at once. Move them forward to put them back under a later date. | pass 1 W-D4-1, pass 2 W-R5-2 |
| T-WS-06 | inside-the-lead note | <E> opens to your heirs at <EPOCH WHEN>, about <DAYS TO DATE> from now, inside your lead time. Move these coins forward before then. | author, from pass 1 W-D5-2 |
| T-WS-07 | wait card | The oldest coins here open to your heirs at <OLDEST WHEN>. | author, from pass 2 W-R5-3 |
| T-WS-08 | wait card, epoch date first | <E> itself opens to your heirs at <EPOCH WHEN>, before that. | author, from pass 2 W-R5-3 |
| T-WS-09 | date card | Every coin in this wallet opens to your heirs at <EPOCH WHEN>. | pass 1 board D4 |
| T-WS-10 | card, no coins | This wallet holds no coins. | author |
| T-WS-11 | deposits lead | Every deposit into this wallet opens to your heirs <WAIT> after it confirms. | author, from pass 2 W-R5-3 |
| T-WS-12 | deposits lead, epoch date | Every deposit in this epoch is also open to your heirs from <EPOCH WHEN>. | pass 2 W-R5-3 |
| T-WS-13 | deposit row, confirmed | <AMOUNT> · opens to your heirs at <OPEN WHEN> | author |
| T-WS-14 | deposit row, unconfirmed | <AMOUNT> · not confirmed yet: its wait starts when it confirms | author |
| T-WS-15 | actions foot | Each shows you what changes and the fee, then saves the transaction for signing. Nothing moves until it is signed and sent. | pass 1 W-D3-1 |
| T-WS-16 | Receive off, not the deposit epoch | <R> takes deposits in <D> now, not here. | pass 1 W-D3-3 |
| T-WS-17 | button beside T-WS-16 | Open <D> | pass 1 W-D3-3 |
| T-WS-18 | under T-WS-16 | Refugium hands out each refuge's addresses in one epoch at a time. | pass 1 W-D3-3 |
| T-WS-19 | d(k) unknown | Refugium Wallet cannot tell which epoch of <R> takes deposits: mr refused, as shown below. | author |
| T-WS-20 | Send, Refresh, Move off: no confirmed coins | This wallet has no confirmed coins yet. | author |
| T-RH-01 | section heading | Receive here | pass 1 Q2 |
| T-RH-02 | section button | Show the next address | pass 1 Q2 (b) |
| T-RH-03 | empty address box | Press Show the next address to see where to send coins into this wallet. | author |
| T-RH-04 | No unused address | Every address 0 to 999 of <W> has received a payment. This version cannot hand out another. | author, from Q-16 |
| T-RH-05 | Addresses disagree | Refugium Wallet (mr) and Bitcoin Core derived different addresses for <W>, address <i>. Do not deposit to either. This is a bug in Refugium Wallet. | author, from Q-17 |
| T-RH-06 | No member | mr listed no receive descriptor for <W>. This version cannot hand out an address for it. | author, from Q-18 |
| T-SD-01 | Send crumb part and title | Send | built |
| T-SD-02 | Send lead | Refugium builds the transaction and saves it as an unsigned PSBT file. Sign it on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version. | pass 2 W-R1-1 |
| T-SD-03 | From card | <W>, Main wallet: <CONFIRMED> | pass 2 W-R1-2 |
| T-SD-04 | under the From card | Send spends only from this wallet. To send from another one, open it from the dashboard. | pass 2 W-R1-2 |
| T-SD-05 | stays line, per variant with coins | Variant <s>'s <AMOUNT> in this epoch stays where it is. | pass 2 W-R1-3, Q3 |
| T-SD-06 | the everything choice | Send everything from this wallet | pass 2 Q3 |
| T-SD-07 | after a save | A PSBT you build before this one confirms spends the same coins: only one of them can confirm. | pass 1 Q18 (a) |
| T-SD-08 | coins gone | Balance's latest read no longer shows every coin this PSBT spends as confirmed. If this PSBT was signed and sent, that payment spent them: do not build it again. Otherwise this PSBT, and any copy saved, is refused by Bitcoin Core; build a new one. | pass 1 Q18 (a) |
| T-AC-01 | refresh crumb part and title | Refresh the wait | P14 |
| T-AC-02 | move crumb part and title | Move forward | built boards |
| T-AC-03 | Refresh line | Your coins stay in <E>, and each coin's wait starts again when the refresh confirms. | author, from pass 2 W-R5-4 |
| T-AC-04 | Refresh line, open epoch | <E> stays open to your heirs. | pass 2 W-R5-4 |
| T-AC-05 | Refresh off, date wallet | <R> opens by date, so there is no wait to start again. Move forward moves these coins to a later date. | pass 1 W-D4-2 |
| T-AC-06 | Move line, target d | Your coins go to <GLOSS d>, the wallet that takes deposits now, with a later date. | pass 2 W-R5-4 |
| T-AC-07 | Move line, target e + 1 | Your coins go to <GLOSS e+1>, the next epoch, with a later date. | author |
| T-AC-08 | Move off, no epoch axis | <R> has one epoch only, so there is no later date to move to. | author |
| T-AC-09 | step 1, unconfirmed coins | <UNCONFIRMED> not confirmed yet stays here. Once it confirms, do this again for it. | author |
| T-AC-10 | stepper | What changes · Save for signing | pass 1 board D5 |
| T-AC-11 | step 1 lead, refresh | All <CONFIRMED> of confirmed coins in this wallet go to a new address of <E>, so each coin's wait starts again. | pass 2 W-R5-8 |
| T-AC-12 | step 1 lead, move | All <CONFIRMED> of confirmed coins in this wallet go to a new address of <GLOSS t>. | author |
| T-AC-13 | box heading | Signing and sending | pass 1 board D5 |
| T-AC-14 | box line 1 | When you continue, Refugium saves this transaction as an unsigned PSBT file. Sign it on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version. | pass 1 W-D5-1 |
| T-AC-15 | box line 2 | It can be signed only by a path that spends at any time: <PATHS>. | pass 1 W-D5-1 (<PATHS> as the built not_signed) |
| T-AC-16 | box line 3 | Nothing changes until the transaction is signed and sent. | pass 1 board D5 |
| T-AC-17 | open block heading | Your heirs can spend these coins now, and this refresh does not change that | pass 2 W-R5-5 |
| T-AC-18 | open block body | <E> opened to your heirs at <HEIGHT>. A refresh keeps the coins in <E>: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms. | pass 2 W-R5-5 |
| T-AC-19 | open and inside-lead blocks | To keep these coins closed to your heirs for a full wait, move them forward to <D>, the epoch that takes deposits now. | pass 2 W-R5-5, W-R5-9 |
| T-AC-20 | block button | Move forward to <D> instead | pass 2 W-R5-6 |
| T-AC-21 | field label | To refresh anyway, type this sentence: | pass 2 W-R5-7 |
| T-AC-22 | the sentence | I know my heir can spend this immediately | pass 1 Q5 RULED (Brian's words, binding) |
| T-AC-23 | under the field, no match | Type the sentence above. Letter case and extra spaces do not matter. | author, pass 2 Q6 |
| T-AC-24 | under the field, match | The sentence matches. | pass 2 W-R5-7 |
| T-AC-25 | beside Continue, open | Continue turns on when the sentence matches. | pass 2 W-R5-7 |
| T-AC-26 | inside-lead heading | <E> opens to your heirs at <EPOCH WHEN>, before this new wait ends | pass 2 W-R5-9 |
| T-AC-27 | inside-lead body | <E> opens to your heirs at <EPOCH WHEN>, about <DAYS TO DATE> from now, whatever the wait. A refresh starts each coin's <WAIT> wait again, but from <HEIGHT> your heirs can spend these coins, before that wait ends. | pass 2 W-R5-9, Q8 |
| T-AC-28 | the tick box | I know my heir can spend this from <HEIGHT>, about <DAYS TO DATE> from now. | author, pass 2 Q8 |
| T-AC-29 | beside Continue, inside lead | Continue turns on when the box is ticked. | author |
| T-AC-30 | step 2 output mark | (<W>) | pass 1 W-D6-2 |
| T-AC-31 | after a save | Back to <E> | pass 1 W-D6-4 |
| T-AC-32 | step 2 before a save | Back to What changes | pass 1 board D6 |
| T-PN-01 | note heading, Send | You saved a PSBT that sends <AMOUNT> from this wallet | pass 2 W-R1-5 |
| T-PN-02 | note heading, refresh | You saved a PSBT that refreshes <AMOUNT> in this wallet | author |
| T-PN-03 | note heading, move | You saved a PSBT that moves <AMOUNT> to <T> | pass 1 W-D6-5 |
| T-PN-04 | note body, Send and refresh | Until it is signed and sent, and its transaction confirms, its coins stay in this wallet. A PSBT you build before this one confirms spends the same coins: only one of them can confirm. | pass 2 W-R1-5 |
| T-PN-05 | note body, move | Until it is signed and sent, and its transaction confirms, these coins stay here. Once it confirms, they show in <T>. A PSBT you build before this one confirms spends the same coins: only one of them can confirm. | pass 1 W-D6-5 |
| T-FW-01 | page title | Finding your way in Refugium Wallet | pass 2 W-R2-1 |
| T-FW-02 | page lead | Everything starts at the dashboard. The rail on the left takes you to the five places of your Refugium. A click on a cell takes you into one wallet. The path at the top of a wallet screen, or the Esc key, takes you back up. | pass 2 W-R2-1 |
| T-FW-03 | item 1 | Dashboard: home. Every time you open your Refugium you land here. It shows each refuge on one time line, and what needs you next. | pass 2 W-R2-2 |
| T-FW-04 | item 2 | Plates. Every plate of your Refugium and when it was last checked. The Recovery manual button is at the top of this page. | pass 2 W-R2-2 |
| T-FW-05 | item 3 | Signers. Which signer has each wallet's policy registered, as this app recorded it. | pass 2 W-R2-2 |
| T-FW-06 | item 4 | Node. Your Bitcoin Core node. The mark at the foot of the rail says whether it is synced: amounts and addresses need it. | pass 2 W-R2-2 |
| T-FW-07 | item 5 | Settings. This computer's settings, with rows for the Recovery manual and the glossary. | pass 2 W-R2-2 |
| T-FW-08 | item 6 | Any cell opens its wallet. Click a cell to open that wallet: its balance, its wait or its date, and what you can do with it. Empty cells open too. | pass 2 W-R2-2 |
| T-FW-09 | item 7 | Recheck balance. Reads this Refugium from your node again. The time of the last read is beside it. | pass 2 W-R2-2 |
| T-FW-10 | item 8 | Receive. Pick a refuge, and Refugium opens the wallet that takes deposits now, with its next address. | pass 2 W-R2-2 |
| T-FW-11 | item 9 | How Refugium works. The short tour of Refugium. The Recovery manual and the glossary open from it too. | pass 2 W-R2-2 |
| T-FW-12 | item 10 | The path: where you are. All refuges, then the refuge, then the epoch. Click All refuges to go back to the dashboard, or the refuge's name to go back with its row picked out. | pass 2 W-R2-2 |
| T-FW-13 | item 11 | Esc goes up one level. From an action to its wallet, from a wallet to the dashboard. | pass 2 W-R2-2 |
| T-FW-14 | item 12 | This wallet's actions. Refresh the wait and Move forward each open a screen of two steps: what changes, then save for signing. When you finish, you come back to this wallet. | pass 2 W-R2-2 |
| T-FW-15 | item 13 | Send. Sends from this wallet only, the same way: build, save for signing, then back here. | pass 2 W-R2-2 |

Further placeholders: `<TOTAL>` the confirmed plus unconfirmed sum of every counted output; `<AMOUNT>` an amount in the sbtc form; `<OLDEST WHEN>` and `<OPEN WHEN>` are `when()` of the oldest coin's and that output's open height (SP-8 item 4); `<D>` is `epoch_title(d(k))`; `<T>` and `<GLOSS t>` name the target wallet's epoch; `<PATHS>` is the built not_signed list (the From label's parts ending ` any time`, joined " or ").

## SP-15 Quote rows (built and UI spec text this spec quotes; the gate checks each)

| id | cite | quote |
|---|---|---|
| Q-01 | crates/refugium-view/src/dashboard/format.rs@331d9c50:L145-151 | "Origin".to_owned() |
| Q-02 | crates/mr-gui/ui/round/restore.slint@331d9c50:L362-370 | label: "Continue"; primary: true; enabled: RestoreBridge.s6-continue; |
| Q-03 | crates/refugium-view/src/balance/texts.rs@331d9c50:L19 | Refugium Wallet needs this Refugium checked and watched again: press Check (Restore, step 5), then 'Watch this Refugium'. |
| Q-04 | crates/refugium-view/src/balance/texts.rs@331d9c50:L10 | pub const REFRESH_LABEL: &str = "Refresh"; |
| Q-05 | crates/refugium-view/src/balance/texts.rs@331d9c50:L25 | Press Refresh to read this Refugium's amounts. |
| Q-06 | crates/refugium-view/src/balance/texts.rs@331d9c50:L30 | Bitcoin Core is scanning this Refugium's wallet: {p} %. Press Refresh when it has finished. |
| Q-07 | crates/refugium-view/src/balance/texts.rs@331d9c50:L41 | Bitcoin Core counts {difference} sBTC in this wallet outside the epochs listed above. |
| Q-08 | crates/refugium-view/src/balance/texts.rs@331d9c50:L36 | Read from Bitcoin Core at {at}, block {blocks}. Press Refresh to read again. |
| Q-09 | crates/refugium-view/src/balance/texts.rs@331d9c50:L70-72 | Shown until a payment to it arrives. Before you give it to a second payer, press Refresh: once Bitcoin Core sees the first payment, Refresh gives a new address. |
| Q-10 | crates/refugium-node/src/job.rs@331d9c50:L108 | JobKind::BalanceRead \| JobKind::ReceiveRead => Some("Refresh"), |
| Q-11 | crates/refugium-node/src/checks.rs@331d9c50:L96 | Your node is still syncing (block {blocks} of {headers}). Press {button} when it has caught up. |
| Q-12 | crates/refugium-view/src/send/texts.rs@331d9c50:L32-33 | This version cannot build a PSBT for a taproot refuge: Bitcoin Core would under-count its size and fee, and mr's library gives no input weight to correct it. |
| Q-13 | crates/refugium-view/src/send/texts.rs@331d9c50:L35 | No spending path of these coins spends at any time; this version builds PSBTs for that path only. |
| Q-14 | crates/refugium-view/src/balance/texts.rs@331d9c50:L64-65 | before the first deposit to this refuge, check this address on a signer's screen |
| Q-15 | crates/refugium-view/src/balance/texts.rs@331d9c50:L67-68 | This version cannot show it on a signer. On signet you may use it without that check. |
| Q-16 | crates/refugium-view/src/balance/texts.rs@331d9c50:L50-51 | Every address 0 to 999 of this refuge's Origin epoch has received a payment. This version cannot hand out another. |
| Q-17 | crates/refugium-view/src/balance/texts.rs@331d9c50:L56 | Refugium Wallet (mr) and Bitcoin Core derived different addresses for this refuge's Origin epoch, address {i}. Do not deposit to either. This is a bug in Refugium Wallet. |
| Q-18 | crates/refugium-view/src/balance/texts.rs@331d9c50:L61 | mr listed no receive descriptor for this refuge's Origin epoch. This version cannot hand out an address for this Refugium. |
| Q-19 | crates/refugium-view/src/send/texts.rs@331d9c50:L19 | Send everything from this epoch |
| Q-20 | crates/refugium-view/src/send/build.rs@331d9c50:L162-172 | fn change_request( inputs: &Inputs, shape: Option<usize>, index: u32, tip: Tip, ) -> Option<AddressRequest> { Some(AddressRequest { card: inputs.card.clone(), epoch: 0, |
| Q-21 | design/SPEC_ui_refugium_wallet.md@331d9c50:L4157 | - **Lead time** (*default*): 180 days, editable per setup, never below mr's |
| Q-22 | crates/refugium-view/tests/dashboard_format.rs@331d9c50:L116 | assert_eq!(wait_text(52_560), "328 days"); |
| Q-23 | crates/refugium-view/src/dashboard/format.rs@331d9c50:L114-118 | pub fn when(height: i64, dating: Dating) -> String { match dating.tip() { None => block(height), Some(_) => format!("{}, {}", block(height), date_line(height, dating)), |
| Q-24 | crates/refugium-view/src/balance/title.rs@331d9c50:L115-116 | Each refuge's part of the title, in shape order: its name when it has one, |
| Q-25 | crates/refugium-view/src/send/texts.rs@331d9c50:L48-49 | Building another PSBT may spend the same coins; only one of them can confirm. |
| Q-26 | crates/refugium-view/src/send/texts.rs@331d9c50:L53-54 | Otherwise this PSBT, and any copy saved, may not be accepted; build a new one. |
| Q-27 | crates/refugium-view/src/balance/receive.rs@331d9c50:L120-126 | epoch: 0, |
| Q-28 | design/SPEC_ui_refugium_wallet.md@331d9c50:L4049-4052 | This round has no sidebar: Balance opens from Restore step 6's "Continue" at Watching, and Receive and Send open from Balance [D24-E7]. |
| Q-29 | design/SPEC_ui_refugium_wallet.md@331d9c50:L3937-3939 | On-screen text writes "Epoch III"; wherever a command or kit note is shown it adds "(mr epoch 3)". |
| Q-30 | design/SPEC_ui_refugium_wallet.md@331d9c50:L6030 | This round hands out member (0, 0) only: epoch 0, slot 0 (MD23-7). |
| Q-31 | design/SPEC_ui_refugium_wallet.md@331d9c50:L5975-5976 | 8. otherwise (no read since the run reached Watching): "Press Refresh to read this setup's amounts." |
| Q-32 | design/SPEC_ui_refugium_wallet.md@331d9c50:L6067-6068 | "Send" (button on the Balance screen) builds one unsigned PSBT from one member and saves it to a file. Signing and broadcasting are not part of this round. |
| Q-33 | design/SPEC_ui_refugium_wallet.md@331d9c50:L6145 | Change never leaves the From member's shape (its refuge). |
| Q-34 | design/SPEC_ui_refugium_wallet.md@331d9c50:L6203-6205 | non-English seeds in Create; a guided move-coins flow; the travel presign flow; |
| Q-35 | design/SPEC_ui_refugium_wallet.md@331d9c50:L4162-4163 | A guided move flow is later. |
| Q-36 | mr:crates/mr-codec/src/app/request.rs@3815bb4e:L653-654 | /// Accept a deadline already past or closer than --min-lead. pub accept_deadline: bool, |
| Q-37 | mr:crates/mr-codec/src/app/request.rs@3815bb4e:L657-658 | /// The minimum lead, in days (default 30). pub min_lead: u32, |
| Q-38 | mr:crates/mr-codec/src/hot.rs@3815bb4e:L661 | pub fn days_text(seconds: i128) -> String { |

## SP-16 mr output rows (the gate runs mr at 3815bb4e and finds each line)

The run: card template `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))` on testnet, height axis delta 52,560 (mr's test fixture, recon case A), tip height 1,302,560, time 2,081,536,000: Origin's deadline is past, Epoch I's is 10,000 blocks away (inside a 180-day lead), Epoch II's 62,560 blocks away. So o = 1 and d = 2.

| id | run | line |
|---|---|---|
| M-01 | address --epoch 0 (no override) | mr: deadline: height 1,260,000 (reached): already past |
| M-02 | address --epoch 0 (no override) | override: --accept-deadline |
| M-03 | address --epoch 0 --accept-deadline | warning: deadline: height 1,260,000 (reached): already past |
| M-04 | address --epoch 0 --accept-deadline | warning: key @1 alone spends now |
| M-05 | address --epoch 1 --min-lead 180 | mr: deadline: height 1,312,560 (estimated between 2036-02-21 and 2036-02-28): closer than --min-lead to the tip |
| M-06 | address --epoch 1 --accept-deadline --min-lead 180 | warning: deadline: height 1,312,560 (estimated between 2036-02-21 and 2036-02-28): closer than --min-lead to the tip |
| M-07 | current --lead 180d | slot 0: epoch 2 |
| M-08 | address --epoch 2 --min-lead 180 | warning: key @0 alone spends now |

## SP-17 UI spec errata (applied with the build that implements this spec)

- **E1 (§5.4, Q-29).** Add after the quoted sentence: "A wallet screen's subtitle writes the epoch with mr's number beside it: "Epoch III (epoch 3 in mr)", "Origin (epoch 0 in mr)" (screens plan SP-8)." Why: ruling 11-17 Q5 and pass 2 Q1 add the gloss on wallet screens; §5.4 names only commands and kit notes.
- **E2 (§6 "This round", Q-28).** Replace the quoted sentence with: "An opened Refugium shows the icon rail of design/SPEC_screens_plan.md SP-3 (Dashboard, Plates, Signers, Node, Settings), the dashboard is home, and Receive and Send open from the wallet screen (SP-4 to SP-10)." Why: GRID WALK Q1, Q5, Q6, pass 2 Q13.
- **E3 (§12.2, Balance).** Every "Balance screen" and "Balance opens" sentence reads "the dashboard"; Restore step 6's "Continue" at Watching reads "Open your Refugium". Why: GRID WALK Q1, pass 1 Q10.
- **E4 (§12.2 "Receive", Q-30).** Replace the quoted sentence with: "Receive hands out wallet (k, d(k)): epoch d(k), the first receivable epoch at the 180-day lead, slot 0, shape k (screens plan SP-2, SP-9)." Steps 1 to 3 take that wallet's descriptor and epoch; the state texts become T-RH-04 to T-RH-06. Why: GRID WALK Q2, pass 1 Q1, Q2, Q19.
- **E5 (§12.2 items 6 and 8, "Reads", Q-31).** "Refresh" reads "Recheck balance" in item 6, item 8 (Q-31) and the read line. Why: pass 1 Q4.
- **E6 (§4.2.1 row R14).** The job buttons list reads "(Check, Mint, Recheck balance, Show the next address, Build PSBT, Continue)". Why: pass 1 Q4 and SP-9, SP-11.
- **E7 (§12.3, Q-32, Q-33).** Q-32 becomes: ""Send" (on the wallet screen, screens plan SP-10) builds one unsigned PSBT from that wallet's Main wallet member and saves it to a file. Signing and broadcasting are not part of this round." The everything label becomes T-SD-06; Save's line becomes T-SD-07; the coins-gone text becomes T-SD-08. After Q-33 add: "Its epoch is d(k), the first receivable epoch of that shape at the 180-day lead (screens plan SP-10)." Why: pass 2 Q3, Q4; pass 1 Q18 (a), Q20.
- **E8 (§7 "Move coins", Q-35; §13, Q-34).** Q-35 becomes "Refresh the wait and Move forward (screens plan SP-11) build and save the move's PSBT; signing it in the app is later." In Q-34, "a guided move-coins flow" becomes "signing a move in the app". Why: GRID WALK Q7.
- **E9 (§10.3).** Pending STOP-1.

## SP-18 Decided by the author (technical mapping, each with its reason)

1. GUI lead -> mr: the deposit epoch is `api::first_receivable_epoch` at `min_lead` 180 (the UI lead, Q-21), and every hand-out passes `guards.min_lead` 180 (Q-37). So mr's deadline guard and the GUI's "inside the lead" test agree (pass 2 architect 1; recon pitfall: `address` alone checks at 30 days).
2. Open versus inside the lead comes from a second `first_receivable_epoch` call at `min_lead` 0 (o), never from parsing a refusal text, and never from the GUI's own height arithmetic (mr's `try_first_receivable_epoch`, mr:crates/mr-codec/src/eval.rs@3815bb4e:L963-968).
3. `--accept-deadline` is the library's `guards.accept_deadline` (Q-36); it is set only on the refresh hand-out of an open or inside-the-lead epoch, after the acknowledgement, at Continue, for that one call. Nothing is stored (the flag is per run).
4. Lengths of waits use the built `wait_text` (mr's `days_text` at 9 minutes a block, Q-22, Q-38), not "12-month": UI §5.4 forbids the UI's own block-to-time conversion, and the boards' "12 months" was example data.
5. Dates use the built `when()` (Q-23): "block H, estimated between A and B".
6. Send's change, the refresh target and the move target are each Receive's steps 1 to 4 on the target wallet's descriptor, so Core's address check (Addresses disagree) guards every output this spec adds.
7. Recheck balance on a wallet screen that shows an address also re-runs the Receive read (SP-7), so the Shown-until text (T-RB-06) is true where it is shown.
8. The section button is "Show the next address" (pass 1 Q2 (b)'s label): the address is the next unused one, not always a new one.
9. One-refuge Refugiums skip the picker (minimize-user-work).
10. Move forward's target for e > d(k) is e + 1, so a move never goes to an earlier date (pass 2 Q5's rule, extended from e = d to e > d).
11. Route names (code, not holder-visible): `Route::Dashboard` replaces `Route::Balance`; `Route::Wallet` is new; `Route::RoundReceive` is removed (Receive here lives on the wallet screen); `Route::RoundSend` stays; `Route::Action` is new for Refresh the wait and Move forward.
12. The typed match uses Unicode lower case and splits white space as Rust's `split_whitespace` does.

## SP-19 Tests that change (with their new expected values)

Each listed test is rewritten in the RED commit of the phase that changes its behaviour; none is deleted.

| file:line @331d9c50 | today | becomes |
|---|---|---|
| crates/refugium-view/tests/balance_support/mod.rs:29 | PRESS_REFRESH = Q-05 | T-RB-03 |
| crates/refugium-view/tests/balance_support/mod.rs:33-35 | NO_UNUSED, NO_MEMBER = Q-16, Q-18 | T-RH-04, T-RH-06 with <W> the fixture's wallet, for example "Owner and heir or emergency key, Origin" |
| crates/refugium-view/tests/balance_support/mod.rs:46 | Q-06 form | T-RB-04 form |
| crates/refugium-view/tests/balance_support/mod.rs:51 | Q-08 form | T-RB-02 form |
| crates/refugium-view/tests/balance_support/mod.rs:64 | Q-17 form | T-RH-05 form |
| crates/refugium-view/tests/balance.rs:319, :973 | "… Press Refresh when it has caught up." | T-RB-05 |
| crates/mr-gui/tests/round_screens.rs:4643, :4659, :4673, :4710 | Q-06, Syncing, Q-05, Syncing texts | T-RB-04, T-RB-05, T-RB-03, T-RB-05 |
| crates/mr-gui/tests/round_screens.rs (17 `Route::Balance`, 9 `Route::RoundReceive`) | Balance and RoundReceive routes | `Route::Dashboard`; a Receive read is reached through the wallet screen's T-RH-02 |
| crates/refugium-view/tests/shell_model.rs (`Route::Balance`, `Route::RoundReceive`) | those routes | `Route::Dashboard`, `Route::Wallet` |
| crates/refugium-view/tests/send.rs:361-362 | Q-19 | T-SD-06 |
| crates/refugium-view/tests/send_support/mod.rs:42 | Q-25 | T-SD-07 |
| crates/refugium-view/tests/send_support/mod.rs:45 | Q-26's sentence | T-SD-08 |
| crates/mr-gui/tests/balance_behaviour.rs:239; restore_behaviour.rs:347, :624, :655; round_screens.rs:480, :1278; monkey.rs:1171 | press or find step 6's "Continue" | "Open your Refugium" |
| crates/mr-gui/tests/restore_behaviour.rs:656; round_screens.rs:481 | `Route::Balance` after step 6 | `Route::Dashboard` |
| crates/refugium-view/tests/send.rs, regtest_send.rs (every change-address row) | change request `epoch` 0 | `epoch` d(k) of the fixture: unchanged values where the fixture's d is 0; a fake `first_receivable_epoch` answers d |

## SP-20 TRACE rows (new tests; the test function carries the row name)

| name | rule | expected |
|---|---|---|
| scp_deposit_epoch_at_lead_180 | SP-2, SP-18 item 1 | the FirstReceivableEpochRequest the model sends has `min_lead` 180 and refuge k's shape; a fake answering 2 gives d = 2 |
| scp_epoch_kinds_from_o_and_d | SP-2 | fakes o = 1, d = 2: epoch 0 open, 1 inside the lead, 2 takes deposits, 3 later |
| scp_receive_hands_out_deposit_epoch | SP-9 | on wallet (0, 2) with d = 2, T-RH-02 sends AddressRequest epoch 2, slot 0, change false, guards.min_lead 180, guards.accept_deadline false |
| scp_receive_off_outside_deposit_epoch | SP-8 | on wallet (0, 1) with d = 2, Receive is off with T-WS-16 "…takes deposits in Epoch II now, not here." and T-WS-17 "Open Epoch II" opens wallet (0, 2) |
| scp_send_change_in_deposit_epoch | SP-10 | Build from wallet (0, 0) with d = 2: the change AddressRequest has epoch 2, change true, guards.min_lead 180 (fails on 331d9c50: epoch 0, Q-20) |
| scp_refresh_open_needs_sentence | SP-11 | refresh of wallet (0, 0) with o = 1: Continue off with T-AC-25; text "I know my heir can spend this" keeps it off; "  i KNOW my heir   can spend this immediately " turns it on and shows T-AC-24 |
| scp_refresh_inside_lead_needs_tick | SP-11 | refresh of wallet (0, 1) with o = 1, d = 2: no text field; Continue off with T-AC-29 until the tick box is ticked |
| scp_refresh_accept_deadline_only_when_acknowledged | SP-11, SP-18 item 3 | the hand-out at Continue has accept_deadline true for epochs 0 and 1, false for epoch 2; no hand-out before Continue |
| scp_move_forward_target | SP-11 | e = 0, d = 2: target epoch 2; e = 2: target 3; e = 3: target 4; no acknowledgement block in any |
| scp_move_forward_off_one_epoch | SP-8 | a card with no epoch axis: Move forward off with T-AC-08 |
| scp_refresh_off_date_wallet | SP-8 | a date wallet: Refresh the wait off with T-AC-05 |
| scp_recheck_texts | SP-7 | the read button is "Recheck balance"; the read line ends "Press Recheck balance to read again."; a Syncing reply on a Balance read gives T-RB-05 |
| scp_step6_opens_dashboard | SP-4 | at Watching, "Open your Refugium" is enabled and opens `Route::Dashboard` with a read started |
| scp_breadcrumb_and_esc | SP-5 | Esc: Send -> wallet; wallet -> dashboard; Plates -> dashboard; dashboard -> dashboard; crumb "<R>" opens the dashboard with that row's first cell focused |
| scp_header_receive_picker | SP-9 | two refuges: the picker lists both with T-RC rows; one refuge: Receive opens wallet (0, d) with the hand-out started |
| scp_window_min_and_top_bar | SP-3 | window minimum width 960 px; at 1199 px the five items are in the top bar, at 1200 px in the left rail |
| scp_saved_note_lifecycle | SP-12 | a save adds T-PN-01 on the From wallet; a read listing the inputs keeps it; a read listing none removes it; Dismiss removes it |
| scp_texts_q18 | SP-10 | SAME_COINS_TEXT = T-SD-07; COINS_GONE_TEXT = T-SD-08; neither contains "may" |

## SP-21 STOPs (questions for Brian; nothing marked with them is built until answered)

### STOP-1 Where the saved-PSBT note is kept between sessions
Pass 1 Q9 (c) says "local settings". UI §10.3 says everything the app stores is in the holder's encrypted save files. A note holds the PSBT's inputs and amount, which identify the holder's coins.
- (a) In this Refugium's save item (encrypted), written at the holder's next Save; it survives a restart only after a Save.
- (b) In a plain file in the app's config folder, beside the scan record, written at once; anyone with the computer can read which coins it names.
- (c) This session only (pass 1 Q9 (b)).
- Recommendation (a): it keeps §10.3's rule and needs no new file; Save is already the holder's way to keep work.

### STOP-2 Controls whose targets are not built
The rail's Plates, Signers and Settings screens, the Recovery manual, the glossary, and the "How Refugium works" tour (and so the way to "Finding your way") have no built content and no content spec.
- (a) Build this spec's controls now; each opens a page that says only "Not in this version yet." with "Close".
- (b) Hide each control until its target is built; the rail shows Dashboard and Node only until then.
- (c) Build this spec only after those content specs exist.
- Recommendation (a): the shell and its five places match the rulings now, and the holder sees plainly what is missing.

## SP-22 Not in this spec, and follow-ups owed

- Grid body (cells, rings, tags, hover card, order menu, banner, key, footer): a grid spec (owner: screens-plan, next spec), from board D1 and the grid rulings.
- Variant stack, variant screens and "Move them into this wallet" (with pass 1 Q8's registration line): a variants spec. Until then the move-in button is not shown.
- Plates, Signers and Settings contents (UI §7 D-4, D-5; pass 1 Q13, Q14): their own specs.
- Create steps 6-9, with Create's finish (SP-4 item 3).
- Wallet screen visuals (ring geometry, deposit lanes, Activity and its Opens column, pass 2 Q11): the wallet visual spec.
- Follow-up `screens-deposit-epoch-choice` (pass 1 Q19, owner: mr-gui test of the built screens): test mr's deposit-epoch choice once the binary is built.
- Follow-up `screens-coin-selection` (pass 2 architect 7): whether Send should spend the oldest coins first.
