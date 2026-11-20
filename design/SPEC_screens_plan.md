# SPEC: screens plan, the v1 screen set in the new shell (mr-gui)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-18. Workstream "screens-plan" (Brian 2026-11-18: "Screens-plan is a good name").

## SP-0 Status, base and scope

- Base: refugium-wallet `9eb7c616` (origin/main: PR #136 `9bcadeb`, W3e plain words, and its FOLLOWUPS commit; the spec branch merged it at `33bf631`). mr-codec pin `3815bb4e` (Cargo.lock, unchanged by that merge); the build needs a later mr pin that carries `hot::blocks_wait_text` and the typed no-epoch answer of `api::first_receivable_epoch` (SP-23), and every mr cite here stays at `3815bb4e`. Every rw cite is `path@9eb7c616:Lnnn[-mmm]`; every mr cite is `mr:path@3815bb4e:Lnnn[-mmm]`. `scripts/spec-gate-screens-plan.sh design/SPEC_screens_plan.md` (and `--self-test design/SPEC_screens_plan.md`) resolves every cite, checks every quote row (SP-15) against its cited lines, runs `mr` at the pin for every mr output row (SP-16), and checks this document's ids, rows and STOPs.
- Status: DRAFT. STOP-1 and STOP-2 answered by Brian 2026-11-18 (SP-21); the five product points P1 to P5 are ruled by the architect under Brian's overnight grant of 2026-11-18 (SP-18 items 13 to 17); STOP-3, STOP-4 and STOP-5 are ruled by the architect under the same grant (SP-21). Text marked "STOP-n" is not built until Brian answers.
- Inputs (binding, newest wins): coordinator `status/screens-designer-qs.md` (pass 1 Q1-Q20, Q5 RULED, pass 2 Q1-Q13, I1 withdrawn); `status/design-pre-brainstorm-visual.md` GRID WALK Q1-Q9 (Q9 reopened, then pass 2 Q13); boards pass 1 (D1-D9) and pass 2 (R1-R5), which are drafts that rulings beat; `agent-reports/recon-screens-epoch-rules.md`; `status/screens-designer-qs.md` last two bullets (SEND CHANGE RULED; SCREENS-PLAN STOPs + I1 RULED); `agent-reports/architect-screens-plan-rulings.md` (commit 3fc252bd0: Q1 wait text, Q2 note record, Q3 Send change, Q4 unbuilt pages, P1 to P5). Rulings are cited by their number in those files (the gate does not read them).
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
| pass 1 Q9 (saved-PSBT note kept until its coins move or dismissed) | SP-12 | E9 |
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
| pass 2 Q4 (Send's change stays in its refuge; built epoch-0 change is a defect), SUPERSEDED by SEND CHANGE RULED below | SP-10 | E7 |
| pass 2 Q5 (Move forward on the deposit epoch goes to the next later epoch) | SP-11 | no spec text affected |
| pass 2 Q6 (typed match: ignore letter case and extra spaces, paste allowed, every refresh) | SP-11 | no spec text affected |
| pass 2 Q7 (sentence keeps "my heir"; warnings keep "your heirs") | SP-11 | no spec text affected |
| pass 2 Q8 (inside the lead: a tick box with an accurate warning) | SP-11 | no spec text affected |
| pass 2 Q9 (Rainy-day date on cells and picker) | SP-6, SP-9 | no spec text affected |
| pass 2 Q10 (Esc on rail screens goes to the dashboard) | SP-5 | no spec text affected |
| pass 2 Q11 (Activity's Opens column kept at 960 px) | not this spec's (wallet visuals, SP-22) | none here |
| pass 2 Q12 ("Finding your way" page from How Refugium works) | SP-13 | no spec text affected |
| pass 2 Q13 (top bar below 1200 px, window minimum 960 px, never auto-hides) | SP-3 | E2 |
| SEND CHANGE RULED (Brian 2026-11-18, typed: change goes to the earliest epoch at or after the epoch spent from that mr still hands out; supersedes pass 2 Q4's line) | SP-10 | E7 |
| SCREENS-PLAN STOP-1 (a) (the note is kept in the encrypted save file, and the holder is told notes are not part of the plate backup; capacity design owed) | SP-12, SP-21 | E9, E11 |
| SCREENS-PLAN STOP-2 (a) (each unbuilt control opens a page saying only "Not in this version yet.") | SP-3, SP-5, SP-6, SP-13, SP-21 | no spec text affected |
| I1 RULED (every wait shows blocks and a day range, 9 and 11 minutes a block, in mr and rw) | SP-2, SP-14, SP-18 item 4, SP-23 | E10 |
| walk-1118 Q5 (a button dims while its own short job runs) | SP-7 | no spec text affected |
| warn-not-refuse, definite words | SP-11, SP-14 | no spec text affected |

## SP-2 Terms and the epoch rule

- **Refugium**: the card opened in this window (one per window, GRID WALK Q8 (e)). **Refuge k**: mr's shape k. **Epoch e**: mr epoch e (0 = Origin).
- **Wallet (k, e)**: the Main wallet of refuge k in epoch e, mr member (e, 0) of shape k: its receive `WatchDescriptor` is the one whose label begins `member (e, 0) ` and whose last `; ` part is `shape k (id ...)` (as the built change rule finds shape k's member, Q-20). Members (e, s) with s above 0 are refuge k's hidden variants in epoch e (v1 hidden-variants version); they are counted in the dashboard and named in Send's stays line (SP-10) only.
- **The lead L**: 180 days, the UI spec's default lead (Q-21). v1 has no lead editor.
- **The deposit epoch d(k)**: `api::first_receivable_epoch` with refuge k's `shape` (`None` for shape 0), the read's tip and `min_lead` 180 (mr:crates/mr-codec/src/api.rs@3815bb4e:L291-305; mr:crates/mr-codec/src/eval.rs@3815bb4e:L963-968): the smallest e whose every deadline is at least L after the tip. This is mr's current rule, `mr current --lead 180d` (recon Q19; run M-07). It is "the earliest epoch mr still hands out" at the lead.
- **d(k) none and d(k) refused** (typed; no message text is read): the call's `result` is `Ok` with an epoch (d(k) is that epoch), `Ok` with no epoch (**d(k) none**: no epoch of refuge k is receivable at the tip, every deadline is past or within the lead), or `Err` (**d(k) refused**: mr refused the card, the chain, the shape or the tip; its report and failure are mr's panel). o(k) has the same three answers. At `3815bb4e` the no-epoch case is still a refusal, `Error::NoReceivableEpoch` (mr:crates/mr-codec/src/app/address.rs@3815bb4e:L318-320), told apart from other refusals only by its text; SP-23's mr change makes it `Ok` with no epoch, and the build takes that pin (architect r1 I-1, 11-18 under Brian's overnight grant).
- **The first unopened epoch o(k)**: the same call with `min_lead` 0. An epoch e below o(k) has a deadline the tip has passed (mr's "already past", mr:crates/mr-codec/src/guard.rs@3815bb4e:L2386-2390). On the SP-16 run, `address` refuses Origin with M-01 and names the override M-02, and refuses Epoch I at a 180-day min-lead with M-05: so o = 1 and d = 2 there.
- **A card with no epoch axis** carries no `after()` lock: mr refuses any shape whose `after()` kind has no delta (`DeltaMissing`, mr:crates/mr-codec/src/eval.rs@3815bb4e:L647-658). Its one epoch 0 has no deadline, so o = d = 0 at every tip (mr:crates/mr-codec/src/eval.rs@3815bb4e:L968-971) is also what the hand-out's deadline guard decides (architect r1 I-7: no STOP).
- **Each epoch's kind** (from o and d only; the GUI never compares heights itself): **open** when e < o; **inside the lead** when o <= e < d; **takes deposits** when e = d; **later** when e > d.
- **Kinds when d(k) is none**: e is open when o(k) is none or refused or e < o(k), else inside the lead (with no d(k), every epoch from o(k) on opens within the lead). No epoch takes deposits, so on every wallet of refuge k: Receive and Move forward are off with T-SD-10; T-WS-05's and T-WS-06's last sentences, T-AC-19 and T-AC-20 are not shown; Send's change takes the fallback (SP-10); Refresh the wait keeps the block of e's kind (SP-11).
- **Kinds when d(k) is refused**: Refugium Wallet cannot tell e's kind. The wallet screen shows no kind note (SP-8 item 2); Receive, Refresh the wait and Move forward are off, each with T-WS-19, and mr's panel shows once, under the actions card's buttons, above T-WS-15; Send's change stops Build (SP-10).
- **One refuge with d(0) none or refused**: the dashboard header's Receive opens the picker with its one row greyed (SP-9), not wallet (0, d(0)).
- **A wait wallet**: its receive label has a part containing `each UTXO's confirmation + ` (mr's relative lock text, mr:crates/mr-codec/src/export.rs@3815bb4e:L951-958). Its **wait** N is the smallest block count among the label's `each UTXO's confirmation + <n> blocks` locks (the count is the number, comma separators removed, between `+ ` and the word ` block` or ` blocks` that follows it; mr prints "1 block" for one and, from the SP-23 pin, its range after the word, `52,560 blocks (328 to 402 days)`, which is not read) (the earliest relative path; any later absolute lock of that path only makes it later, so the open height shown is never after the truth), defined only when every relative lock of the label counts blocks; `<WAIT>` is then the built `wait_text(N)`, which returns mr's `hot::blocks_wait_text` ("52,560 blocks (328 to 402 days)" for 52,560 blocks; Q-22 quotes today's built test, whose new value is SP-19's). When every relative lock counts seconds, `<WAIT>` is the built "N days" text of the smallest; when the label holds both, `<WAIT>` is each distinct wait's text (block waits as above, seconds waits in the "N days" form) in label order, joined by " or ", as blocks and seconds cannot be compared without the conversion UI §5.4 forbids. Without N (a seconds or mixed label), T-WS-07, T-WS-08 and T-WS-13's " · opens to your heirs at <OPEN WHEN>" are not shown (a confirmed deposit row reads <AMOUNT>), and T-WS-11 still shows (architect r1 I-6). A wait that is a time-axis delay (an `older()` in 512-second units, or a time-lock delay) has no block count: its text stays the built "N days" form, as no block count exists and inventing one is the conversion UI §5.4 forbids (P1 (a), architect ruling 11-18 under Brian's overnight grant). A wallet with no such part is a **date wallet**.
- **The epoch date**: the smallest `from height H` value among the receive label's **date parts** (each part's date, below; mr:crates/mr-codec/src/export.rs@3815bb4e:L940-949). `<EPOCH WHEN>` is the built `when(H, dating)` with the latest read's tip ("block 1,312,560, estimated between 2036-02-21 and 2036-02-28", Q-23). A label with no `from height` date part has **no epoch date**. `<HEIGHT>` is `block(H)` ("block 1,260,000").
- **Label parts** (architect lock-kind sweep Q4/Q6; Brian 2026-11-19: "It's usually whichever comes later unless the refuge is using something like a decaying multisig"): mr prints one part per spending path, the parts joined by `; ` and one path's locks by ` and ` (mr:crates/mr-codec/src/export.rs@3815bb4e:L962-975). The locks of one part hold together, so its path opens at the latest of them; separate parts are alternatives, so the label opens at its earliest part. A part is read by what it contains and never split at ` and ` (mr's height estimate, "estimated between 2034-11-27 and 2035-05-26", holds one): a **date part** has a `from ` lock and no `each UTXO's confirmation + ` lock, and its date is its latest `from` lock; a part with both is a **floored wait**, and its `from` lock is that wait's **floor**. mr refuses a path with both a height and a time `after()` (mr:design/SPEC_refugium_mr1.md@3815bb4e:L12712-12714), so one part's `from` locks are of one kind. The epoch date and the calendar date are read from date parts only; a floor is never one.
- **The calendar date** (STOP-R3-B, Brian 2026-11-19: "Read the date. Please, very simple"; the standing rule that a calendar lock reports its exact date): a label with no `from height` date part has a **calendar date** when it has a date part `from <YYYY-MM-DD>` (mr's `LockKind::Time`, mr:crates/mr-codec/src/export.rs@3815bb4e:L940-949); with several, the earliest. A lock mr prints as "from after the year 9999" is not one. `<DATE>` is that date as mr printed it ("2031-06-01"), never converted to a height or a day count, so a text that names it has no `<HEIGHT>`, `<EPOCH WHEN>` or `<DAYS TO DATE>`. Texts written for an epoch date have calendar twins that name `<DATE>` (SP-8 to SP-11). mr's o(k) and d(k) count calendar deadlines as they count heights, so an epoch's kind (open, inside the lead) is the same for both.
- **A coin's opening** (Brian 2026-11-19: "Apply to earliest opening utxo in the refuge utxo set"; "At any given moment, there is one and only one answer"): an **heir part** is a label part with an `each UTXO's confirmation + ` or a `from ` lock. For a coin first confirmed at height h, an heir part opens at the latest of its locks: a block wait N at height h + N (BIP 68: "n blocks after the mining date of the output"), `from height H` at H, `from <YYYY-MM-DD>` on that date; the coin opens at the earliest of its heir parts. rw compares heights with heights and dates with dates, never a height with a date (UI §5.4), so a coin's **open height** is the earliest opening among its heir parts whose locks are all heights; parts with a date are read as **Unordered locks** says. The oldest counted output (the most confirmations c, h = blocks - c + 1) opens first, as a later coin opens no sooner on any part, so the wallet's opening is the oldest coin's; with no confirmed counted output (no coins, or only unconfirmed ones) it is the opening of a coin confirmed in the next block (h = blocks + 1), the earliest any coin of the wallet can be spent, which is also **a deposit's opening**: `<NEW WHEN>` is `when()` of its open height. Each read recomputes these from the outputs it counts and its tip, so a refresh changes them once its coins are counted (Brian: "As soon as this utxo is refreshed the answer might change"). A label with a seconds wait has no open height (P1 (a): rw reads no block time per coin).
- **Unordered locks** (architect lock-kind sweep truth QT): a coin's opening that needs a height and a date both still ahead (an heir part with only heights beside one with a `from <YYYY-MM-DD>` lock, or one part with a block wait and a `from <YYYY-MM-DD>` lock, a **calendar floor**) has no single moment before one of them is reached: the order of a future block and a date is not known in advance. A height is reached when it is at or below `blocks`; a date when epoch e is open (SP-2 kinds) while every `from height` lock of the label is above `blocks`. Once one is reached the opening is one answer again (the reached one for separate parts, the other for one part) and the ordinary texts apply. Until then the texts name both. **Both dates** (a `from height` date part and a `from <YYYY-MM-DD>` date part, always separate paths, as mr refuses the two in one): T-RC-09 in place of T-RC-03, T-RC-10 of T-RC-12, T-WS-29 of T-WS-06, T-WS-30 of T-WS-09, T-SD-19 of T-SD-12, and T-AC-40, T-AC-41 and T-AC-42 of T-AC-26, T-AC-27 and T-AC-28; when e is open with a `from height` lock reached, T-WS-28 of T-WS-05, T-SD-18 of T-SD-11 and T-AC-39 of T-AC-18 (rw reads no block time, so it cannot tell which came first); open with none reached, the calendar-date texts. A wait wallet with a **calendar date**: T-WS-24 after T-WS-07 and T-WS-25 after T-WS-11 while the date is not reached. A **calendar floor**: T-WS-32 in place of T-WS-07 and the deposit rows read <AMOUNT> while the date is not reached (no coin of it is due), T-RC-11 of T-RC-05, T-WS-33 of T-WS-11, T-SD-20 as its change fallback body (SP-10). A **floor** of either kind (every part with a wait also has a `from` lock) takes the subtitle T-WS-31 and never opens a coin by itself, so its wallet shows no open or inside-the-lead note (SP-8 item 2) and no open or inside-the-lead block (SP-11); a height floor's opening is ordered (its coin opens at the later of h + N and H'), so its deposits lead is T-WS-34 and its change fallback body T-SD-21, with no typed sentence or tick box.
- **`<DAYS TO DATE>`**: `wait_text(H - blocks)`, blocks from the latest read, in mr's block-wait form (SP-18 item 4), never the UI's own conversion.
- **`<E>`**: the built `epoch_title(e)` ("Origin", "Epoch II"). **`<GLOSS e>`**: "<E> (epoch e in mr)", for example "Epoch II (epoch 2 in mr)" and "Origin (epoch 0 in mr)". **`<R>`**: refuge k's built title part (its kit-note name, else its shape words, Q-24), as written, not in capitals. **`<W>`**: "<R>, <E>".
- **Amounts**: the built `sbtc` form, 8 decimals and "sBTC" (UI §5.4). `<CONFIRMED>` is the sum of wallet (k, e)'s counted outputs with 1 or more confirmations in the latest read; `<UNCONFIRMED>` the sum with 0.
- **A read with amounts**: a Balance read that UI §12.2 "What Balance shows" lets show amounts (renamed Recheck balance read, SP-7).

## SP-3 The shell

- An opened Refugium (the dashboard, every wallet screen, every action screen, Plates, Signers, Node and Settings reached from the rail) shows the **icon rail**: five items, top to bottom, with these captions under the icons: T-SH-01. Each caption is 13 px; the rail is 88 px wide. The node mark sits at the rail's foot: the built node state name (§4.2.1) beside an ice dot (Synced), an amber X (any state that needs the holder) or a dim dot (Not connected) (design rules Q1, walk Q2).
- Rail targets: Dashboard -> the dashboard (SP-6); Plates, Signers, Settings -> their screens (each opens the T-NV-01 page until its spec is built, SP-13); Node -> the built Node screen, whose "Continue" returns to the screen the rail left.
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
- **Esc** goes up one level: action screen -> its wallet screen (as Cancel, SP-10 and SP-11); wallet screen -> dashboard; Plates, Signers, Node and Settings reached from the rail -> dashboard (pass 2 Q10); on the dashboard Esc does nothing. On a T-NV-01 page (SP-13) Esc does what its Close button (T-NV-02) does. While a modal (the picker, a save dialog, a close question) is open, Esc closes that modal only. Esc on an action screen drops what the screen built and anything typed (a PSBT not yet saved is dropped, as a field change does today, UI §12.3).

## SP-6 The dashboard (home)

- **Header**, left: the title T-DB-01. Right, top to bottom: the total line T-DB-02 (amounts: confirmed plus unconfirmed of every counted output; the "of which" part only when the unconfirmed sum is above 0), under it the read line T-RB-02, then three stacked buttons: T-RB-01 (the only one with the bright border), "Receive", "How Refugium works" (pass 2 R3 F1 placement, pass 1 Q4 finding).
- **Without a read with amounts**, the total line reads T-DB-03, the read line is not shown, and the grid panel shows, in place of the grid, the first applicable text of UI §12.2 "What Balance shows" items 1 to 8 (texts as SP-7 renames them), with the elapsed-time display where that item has one. "Receive" is then disabled with that same text as its reason. Recheck balance is enabled exactly when Balance's built Refresh was. With no kept results the panel adds the button T-EN-02 (SP-4). Nothing else is drawn in the panel (pass 1 Q17).
- **With amounts**, the panel shows the grid (body not this spec's). A click, Enter or Space on any cell, empty or funded, opens wallet (k, e) (GRID WALK Q4).
- **The Rainy-day date texts (pass 2 Q9)**, for a wait wallet that has an epoch date: its cell adds the line T-DB-04; the key's line for wait wallets reads T-DB-05 when any wait wallet on the grid has an epoch date, else T-DB-06; the picker row is T-RC-04 (SP-9). A wait wallet with a calendar date (SP-2) takes the same lines with its date: its cell adds T-DB-07, it counts as a wait wallet with an epoch date for T-DB-05, and its picker row is T-RC-08 (SP-2 Unordered locks). A wait wallet with any `from` heir lock and an ordered opening has the picker row T-RC-12 (SP-2 A coin's opening).
- **"How Refugium works"** opens the page of SP-13: until the tour is built it carries T-NV-01 for the tour and the entries "Finding your way", "Recovery manual" and "Glossary" (P5 (a) and the STOP-5 ruling, architect 11-18 under Brian's overnight grant).
- The getbalances check line (Q-07) shows under the grid, as on Balance.

## SP-7 Recheck balance

- The read button is labelled T-RB-01 everywhere it was "Refresh" (Q-04). A Recheck balance read is the built Balance read (UI §12.2 "Reads"), same calls and conditions, never by itself, plus, after its last call and inside the same job (its worker thread, with the codec's stack), for each refuge k in shape order, `api::first_receivable_epoch` at `min_lead` 180 (d(k)) and then at `min_lead` 0 (o(k)), each with the read's tip (its `getblockchaininfo` `blocks` and `mediantime`). A refusal of either call makes that value refused (SP-2) and does not stop the read. The read ends with amounts only after these calls; the dashboard, the picker and every wallet and action screen use these values and this tip until the next read. A Continue (SP-11) whose new values leave the action off replaces refuge k's d, o and tip with its own, for every screen, until the next read (review r1 I-2, ruled 2026-11-19). A Continue that ends on T-AC-33 (SP-11) replaces them the same way, so a step 1 opened again starts from its values (plan review r2, Brian 2026-11-19). It runs when the dashboard opens from SP-4 item 1, and on a press.
- While its own read runs the button dims (walk-1118 Q5) and no other text appears. While another job runs it is disabled with that job's line (UI §4.2.1).
- Texts that change: Q-04 -> T-RB-01; Q-05 -> T-RB-03; Q-06 -> T-RB-04; Q-08 -> T-RB-02; Q-09 -> T-RB-06. Row R14's {button} (Q-10, Q-11) is the button the holder pressed to start the job: a Balance read, and a Receive read that a Recheck balance press started, name T-RB-01 (so the Syncing text of a Balance read reads T-RB-05); a Receive read that T-RH-02 started names T-RH-02; a Build that Send's Build started names "Build PSBT"; a Build that Continue started (SP-11) names "Continue". The job carries the button that started it, in place of one fixed button per job kind (architect r1 I-9).
- On a wallet screen, Recheck balance sits at the header's right with its read line, as on the dashboard. When that screen's Receive here shows an address, a press runs the Balance read and, when that read ends with amounts, the Receive read for the same wallet (the section's address is replaced by the read's result, SP-9). One press, two jobs in a row; the button stays dimmed until the second ends.

## SP-8 The wallet screen

Opened from a cell, the picker (SP-9), the crumb, or after an action (SP-10, SP-11). It shows wallet (k, e) in the shell, with the crumb (SP-5). Top to bottom:

1. **Header.** Title: <R>. Subtitle: "<GLOSS e> · Main wallet · <KIND>", where <KIND> is T-WS-01 (wait wallet with an epoch date or a calendar date), T-WS-02 (wait wallet with neither), T-WS-03 (date wallet with an epoch date or a calendar date), or nothing (and its " · " goes) for a wallet with neither. Under the subtitle: the plain line of wallet (k, e)'s receive label and "Show details" holding the label, or the label itself, unfolded, when the rule reads none (the built Balance row's, UI §12.2 "Plain words" [W3e]; block waits in it in the I1 form, SP-23). Right: Recheck balance and its read line (SP-7).
2. **Notes**, only one, by the epoch's kind: open: T-WS-04 (heading) and T-WS-05, amber, solid; inside the lead: T-WS-06, amber, outlined. A wallet with a calendar date shows T-WS-21 for T-WS-05 and T-WS-22 for T-WS-06. Takes deposits and later: none, except that a wait wallet whose oldest coin is **due** (its open height, item 4, at or below `blocks`: its heirs can spend it now) shows T-WS-26 when **Move forward has a target** (the kept export lists a member of refuge k at an epoch other than 0, and d(k) is an epoch: the Move forward row below is not off for T-AC-08 or T-SD-10), else T-WS-27, amber, solid (STOP-R3-A, Brian 2026-11-19: "nudged to move to next epoch if an epoch applies (eg, after()) and if not refresh is encouraged").
3. **Saved-PSBT notes** of this wallet, then T-PN-06 under them when one or more notes show (SP-12).
4. **The wait or date card.** A wait wallet with counted outputs: T-WS-07, `<OLDEST WHEN>` being `when()` of the wallet's open height (SP-2 A coin's opening: the oldest coin's, or a deposit's with no confirmed output). T-WS-08 is retired: an epoch date that comes first is that open height. A date wallet with coins and an epoch date: T-WS-09; with coins and a calendar date: T-WS-23. A wait wallet with counted outputs and a calendar date shows T-WS-24 after T-WS-07 while the date is not reached (SP-2 Unordered locks). Any wallet with no counted output: T-WS-10. The oldest coin is the confirmed counted output with the most confirmations c; its open height is the SP-2 open height for h = blocks - c + 1 ((blocks - c + 1) + N when its only heir lock is that wait), and a deposit row's `<OPEN WHEN>` is its own coin's.
5. **Deposits** (wait wallets only): the lead T-WS-11, then T-WS-12 only when the wallet has an epoch date (T-WS-25 when it has a calendar date); a wallet with any `from` heir lock and an ordered opening shows the lead T-WS-34 in place of T-WS-11 and T-WS-12 (SP-2 A coin's opening); then one row per counted output, newest first: T-WS-13 (confirmed) or T-WS-14 (unconfirmed).
6. **Actions card**: the buttons "Receive", "Send", "Refresh the wait", "Move forward", each with its line or its off reason beside it (below), then the foot T-WS-15.
7. **Receive here** (SP-9).

Action lines and states (every off control is shown at 0.5 with its reason beside it, G3):

| control | on when | its line when on | off reason |
|---|---|---|---|
| Receive | a read with amounts, and e = d(k) | none | no read with amounts: the panel's text (SP-6); e is not d(k): T-WS-16, with the button T-WS-17 (opens wallet (k, d(k))) and T-WS-18; d(k) none: T-SD-10; d(k) refused: T-WS-19 and mr's panel (SP-2) |
| Send | a read with amounts, wallet (k, e) has confirmed counted outputs, its receive descriptor begins `wsh(`, and its label has a part ending ` any time` | none | no read with amounts: the panel's text; no confirmed outputs: T-WS-20; `tr(`: the built taproot text (Q-12); no any-time part: the built no-any-time text (Q-13) |
| Refresh the wait | as Send, and the wallet is a wait wallet | T-AC-03, and for an open epoch also T-AC-04 | as Send's; a date wallet with an epoch date or a calendar date: T-AC-05; any other date wallet (no lock to wait for): T-AC-34; d(k) refused: T-WS-19 (SP-2) |
| Move forward | as Send, and the target epoch (SP-11) exists | T-AC-06 (target d(k)) or T-AC-07 (target e + 1) | as Send's; the kept export lists no member of refuge k at any epoch but 0 (a card with no epoch axis, recon case C): T-AC-08; d(k) none: T-SD-10; d(k) refused: T-WS-19 (SP-2). A target wallet missing from the export stops Continue with T-RH-06 |

## SP-9 Receive

**From the dashboard header.** "Receive" opens the picker (title T-RC-01, lead T-RC-02, one row per refuge in the grid's row order, then "Cancel"). A row names its deposit epoch: T-RC-03 (date wallet with an epoch date), T-RC-07 (date wallet with a calendar date), T-RC-12 (wait wallet with an epoch date or a height floor; T-RC-04 is retired, its opening computed), T-RC-08 (wait wallet with a calendar date), T-RC-05 (wait wallet with neither), T-RC-06 (neither); a refuge whose d(k) is none shows T-SD-10, and one whose d(k) is refused T-WS-19, greyed. Choosing a row opens wallet (k, d(k)) with Receive pressed (pass 1 Q1). A Refugium with one refuge skips the picker: "Receive" opens wallet (0, d(0)) with Receive pressed (minimize-user-work); when d(0) is none or refused it opens the picker, its one row greyed (SP-2).

**On the wallet screen.** The actions card's "Receive" scrolls to the Receive here section, focuses its button, and, when the section shows no address yet, presses it (GRID WALK Q8 (a)). The section, top to bottom (pass 1 Q2): the heading T-RH-01; the button T-RH-02; a read-only text box (IBM Plex Mono) holding the address, or at rest T-RH-03 in it, dim; "Copy" (built, the clipboard rule of §8 step 9); the amber lines (the built signer trailer, Q-14, and no-signer text, Q-15; after "Checked, not every seat tied", verify's last line); T-RB-06; then mr's panel (built `mr_panel`, every line the hand-out printed). Off (e is not d(k)): the section shows the Receive off reason (SP-8) instead of the button and box.

**The hand-out.** A press of T-RH-02 runs a Receive read (the built job, UI §12.2 "Receive" steps 1 to 4) on wallet (k, d(k)) instead of member (0, 0) (the built request is fixed at epoch 0, Q-27): step 1 takes wallet (k, d(k))'s receive descriptor (SP-2); step 3 runs `api::address` with `epoch` d(k), `slot` 0, `shape` k (`None` for 0), `index` i, `change` false, the read's tip and `guards.min_lead` 180, `guards.accept_deadline` false; every other field as built. Its states and texts are the built ones with the wallet named: No unused address T-RH-04 (was Q-16), Addresses disagree T-RH-05 (was Q-17), No member T-RH-06 (was Q-18). The address stays until the next Receive read or until the holder leaves the screen.

## SP-10 Send in the new shell

- Opened from wallet (k, e)'s "Send" (SP-8). The crumb's fourth part is T-SD-01. The lead T-SD-02 heads the screen.
- **From** is fixed, a card, not a list: T-SD-03, under it the From member's plain line and "Show details" holding its label, or the label itself when the rule reads none (the built From item's, UI §12.3 [W3e]), then T-SD-04. When refuge k's members (e, s), s above 0, hold counted coins, one line per such member: T-SD-05.
- The fields Pay to, Amount, the everything choice and Fee rate, Build, Review, Save and every refusal are the built ones (UI §12.3) with: the everything label T-SD-06 (was Q-19); the same-coins line T-SD-07 (was Q-25); the coins-gone text T-SD-08 (was Q-26).
- **Change** (SEND CHANGE RULED 2026-11-18; fixes the built epoch-0 change, Q-20): the change goes to wallet (k, c), c = max(e, d(k)): the From wallet's own epoch while it still takes deposits, else the epoch that takes deposits now (d read by Build after its tip call, with that tip). As UI §12.3 "Change address", on the change descriptor of wallet (k, c), with `api::address` given `epoch` c, `change` true, `shape` k (`None` for 0), `guards.min_lead` 180, `guards.accept_deadline` false and Build's tip. Its refusals and states stop Build as today, with T-RH-04 to T-RH-06 naming wallet (k, c). When d(k) is none (SP-2), see the change fallback below. When d(k) is refused, a Build that needs change (the everything choice off) stops before any hand-out with mr's refusal, as a refused change address does, and shows no T-SD-09 block; with the everything choice on, Build needs no d(k) and runs as built. The change mark stays the built "Change, back to this Refugium".
- **Change fallback** (d(k) none: `api::first_receivable_epoch` at `min_lead` 180 answers `Ok` with no epoch, SP-2; P4 (a) and the STOP-3 ruling, architect 11-18 under Brian's overnight grant): the change goes back to the From wallet (k, e). The block below shows only while the everything choice is off, as that choice makes no change. The first Build that finds no d(k) stops before any hand-out and shows, between the Fee rate field and Build, an amber block: heading T-SD-09, then T-SD-10, then T-SD-11 when e is open or T-SD-12 when e is inside the lead (T-SD-16 and T-SD-17 for a wallet with a calendar date). Here e is open when the `min_lead` 0 call (o) returns no epoch, refuses, or returns an epoch above e; otherwise e is inside the lead (with no d(k), every epoch from o on opens within the lead). **Open**: the field label T-SD-13, the sentence T-AC-22 shown once, a text field (empty on every open of Send), and under it T-AC-23 until it matches, T-AC-24 once it matches (matched as in SP-11); beside Build while off: T-SD-14. **Inside the lead**: one tick box labelled T-AC-28, unticked on every open of Send; beside Build while off: T-SD-15. Build turns on when the block is satisfied. The next Build reads the tip, d(k) and o again: with d(k) still absent and e of the same kind, it asks `api::address` for the change of wallet (k, e) as the Change rule above, with `epoch` e and `guards.accept_deadline` true; with e now of the other kind, the block is drawn again for that kind, not acknowledged, and Build stops; with d(k) now present, the block goes and the Change rule applies. Changing Pay to, Amount or Fee rate keeps the acknowledgement; Back and Esc drop it. A refusal of the (k, e) hand-out stops Build as the Change rule says. When d(k) has a value and mr refuses epoch c for any reason (for example as beyond the heir's default scan), this fallback does not apply: Build stops with mr's refusal, as for any change address.
- "Back" (built) and "Cancel" are one button, "Back", which returns to wallet (k, e) (GRID WALK Q3); Esc does the same (SP-5). After a save, the same button returns there and the wallet shows the saved-PSBT note (SP-12).

## SP-11 Refresh the wait and Move forward

**What each moves.** All of wallet (k, e)'s counted outputs with 1 or more confirmations, as inputs, to one output (the inputs' sum, fee subtracted, `subtractFeeFromOutputs` [0]), with no change. Hidden variants' coins never move here. Unconfirmed outputs stay; when there are any, step 1 shows T-AC-09.

**The target.** Refresh the wait: wallet (k, e) itself. Move forward: wallet (k, d(k)) when e < d(k) (pass 1 Q6); wallet (k, e + 1) when e >= d(k) (pass 2 Q5).

**Step 1, "What changes"** (crumb part T-AC-01 or T-AC-02). The stepper reads T-AC-10. Top to bottom: the lead (T-AC-11 refresh, T-AC-12 move); T-AC-09 when it applies; the acknowledgement block (refresh only, below); the Fee rate field (the built field, refusal and rules, UI §12.3); the box headed T-AC-13 holding T-AC-14, T-AC-15 and T-AC-16; then "Cancel" and "Continue". Cancel and Esc return to wallet (k, e) and keep nothing.

**The acknowledgement block** (refresh only; Move forward never needs one, since its target is d(k) or later):

- **Open epoch** (e < o): amber block: heading T-AC-17, body T-AC-18 (T-AC-35 for a wallet with a calendar date), T-AC-19, the button T-AC-20 (opens Move forward's step 1 for this wallet), the field label T-AC-21, the sentence T-AC-22 shown once, a text field (empty on every open), and under it T-AC-23 until it matches, T-AC-24 once it matches. The field matches when its text, with leading and trailing white space removed and every run of white space inside made one space, equals T-AC-22 ignoring letter case (Unicode lower case of both). Paste is allowed. Beside Continue while off: T-AC-25 (pass 1 Q5 RULED; pass 2 Q6, Q7).
- **Inside the lead** (o <= e < d): amber block: heading T-AC-26, body T-AC-27, T-AC-19, the button T-AC-20, then one tick box labelled T-AC-28 (T-AC-36, T-AC-37 and T-AC-38 in place of T-AC-26, T-AC-27 and T-AC-28 for a wallet with a calendar date), unticked on every open. Beside Continue while off: T-AC-29 (pass 2 Q8).
- **Takes deposits or later**: no block.

**Continue** is on when the fee rate is accepted, the block (if any) is satisfied, and no job runs; otherwise off with the first that applies of: the running job's line, T-AC-25 or T-AC-29, the Fee rate refusal text. Continue runs one Build job (the built job, UI §12.3 order) with these differences: the target address replaces the change address step: Receive's steps 1 to 4 on the target wallet's receive descriptor, with `api::address` given `epoch` the target's, `slot` 0, `shape` k, `change` false, `guards.min_lead` 180, and `guards.accept_deadline` true exactly when the action is a refresh of an open or inside-the-lead epoch (else false); `walletcreatefundedpsbt` gets every confirmed output of wallet (k, e) as inputs, `outputs` [{target address: inputs' sum}], `subtractFeeFromOutputs` [0], no `changeAddress`; `getaddressinfo` and its own-address warning are not run (the target is always this Refugium's; pass 2 architect 6). The hand-out runs only at Continue, so a cancelled step 1 hands out nothing. A refusal or error leaves step 1 with that state's text under the buttons, its fields and the acknowledgement kept. Continue's Build job first reads the tip and calls d(k) and o(k) again with it (SP-7's two calls); when e's kind or Move forward's target differs from step 1's, Build stops before any hand-out, step 1 is drawn again for the new values with its acknowledgement cleared, and T-AC-33 shows under the buttons (architect r1 I-3); the new values replace refuge k's held d, o and tip (SP-7; plan review r2, Brian 2026-11-19). When the new values leave the action off (d(k) none or refused), Build stops before any hand-out, step 1 is left and wallet (k, e) shows, drawn for the new values, with the action's button off and its own off reason (T-SD-10 or T-WS-19) and no T-AC-33 (ruling R3, Brian 2026-11-19, revised). This check comes before the kind-or-target check above: when it applies, that check does not and T-AC-33 does not show. Refresh the wait is off only for d(k) refused (the table above); with d(k) none it stays on and Continue goes on to the kind check.

**Step 2, "Save for signing".** The built Review lines (outputs, fee, inputs, "Not signed"), with the one output marked T-AC-30 instead of the change mark; mr's panel with every line the hand-out printed (for an open epoch it carries mr's warnings, for example M-03 and M-04; for an inside-the-lead epoch M-06; for the deposit epoch only lines such as M-08); "Save unsigned PSBT…" (built save dialog). After a save: the built "Saved to <path>.", under it T-PN-07 when the note was not kept (SP-12), T-SD-07, then the button T-AC-31. Before a save the button T-AC-32 returns to step 1 with its fields and acknowledgement kept and the PSBT dropped; Esc does the same. After a save, T-AC-31 and Esc open wallet (k, e), which shows the saved-PSBT note (GRID WALK Q3, Q7).

## SP-12 The saved-PSBT note

- A save (Send, Refresh the wait, Move forward) adds a note to the From wallet's screen, newest first: heading T-PN-01 (Send), T-PN-02 (refresh) or T-PN-03 (move), the body T-PN-04 (Send, refresh) or T-PN-05 (move), and "Dismiss". When one or more notes show, T-PN-06 shows once under them (P3 (a), architect ruling 11-18 under Brian's overnight grant).
- It goes when the holder presses Dismiss, or when a read with amounts lists none of the PSBT's inputs (its coins moved). Nothing else removes it; a later save of another PSBT adds a second note.
- **Where it is kept** (STOP-1 (a), Brian 2026-11-18): in this Refugium's save item (encrypted), written at the holder's next Save (UI §10.3). Notes are not on the plates; T-PN-06 says so.
- **The record** (Q2, architect ruling 11-18): one record per note, of a new kind, home tier 2 (it names the holder's coins and amounts), inside this Refugium's item. Its bytes, in order: refuge k (u16), epoch e (u64), action (u8: 1 Send, 2 refresh, 3 move), move target epoch (u64, 0 otherwise), amount (u64, satoshis), saved at (u64, Unix seconds), input count (u16), then each input (36 bytes: txid, then vout). Auto-removal needs every input, so a digest of the inputs is not enough. Its kind is 0x000B, the next free one: 0x0001 to 0x000A are taken, 0x0009 by the kit notes and 0x000A by the Mint replay (crates/refugium-view/src/saveload/format.rs@9eb7c616:L51-71; design/SPEC_gui_save_load_v0.md SL-10, SL-11). 0x000B joins the kinds a save replaces (`KNOWN_KINDS`, crates/refugium-view/src/saveload/file.rs@9eb7c616:L712-722), so a Save writes exactly the notes the wallet screens hold, and a dismissed note's record is not kept byte for byte as an unknown kind.
- **The size bound** (P2 (a), architect ruling 11-18 under Brian's overnight grant): the fixed fields are 37 bytes, the record header 7, so a note is 44 + 36 per input bytes. A standard transaction weighs at most 400,000 WU and an input at least 165 WU, so at most 2,424 inputs: one note is at most 87,308 bytes. All note records of a file together stay within 131,072 bytes (128 KiB): any one standard PSBT's note therefore fits an empty list, and 917,296 bytes of slot 0's body plaintext (1,048,368 bytes) stay for everything else. A save whose note would pass the budget still saves the PSBT file; the note is not kept, the save shows T-PN-07 on the line under the built "Saved to <path>.", which stays, and the note that was not kept never shows (STOP-4 ruling). The budget counts every note record in the file: the open Refugium's notes as its wallet screens hold them (written or not yet), plus the kind-0x000B records of every other item of the file as the file holds them (`OpenFile::body`). Nothing is dropped silently; Dismiss, or the coins moving, frees room. The budget stops notes from making the save-load spec's T21 refuse a Refugium item whole.

## SP-13 Finding your way, the Recovery manual and the glossary

- **"Finding your way"** is a page reached from the entry "Finding your way" on the "How Refugium works" page (pass 2 Q12, P5 (a)): title T-FW-01, lead T-FW-02, then thirteen items, each a bold name and a line, in this order: T-FW-03, T-FW-04, T-FW-05, T-FW-06, T-FW-07, T-FW-08, T-FW-09, T-FW-10, T-FW-11, T-FW-12, T-FW-13, T-FW-14, T-FW-15. It carries no crumb; Esc and its "Close" return to where it was opened from (the "How Refugium works" page).
- **The Recovery manual** is reached from a "Recovery manual" button in the Plates header, a "Recovery manual" row in Settings, and a "Recovery manual" entry in "How Refugium works" (pass 1 Q12). **The glossary** is reached from a "Glossary" row in Settings and a "Glossary" entry in "How Refugium works". Neither is built. Until they are, each entry point is built on its unbuilt host page and opens the T-NV-01 page (STOP-5 ruling, architect 11-18 under Brian's overnight grant), so T-FW-04, T-FW-07 and T-FW-11 stay true.
- **Unbuilt targets** (STOP-2 (a), Brian 2026-11-18). Each of the rail's Plates, Signers and Settings, and the dashboard's "How Refugium works", opens a page that has no crumb (rail screens carry none, SP-5) and says T-NV-01, with the button T-NV-02 and no other control than these entry points (STOP-5 ruling): Plates, a "Recovery manual" button at the top of the page; Settings, the rows "Recovery manual" and "Glossary"; "How Refugium works", the entries "Finding your way" (which opens the page above, P5 (a), architect ruling 11-18 under Brian's overnight grant), "Recovery manual" and "Glossary", in that order. Each "Recovery manual" and "Glossary" opens a page with T-NV-01 and T-NV-02 only. Close and Esc return to the dashboard from a rail target and from "How Refugium works", and to the screen the page was opened from otherwise. Each is replaced by its own content when its spec is built.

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
| T-DB-07 | wait wallet cell with a calendar date | opens <DATE> at the latest | architect lock-kind sweep truth QT (a), from T-DB-04 |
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
| T-RC-07 | picker row, date wallet, calendar date | <R>: deposits go to <E>, which opens to your heirs on <DATE>. | STOP-R3-B, from T-RC-03 |
| T-RC-08 | picker row, wait wallet with a calendar date | <R>: deposits go to <E>. Each deposit opens to your heirs <WAIT> after it arrives, or on <DATE> if that comes first. | architect lock-kind sweep truth QT (a), from T-RC-04 |
| T-RC-09 | picker row, date wallet, both dates | <R>: deposits go to <E>, which opens to your heirs at <EPOCH WHEN> or on <DATE>, whichever comes first. | architect lock-kind sweep truth QT (a), from T-RC-03 |
| T-RC-10 | picker row, wait wallet, both dates | <R>: deposits go to <E>. Each deposit opens to your heirs <WAIT> after it arrives, at <EPOCH WHEN> or on <DATE>, whichever comes first. | architect lock-kind sweep truth QT (a), from T-RC-04 |
| T-RC-11 | picker row, wait wallet with a calendar floor | <R>: deposits go to <E>. Each deposit opens to your heirs <WAIT> after it arrives or on <FLOOR>, whichever comes later. | architect lock-kind sweep truth QT (a), from T-RC-05 |
| T-RC-12 | picker row, wait wallet with a `from` lock, ordered | <R>: deposits go to <E>. A deposit confirmed in the next block opens to your heirs at <NEW WHEN>. | Brian 2026-11-19 truth ruling, from T-RC-04 |
| T-WS-01 | subtitle kind | opens <WAIT> after each deposit or on its date | pass 2 W-R5-1 |
| T-WS-02 | subtitle kind | opens <WAIT> after each deposit | pass 2 W-R5-1 |
| T-WS-03 | subtitle kind | opens on a date | pass 1 board D4 |
| T-WS-04 | open note heading | Your heirs can spend these coins now | pass 2 W-R5-2 |
| T-WS-05 | open note body | <E> opened to your heirs at <HEIGHT>, and it stays open: coins sent here later are open to your heirs at once. Move them forward to put them back under a later date. | pass 1 W-D4-1, pass 2 W-R5-2 |
| T-WS-06 | inside-the-lead note | <E> opens to your heirs at <EPOCH WHEN>, <DAYS TO DATE> from now, inside your lead time. Move these coins forward before then. | author, from pass 1 W-D5-2; I1 form (architect Q1) |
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
| T-WS-21 | open note body, calendar date | <E> opened to your heirs on <DATE>, and it stays open: coins sent here later are open to your heirs at once. Move them forward to put them back under a later date. | STOP-R3-B, from T-WS-05 |
| T-WS-22 | inside-the-lead note, calendar date | <E> opens to your heirs on <DATE>, inside your lead time. Move these coins forward before then. | STOP-R3-B, from T-WS-06 |
| T-WS-23 | date card, calendar date | Every coin in this wallet opens to your heirs on <DATE>. | STOP-R3-B, from T-WS-09 |
| T-WS-24 | wait card, calendar date | <E> itself opens to your heirs on <DATE>, if that comes first. | architect lock-kind sweep truth QT (a), from T-WS-08 |
| T-WS-25 | deposits lead, calendar date | Every deposit in this epoch is also open to your heirs from <DATE>. | architect lock-kind sweep truth QT (a), from T-WS-12 |
| T-WS-26 | due note, Move forward has a target | Your heirs can spend the oldest coins here now: their wait has ended. Move them forward to put them back under a later date. | STOP-R3-A; architect lock-kind sweep Q5 (a), from T-WS-05 |
| T-WS-27 | due note, no target to move to | Your heirs can spend the oldest coins here now: their wait has ended. Refresh the wait to start their wait again. | STOP-R3-A; architect lock-kind sweep Q5 (a), from the grid's hover line |
| T-WS-28 | open note body, both dates | <E> opened to your heirs at <HEIGHT> or on <DATE>, whichever came first, and it stays open: coins sent here later are open to your heirs at once. Move them forward to put them back under a later date. | architect lock-kind sweep truth QT (a), from T-WS-05 |
| T-WS-29 | inside-the-lead note, both dates | <E> opens to your heirs at <EPOCH WHEN> or on <DATE>, whichever comes first, inside your lead time. Move these coins forward before then. | architect lock-kind sweep truth QT (a), from T-WS-06 |
| T-WS-30 | date card, both dates | Every coin in this wallet opens to your heirs at <EPOCH WHEN> or on <DATE>, whichever comes first. | architect lock-kind sweep truth QT (a), from T-WS-09 |
| T-WS-31 | subtitle kind, floor | opens <WAIT> after each deposit, not before its date | architect lock-kind sweep truth QT (a), from T-WS-02 |
| T-WS-32 | wait card, calendar floor ahead | The oldest coins here open to your heirs at <OLDEST WHEN> or on <FLOOR>, whichever comes later. | architect lock-kind sweep truth QT (a), from T-WS-07 |
| T-WS-33 | deposits lead, calendar floor | Every deposit into this wallet opens to your heirs <WAIT> after it confirms or on <FLOOR>, whichever comes later. | architect lock-kind sweep truth QT (a), from T-WS-11 |
| T-WS-34 | deposits lead, a `from` lock, ordered | A deposit confirmed in the next block opens to your heirs at <NEW WHEN>. | Brian 2026-11-19 truth ruling, from T-WS-11 and T-WS-12 |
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
| T-SD-09 | change fallback heading | No epoch of <R> takes deposits now, so the change goes back to <E> | architect P4 (a), STOP-3 ruling, 11-18 |
| T-SD-10 | change fallback body, first line | Every epoch of <R> has opened to your heirs or opens within 180 days, so none of them takes deposits. | architect STOP-3 ruling, 11-18 |
| T-SD-11 | change fallback body, open | <E> opened to your heirs at <HEIGHT>: your heirs can spend this payment's change at once. | architect STOP-3 ruling, 11-18 |
| T-SD-12 | change fallback body, inside the lead | <E> opens to your heirs at <EPOCH WHEN>, <DAYS TO DATE> from now: from <HEIGHT> your heirs can spend this payment's change. | architect STOP-3 ruling, 11-18 |
| T-SD-13 | change fallback field label | To build with this change, type this sentence: | architect STOP-3 ruling, 11-18 |
| T-SD-14 | beside Build, change fallback, open | Build turns on when the sentence matches. | architect STOP-3 ruling, 11-18 |
| T-SD-15 | beside Build, change fallback, inside the lead | Build turns on when the box is ticked. | architect STOP-3 ruling, 11-18 |
| T-SD-16 | change fallback body, open, calendar date | <E> opened to your heirs on <DATE>: your heirs can spend this payment's change at once. | STOP-R3-B, from T-SD-11 |
| T-SD-17 | change fallback body, inside the lead, calendar date | <E> opens to your heirs on <DATE>: from that date your heirs can spend this payment's change. | STOP-R3-B, from T-SD-12 |
| T-SD-18 | change fallback body, open, both dates | <E> opened to your heirs at <HEIGHT> or on <DATE>, whichever came first: your heirs can spend this payment's change at once. | architect lock-kind sweep truth QT (a), from T-SD-11 |
| T-SD-19 | change fallback body, inside the lead, both dates | <E> opens to your heirs at <EPOCH WHEN> or on <DATE>, whichever comes first: from then your heirs can spend this payment's change. | architect lock-kind sweep truth QT (a), from T-SD-12 |
| T-SD-20 | change fallback body, calendar floor | <E> holds this payment's change: it opens to your heirs <WAIT> after it confirms or on <FLOOR>, whichever comes later. | architect lock-kind sweep truth QT (a), from T-WS-11 |
| T-SD-21 | change fallback body, height floor | <E> holds this payment's change: confirmed in the next block, it opens to your heirs at <NEW WHEN>. | Brian 2026-11-19 truth ruling, from T-SD-20 |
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
| T-AC-27 | inside-lead body | <E> opens to your heirs at <EPOCH WHEN>, <DAYS TO DATE> from now, whatever the wait. A refresh starts each coin's wait of <WAIT> again, but from <HEIGHT> your heirs can spend these coins, before that wait ends. | pass 2 W-R5-9, Q8; I1 form (architect Q1) |
| T-AC-28 | the tick box | I know my heir can spend this from <HEIGHT>, <DAYS TO DATE> from now. | author, pass 2 Q8; I1 form (architect Q1) |
| T-AC-29 | beside Continue, inside lead | Continue turns on when the box is ticked. | author |
| T-AC-30 | step 2 output mark | (<W>) | pass 1 W-D6-2 |
| T-AC-31 | after a save | Back to <E> | pass 1 W-D6-4 |
| T-AC-32 | step 2 before a save | Back to What changes | pass 1 board D6 |
| T-AC-33 | step 1, under the buttons, the chain moved | The chain moved since you opened this screen. Check what changes and confirm again. | architect r1 I-3 |
| T-AC-34 | Refresh off, no lock | <R> has no wait to start again. | architect lock-kind sweep C7, from T-AC-05 |
| T-AC-35 | open block body, calendar date | <E> opened to your heirs on <DATE>. A refresh keeps the coins in <E>: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms. | STOP-R3-B, from T-AC-18 |
| T-AC-36 | inside-lead heading, calendar date | <E> opens to your heirs on <DATE>, before this new wait ends | STOP-R3-B, from T-AC-26 |
| T-AC-37 | inside-lead body, calendar date | <E> opens to your heirs on <DATE>, whatever the wait. A refresh starts each coin's wait of <WAIT> again, but from that date your heirs can spend these coins, before that wait ends. | STOP-R3-B, from T-AC-27 |
| T-AC-38 | the tick box, calendar date | I know my heir can spend this from <DATE>. | STOP-R3-B, from T-AC-28 |
| T-AC-39 | open block body, both dates | <E> opened to your heirs at <HEIGHT> or on <DATE>, whichever came first. A refresh keeps the coins in <E>: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms. | architect lock-kind sweep truth QT (a), from T-AC-18 |
| T-AC-40 | inside-lead heading, both dates | <E> opens to your heirs at <EPOCH WHEN> or on <DATE>, whichever comes first, before this new wait ends | architect lock-kind sweep truth QT (a), from T-AC-26 |
| T-AC-41 | inside-lead body, both dates | <E> opens to your heirs at <EPOCH WHEN> or on <DATE>, whichever comes first, whatever the wait. A refresh starts each coin's wait of <WAIT> again, but from then your heirs can spend these coins, before that wait ends. | architect lock-kind sweep truth QT (a), from T-AC-27 |
| T-AC-42 | the tick box, both dates | I know my heir can spend this from <HEIGHT> or <DATE>, whichever comes first. | architect lock-kind sweep truth QT (a), from T-AC-28 |
| T-PN-01 | note heading, Send | You saved a PSBT that sends <AMOUNT> from this wallet | pass 2 W-R1-5 |
| T-PN-02 | note heading, refresh | You saved a PSBT that refreshes <AMOUNT> in this wallet | author |
| T-PN-03 | note heading, move | You saved a PSBT that moves <AMOUNT> to <T> | pass 1 W-D6-5 |
| T-PN-04 | note body, Send and refresh | Until it is signed and sent, and its transaction confirms, its coins stay in this wallet. A PSBT you build before this one confirms spends the same coins: only one of them can confirm. | pass 2 W-R1-5 |
| T-PN-05 | note body, move | Until it is signed and sent, and its transaction confirms, these coins stay here. Once it confirms, they show in <T>. A PSBT you build before this one confirms spends the same coins: only one of them can confirm. | pass 1 W-D6-5 |
| T-PN-06 | under the notes, when one or more show | Notes are not on your plates. They are kept in your save file when you save, so a Restore from plates does not bring them back. | Brian STOP-1 typed words; architect P3 (a), 11-18 |
| T-PN-07 | under "Saved to <path>.", note budget full | This PSBT has no note: your save file has no room for more notes. Dismiss the notes you no longer need. | architect P2 (a), STOP-4 ruling, 11-18 |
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
| T-NV-01 | every unbuilt page | Not in this version yet. | Brian STOP-2 (a) |
| T-NV-02 | the button on an unbuilt page | Close | architect Q4 |

Further placeholders: `<TOTAL>` the confirmed plus unconfirmed sum of every counted output; `<AMOUNT>` an amount in the sbtc form; `<OLDEST WHEN>` and `<OPEN WHEN>` are `when()` of the oldest coin's and that output's open height (SP-8 item 4); `<D>` is `epoch_title(d(k))`; `<T>` and `<GLOSS t>` name the target wallet's epoch; `<PATHS>` is the built not_signed list (the From label's parts ending ` any time`, joined " or ").

## SP-15 Quote rows (built and UI spec text this spec quotes; the gate checks each)

| id | cite | quote |
|---|---|---|
| Q-01 | crates/refugium-view/src/dashboard/format.rs@9eb7c616:L145-151 | "Origin".to_owned() |
| Q-02 | crates/mr-gui/ui/round/restore.slint@9eb7c616:L385-393 | label: "Continue"; primary: true; enabled: RestoreBridge.s6-continue; |
| Q-03 | crates/refugium-view/src/balance/texts.rs@9eb7c616:L19 | Refugium Wallet needs this Refugium checked and watched again: press Check (Restore, step 5), then 'Watch this Refugium'. |
| Q-04 | crates/refugium-view/src/balance/texts.rs@9eb7c616:L10 | pub const REFRESH_LABEL: &str = "Refresh"; |
| Q-05 | crates/refugium-view/src/balance/texts.rs@9eb7c616:L25 | Press Refresh to read this Refugium's amounts. |
| Q-06 | crates/refugium-view/src/balance/texts.rs@9eb7c616:L30 | Bitcoin Core is scanning this Refugium's wallet: {p} %. Press Refresh when it has finished. |
| Q-07 | crates/refugium-view/src/balance/texts.rs@9eb7c616:L41 | Bitcoin Core counts {difference} sBTC in this wallet outside the epochs listed above. |
| Q-08 | crates/refugium-view/src/balance/texts.rs@9eb7c616:L36 | Read from Bitcoin Core at {at}, block {blocks}. Press Refresh to read again. |
| Q-09 | crates/refugium-view/src/balance/texts.rs@9eb7c616:L70-72 | Shown until a payment to it arrives. Before you give it to a second payer, press Refresh: once Bitcoin Core sees the first payment, Refresh gives a new address. |
| Q-10 | crates/refugium-node/src/job.rs@9eb7c616:L108 | JobKind::BalanceRead \| JobKind::ReceiveRead => Some("Refresh"), |
| Q-11 | crates/refugium-node/src/checks.rs@9eb7c616:L96 | Your node is still syncing (block {blocks} of {headers}). Press {button} when it has caught up. |
| Q-12 | crates/refugium-view/src/send/texts.rs@9eb7c616:L32-33 | This version cannot build a PSBT for a taproot refuge: Bitcoin Core would under-count its size and fee, and mr's library gives no input weight to correct it. |
| Q-13 | crates/refugium-view/src/send/texts.rs@9eb7c616:L35 | No spending path of these coins spends at any time; this version builds PSBTs for that path only. |
| Q-14 | crates/refugium-view/src/balance/texts.rs@9eb7c616:L64-65 | before the first deposit to this refuge, check this address on a signer's screen |
| Q-15 | crates/refugium-view/src/balance/texts.rs@9eb7c616:L67-68 | This version cannot show it on a signer. On signet you may use it without that check. |
| Q-16 | crates/refugium-view/src/balance/texts.rs@9eb7c616:L50-51 | Every address 0 to 999 of this refuge's Origin epoch has received a payment. This version cannot hand out another. |
| Q-17 | crates/refugium-view/src/balance/texts.rs@9eb7c616:L56 | Refugium Wallet (mr) and Bitcoin Core derived different addresses for this refuge's Origin epoch, address {i}. Do not deposit to either. This is a bug in Refugium Wallet. |
| Q-18 | crates/refugium-view/src/balance/texts.rs@9eb7c616:L61 | mr listed no receive descriptor for this refuge's Origin epoch. This version cannot hand out an address for this Refugium. |
| Q-19 | crates/refugium-view/src/send/texts.rs@9eb7c616:L19 | Send everything from this epoch |
| Q-20 | crates/refugium-view/src/send/build.rs@9eb7c616:L162-172 | fn change_request( inputs: &Inputs, shape: Option<usize>, index: u32, tip: Tip, ) -> Option<AddressRequest> { Some(AddressRequest { card: inputs.card.clone(), epoch: 0, |
| Q-21 | design/SPEC_ui_refugium_wallet.md@9eb7c616:L4181 | - **Lead time** (*default*): 180 days, editable per setup, never below mr's |
| Q-22 | crates/refugium-view/tests/dashboard_format.rs@9eb7c616:L116 | assert_eq!(wait_text(52_560), "328 days"); |
| Q-23 | crates/refugium-view/src/dashboard/format.rs@9eb7c616:L114-118 | pub fn when(height: i64, dating: Dating) -> String { match dating.tip() { None => block(height), Some(_) => format!("{}, {}", block(height), date_line(height, dating)), |
| Q-24 | crates/refugium-view/src/balance/title.rs@9eb7c616:L115-116 | Each refuge's part of the title, in shape order: its name when it has one, |
| Q-25 | crates/refugium-view/src/send/texts.rs@9eb7c616:L48-49 | Building another PSBT may spend the same coins; only one of them can confirm. |
| Q-26 | crates/refugium-view/src/send/texts.rs@9eb7c616:L53-54 | Otherwise this PSBT, and any copy saved, may not be accepted; build a new one. |
| Q-27 | crates/refugium-view/src/balance/receive.rs@9eb7c616:L120-126 | epoch: 0, |
| Q-28 | design/SPEC_ui_refugium_wallet.md@9eb7c616:L4073-4076 | This round has no sidebar: Balance opens from Restore step 6's "Continue" at Watching, and Receive and Send open from Balance [D24-E7]. |
| Q-29 | design/SPEC_ui_refugium_wallet.md@9eb7c616:L3942-3944 | On-screen text writes "Epoch III"; wherever a command or kit note is shown it adds "(mr epoch 3)". |
| Q-30 | design/SPEC_ui_refugium_wallet.md@9eb7c616:L6071 | This round hands out member (0, 0) only: epoch 0, slot 0 (MD23-7). |
| Q-31 | design/SPEC_ui_refugium_wallet.md@9eb7c616:L6016-6017 | 8. otherwise (no read since the run reached Watching): "Press Refresh to read this setup's amounts." |
| Q-32 | design/SPEC_ui_refugium_wallet.md@9eb7c616:L6113-6114 | "Send" (button on the Balance screen) builds one unsigned PSBT from one member and saves it to a file. Signing and broadcasting are not part of this round. |
| Q-33 | design/SPEC_ui_refugium_wallet.md@9eb7c616:L6191 | Change never leaves the From member's shape (its refuge). |
| Q-34 | design/SPEC_ui_refugium_wallet.md@9eb7c616:L6249-6251 | non-English seeds in Create; a guided move-coins flow; the travel presign flow; |
| Q-35 | design/SPEC_ui_refugium_wallet.md@9eb7c616:L4186-4187 | A guided move flow is later. |
| Q-36 | mr:crates/mr-codec/src/app/request.rs@3815bb4e:L653-654 | /// Accept a deadline already past or closer than --min-lead. pub accept_deadline: bool, |
| Q-37 | mr:crates/mr-codec/src/app/request.rs@3815bb4e:L657-658 | /// The minimum lead, in days (default 30). pub min_lead: u32, |
| Q-38 | mr:crates/mr-codec/src/hot.rs@3815bb4e:L661 | pub fn days_text(seconds: i128) -> String { |
| Q-40 | crates/refugium-view/src/balance/plain.rs@9eb7c616:L63-64 | "about {} after each deposit", mr_codec::hot::days_text(seconds) |
| Q-39 | design/SPEC_ui_refugium_wallet.md@9eb7c616:L3934-3936 | Every date, duration and block-to-time conversion comes from the library, with mr's rules (durations rounded down in the "after N days" family). The height is shown beside every date. The UI never converts blocks to time. |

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
- **E3 (§12.2, Balance).** Every "Balance screen" and "Balance opens" sentence reads "the dashboard"; Restore step 6's "Continue" at Watching reads "Open your Refugium". Why: GRID WALK Q1, pass 1 Q10. Brian 2026-11-19: the Node screen's place label for the dashboard reads "Continue to Dashboard"; Restore step 6's waiting line reads "Open your Refugium works once Bitcoin Core is watching this Refugium."
- **E4 (§12.2 "Receive", Q-30).** Replace the quoted sentence with: "Receive hands out wallet (k, d(k)): epoch d(k), the first receivable epoch at the 180-day lead, slot 0, shape k (screens plan SP-2, SP-9)." Steps 1 to 3 take that wallet's descriptor and epoch; the state texts become T-RH-04 to T-RH-06. Why: GRID WALK Q2, pass 1 Q1, Q2, Q19.
- **E5 (§12.2 items 6 and 8, "Reads", Q-31).** "Refresh" reads "Recheck balance" in item 6, item 8 (Q-31) and the read line. Why: pass 1 Q4.
- **E6 (§4.2.1 row R14).** The job buttons list reads "(Check, Mint, Recheck balance, Show the next address, Build PSBT, Continue)", and {button} is the button the holder pressed to start the job (screens plan SP-7). Why: pass 1 Q4 and SP-9, SP-11.
- **E7 (§12.3, Q-32, Q-33).** Q-32 becomes: ""Send" (on the wallet screen, screens plan SP-10) builds one unsigned PSBT from that wallet's Main wallet member and saves it to a file. Signing and broadcasting are not part of this round." The everything label becomes T-SD-06; Save's line becomes T-SD-07; the coins-gone text becomes T-SD-08. After Q-33 add: "Its epoch is max(e, d(k)), e the From wallet's epoch and d(k) the first receivable epoch of that shape at the 180-day lead (screens plan SP-10)." Why: pass 2 Q3; SEND CHANGE RULED; pass 1 Q18 (a), Q20.
- **E8 (§7 "Move coins", Q-35; §13, Q-34).** Q-35 becomes "Refresh the wait and Move forward (screens plan SP-11) build and save the move's PSBT; signing it in the app is later." In Q-34, "a guided move-coins flow" becomes "signing a move in the app". Why: GRID WALK Q7.
- **E9 (§10.3).** Add: "A saved-PSBT note (screens plan SP-12) is kept in the save item, not on the plates." Why: STOP-1 (a), P3.
- **E10 (§5.4, Q-39).** Replace the first bullet with: "Every date, duration and block-to-time conversion comes from the library, with mr's rules. A wait of N blocks always shows the block count and a range at 9 and 11 minutes a block, mr's `hot::blocks_wait_text` verbatim: "52,560 blocks (328 to 402 days)" (low end rounded down, high end rounded up; hours, then minutes, when the low end is under a day, then under an hour). The height is shown beside every date. The UI never converts blocks to time." Why: I1 RULED. (A time-axis wait with no block count keeps its "N days" text, SP-2.)
- **E11 (save-load spec, design/SPEC_gui_save_load_v0.md kinds table, SL-3 "Body").** Add the saved-PSBT note record of SP-12: kind 0x000B, which joins the kinds a save replaces, home tier 2, its bytes in SP-12's order; the 131,072-byte budget for all note records of the file, across its items; and that a save that would pass the budget keeps the PSBT file and drops the note (T-PN-07). Owner: the screens-plan build. Why: STOP-1 (a), P2.
- **E12 (§12.2 "Plain words", the When list, design/SPEC_ui_refugium_wallet.md@9eb7c616:L6108).** The item for `each UTXO's confirmation + N blocks` reads: "`each UTXO's confirmation + N blocks`, "<W> after each deposit", <W> being `wait_text(N)` (E10's form, "52,560 blocks (328 to 402 days)"); the lock is read with N as SP-2 reads it ("1 block" for one; mr's range after the word, from the SP-23 pin, is not read)"; the seconds item keeps its text. Owner: the screens-plan build. Why: I1 RULED and SP-8 item 1 put block waits in the I1 form, and SP-23's mr pin prints the range in the label, which the frozen pattern would leave unread.

## SP-18 Decided by the author (technical mapping, each with its reason)

1. GUI lead -> mr: the deposit epoch is `api::first_receivable_epoch` at `min_lead` 180 (the UI lead, Q-21), and every hand-out passes `guards.min_lead` 180 (Q-37). So mr's deadline guard and the GUI's "inside the lead" test agree (pass 2 architect 1; recon pitfall: `address` alone checks at 30 days).
2. Open versus inside the lead comes from a second `first_receivable_epoch` call at `min_lead` 0 (o), never from parsing a refusal text (none versus refused is typed, SP-2), and never from the GUI's own height arithmetic (mr's `try_first_receivable_epoch`, mr:crates/mr-codec/src/eval.rs@3815bb4e:L963-968).
3. `--accept-deadline` is the library's `guards.accept_deadline` (Q-36); it is set only on the refresh hand-out of an open or inside-the-lead epoch, after the acknowledgement, at Continue, and on Send's change fallback hand-out (SP-10), after its acknowledgement, at Build, each for that one call. Nothing is stored (the flag is per run).
4. Lengths of waits use the built `wait_text`, which returns mr's `hot::blocks_wait_text` (the block count and a day range at 9 and 11 minutes a block, I1 ruled 2026-11-18): "52,560 blocks (328 to 402 days)" (Q-22, Q-38). UI §5.4 (E10) forbids the UI's own block-to-time conversion; the boards' "12 months" was example data.
5. Dates use the built `when()` (Q-23): "block H, estimated between A and B".
6. Send's change, the refresh target and the move target are each Receive's steps 1 to 4 on the target wallet's descriptor, so Core's address check (Addresses disagree) guards every output this spec adds.
7. Recheck balance on a wallet screen that shows an address also re-runs the Receive read (SP-7), so the Shown-until text (T-RB-06) is true where it is shown.
8. The section button is "Show the next address" (pass 1 Q2 (b)'s label): the address is the next unused one, not always a new one.
9. One-refuge Refugiums skip the picker (minimize-user-work).
10. Move forward's target for e > d(k) is e + 1, so a move never goes to an earlier date (pass 2 Q5's rule, extended from e = d to e > d).
11. Route names (code, not holder-visible): `Route::Dashboard` replaces `Route::Balance`; `Route::Wallet` is new; `Route::RoundReceive` is removed (Receive here lives on the wallet screen); `Route::RoundSend` stays; `Route::Action` is new for Refresh the wait and Move forward.
12. The typed match uses Unicode lower case and splits white space as Rust's `split_whitespace` does.
13. **P1, time-axis waits** (architect ruling 11-18 under Brian's overnight grant): an `older()` in 512-second units or a time-lock delay has no block count, so it keeps today's "N days" text; inventing a block count is the conversion UI §5.4 forbids. Every Refugium preset is height-axis; this reaches only Build-my-own cards.
14. **P2, a full note list** (architect ruling 11-18 under Brian's overnight grant): all note records of a file stay within 131,072 bytes; a save whose note would pass it still saves the PSBT file, keeps no note and shows T-PN-07. Rejected: dropping the oldest notes (a dropped note is the only reminder that coins are committed to an unsent PSBT), no budget (notes would then block saving the Refugium item), a per-note cap alone (does not bound the list).
15. **P3, where "not part of the plates" shows** (architect ruling 11-18 under Brian's overnight grant): T-PN-06 once under the notes, whenever one or more notes show. Rejected: repeating it in every note body, or once in the save line (missed on later visits).
16. **P4, no epoch at or after the From wallet's is handed out** (architect ruling 11-18 under Brian's overnight grant): the change goes back to the From wallet with `accept_deadline` after an acknowledgement (SP-10). Narrowed by the STOP-3 ruling to the case where d(k) has no value: a refusal of epoch c is not a fallback, as the GUI reads mr's refusals only as text and `accept_deadline` does not lift the horizon guard (mr:crates/mr-codec/src/handout.rs@3815bb4e:L185-186). Rejected: stopping Build with a line naming "Send everything from this wallet"; sending the change to the card's last epoch (farther date, and a closed epoch outside Brian's rule).
17. **P5, the way to "Finding your way"** (architect ruling 11-18 under Brian's overnight grant): the "How Refugium works" page, until the tour is built, carries T-NV-01 for the tour and the entry "Finding your way" (with "Recovery manual" and "Glossary", STOP-5 ruling). Rejected: opening "Finding your way" directly from the button; leaving it unbuilt.

## SP-19 Tests that change (with their new expected values)

Each listed test is rewritten in the RED commit of the phase that changes its behaviour; none is deleted.

| file:line @9eb7c616 | today | becomes |
|---|---|---|
| crates/refugium-view/tests/balance_support/mod.rs:29 | PRESS_REFRESH = Q-05 | T-RB-03 |
| crates/refugium-view/tests/balance_support/mod.rs:33-35 | NO_UNUSED, NO_MEMBER = Q-16, Q-18 | T-RH-04, T-RH-06 with <W> the fixture's wallet, for example "Owner and heir or emergency key, Origin" |
| crates/refugium-view/tests/balance_support/mod.rs:46 | Q-06 form | T-RB-04 form |
| crates/refugium-view/tests/balance_support/mod.rs:51 | Q-08 form | T-RB-02 form |
| crates/refugium-view/tests/balance_support/mod.rs:64 | Q-17 form | T-RH-05 form |
| crates/refugium-view/tests/balance.rs:319, :973 | "… Press Refresh when it has caught up." | T-RB-05 |
| crates/mr-gui/tests/round_screens.rs:4686, :4702, :4716, :4753 | Q-06, Syncing, Q-05, Syncing texts | T-RB-04, T-RB-05, T-RB-03, T-RB-05 |
| crates/mr-gui/tests/round_screens.rs (17 `Route::Balance`, 9 `Route::RoundReceive`) | Balance and RoundReceive routes | `Route::Dashboard`; a Receive read is reached through the wallet screen's T-RH-02 |
| crates/refugium-view/tests/shell_model.rs (`Route::Balance`, `Route::RoundReceive`) | those routes | `Route::Dashboard`, `Route::Wallet` |
| crates/refugium-view/tests/send.rs:361-362 | Q-19 | T-SD-06 |
| crates/refugium-view/tests/send_support/mod.rs:42 | Q-25 | T-SD-07 |
| crates/refugium-view/tests/send_support/mod.rs:45 | Q-26's sentence | T-SD-08 |
| crates/mr-gui/tests/balance_behaviour.rs:239; restore_behaviour.rs:356, :633, :664; round_screens.rs:490, :1292, :4853; monkey.rs:1171; send_behaviour.rs:258, :376, :487 | press or find step 6's "Continue" | "Open your Refugium" |
| crates/mr-gui/tests/restore_behaviour.rs:666; round_screens.rs:491 | `Route::Balance` after step 6 | `Route::Dashboard` |
| crates/refugium-view/tests/send.rs, regtest_send.rs (every change-address row) | change request `epoch` 0 | `epoch` max(e, d(k)) of the fixture, e the From wallet's epoch: unchanged values where both are 0; a fake `first_receivable_epoch` answers `Ok` with epoch d |
| crates/refugium-view/tests/dashboard_format.rs:116 (`relative_waits_are_the_librarys_after_n_days_family`, which holds Q-22) | `assert_eq!(wait_text(52_560), "328 days");` | `assert_eq!(wait_text(52_560), "52,560 blocks (328 to 402 days)");` and every other wait asserted there in the I1 form (65,535, 160, 144 blocks) |
| crates/refugium-view/tests/dashboard_format.rs:226 `paths_are_listed_in_words_with_their_own_opening`; dashboard_model.rs:105 `mainnet_shows_balances_ceiling_and_several_setups`, :71 `signet_banner_is_the_specs_d2_example`; create_menu.rs:1031 `s4_editor_field_refusals`, :1281 `s4_path_summaries`, :3925 `s4_what_mint_makes`; create_round.rs:3015 `step1_details_lines`, :2890 `step1_preset_cards`, :1050 `step2_seat_names_and_spends`, :3818 `minted_who_can_spend_rule`; wizard_texts.rs:95 `mrs_preset_notes_and_alternative_are_verbatim`; balance_title.rs:67 `shape_words_table`; balance_plain.rs:20 `w3e_forms` (lines 28-29, 32-33, 43: "about 27 days", "6 blocks", "144 blocks" become "4,320 blocks (27 to 33 days)", "6 blocks (54 to 66 minutes)", "144 blocks (21 to 27 hours)", each followed by " after each deposit"; its seconds rows stay) (14 tests, all under crates/refugium-view/tests/) | a wait as "<N> days" (or mr's preset text with it) | the I1 form of SP-18 item 4 (mr's `hot::blocks_wait_text`); the wizard_texts test follows the verbatim text of the mr build that carries the function |
| crates/refugium-node/tests/replies.rs:563-564 `reply_r14_tip_check`; crates/refugium-view/tests/restore_run.rs:1302-1303 `run_e34_r14_tip_check` | `(JobKind::BalanceRead, "Refresh")`, `(JobKind::ReceiveRead, "Refresh")` | the starting button of SP-7: "Recheck balance" for a Balance read and a Recheck-started Receive read, "Show the next address" for a T-RH-02 Receive read; a Build row each for "Build PSBT" and "Continue" |
| crates/mr-gui/tests/round_screens.rs:6060, :6110, :6131 (`walk1_n2_not_reachable_text_once_on_the_page`) | find and press the "Refresh" button | "Recheck balance" |
| crates/mr-gui/tests/dashboard_behaviour.rs:114 `selecting_a_column_shows_its_paths`, :219 `receive_renders_every_state`; create_round_behaviour.rs:2327 `create_step1_details_on_screen`; screenshots.rs:128 `screens_match_their_goldens_at_scale_1`, :133 `_at_scale_1_5`, :138 `_at_scale_2` (6 tests) | a wait as "<N> days" on screen | the I1 form; the goldens are regenerated |

## SP-20 TRACE rows (new tests; the test function carries the row name)

| name | rule | expected |
|---|---|---|
| scp_deposit_epoch_at_lead_180 | SP-2, SP-18 item 1 | the FirstReceivableEpochRequest the model sends has `min_lead` 180 and refuge k's shape; a fake answering 2 gives d = 2 |
| scp_epoch_kinds_from_o_and_d | SP-2 | fakes o = 1, d = 2: epoch 0 open, 1 inside the lead, 2 takes deposits, 3 later |
| scp_receive_hands_out_deposit_epoch | SP-9 | on wallet (0, 2) with d = 2, T-RH-02 sends AddressRequest epoch 2, slot 0, change false, guards.min_lead 180, guards.accept_deadline false |
| scp_receive_off_outside_deposit_epoch | SP-8 | on wallet (0, 1) with d = 2, Receive is off with T-WS-16 "…takes deposits in Epoch II now, not here." and T-WS-17 "Open Epoch II" opens wallet (0, 2) |
| scp_send_change_in_deposit_epoch | SP-10 (SEND CHANGE RULED) | Build from wallet (0, 0) with d = 2: the change AddressRequest has epoch 2, change true, guards.min_lead 180 (fails on 331d9c50: epoch 0, Q-20); from wallet (0, 1) with d = 2: epoch 2; from wallet (0, 4) with d = 2: epoch 4; from wallet (0, 2) with d = 2: epoch 2 |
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
| scp_saved_note_record | SP-12 | a saved note written with Save and the file reopened shows the same note (action, amount, target, inputs, saved at); its record has home tier 2 and the fields of SP-12 in that order; a record of an unknown kind beside it is kept byte for byte; the record's kind is 0x000B; a note dismissed before a Save has no record after the Save and a reopen |
| scp_saved_note_not_on_plates | SP-12 (P3) | with no note on a wallet screen T-PN-06 is not shown; with one or more it shows once, under the notes, with exactly the text of T-PN-06 |
| scp_saved_note_budget | SP-12 (P2) | a second item of the same file holding 100,000 bytes of note records leaves 31,072 bytes for the open Refugium's notes; a save whose note would take the file's note records past 131,072 bytes: the PSBT file is saved, no note record is added, T-PN-07 shows on the line under "Saved to <path>.", and no note for that PSBT shows on the wallet screen; notes not yet written count toward the budget; a note that brings the total to exactly 131,072 bytes is kept; Dismiss frees the note's bytes |
| scp_unbuilt_target_page | SP-3, SP-6, SP-13 (STOP-2 (a), STOP-5 ruling) | the rail's Signers opens a page with no crumb whose texts are exactly T-NV-01 and T-NV-02; Plates adds only a "Recovery manual" button at the top; Settings adds only the rows "Recovery manual" and "Glossary"; the dashboard's "How Refugium works" adds only the entries "Finding your way" (which opens the T-FW page), "Recovery manual" and "Glossary", in that order; each "Recovery manual" and "Glossary" opens a page with exactly T-NV-01 and T-NV-02, whose Close and Esc return to the page it was opened from; Close and Esc return to the dashboard from a rail page and from "How Refugium works", and from the T-FW page to the "How Refugium works" page |
| scp_send_change_fallback | SP-10 (P4 (a), STOP-3 ruling) | fake first_receivable_epoch: `Ok` with no epoch at min_lead 180 (d none), o = 1 at min_lead 0. From wallet (0, 0): the first Build sends no AddressRequest, stops, and shows T-SD-09, T-SD-10, T-SD-11, T-SD-13, T-AC-22, an empty field, T-AC-23 and T-SD-14 with Build off; the sentence typed turns Build on; the next Build's change AddressRequest has epoch 0, change true, guards.min_lead 180, guards.accept_deadline true. From wallet (0, 1): T-SD-12, the tick box T-AC-28 unticked and T-SD-15; ticked, the change request has epoch 1 and accept_deadline true. A refusing o call gives the open block. With the everything choice: no block and no change request. Changing Amount keeps the acknowledgement; Back and reopening Send drops it |
| scp_send_change_refusal_is_not_fallback | SP-10 (STOP-3 ruling) | fake d = 2 and a refusal of the epoch-2 change AddressRequest: Build stops with mr's refusal text, shows no T-SD-09 block, and sends no second AddressRequest |
| scp_send_change_d_refused | SP-2, SP-10 (I-1) | fake first_receivable_epoch at min_lead 180 answers `Err` (code 1, a TipLeadOverflow text): Build with the everything choice off stops with that text, sends no AddressRequest and shows no T-SD-09 block; with the everything choice on, Build sends no change request and builds |
| scp_no_deposit_epoch_kinds | SP-2 (I-2) | fakes d none (`Ok` with no epoch), o = 1: wallet (0, 0) shows T-WS-04 and T-WS-05 without its last sentence; wallet (0, 1) shows T-WS-06 without its last sentence; on both, Receive and Move forward are off with T-SD-10; Refresh of (0, 0) shows T-AC-17, T-AC-18 and the field, and neither T-AC-19 nor T-AC-20; with one refuge, the header's Receive opens the picker with one greyed row reading T-SD-10 |
| scp_deposit_epoch_refused_kinds | SP-2 (I-2) | fake d refused (`Err`): wallet (0, 1) shows no T-WS-04, T-WS-05 or T-WS-06; Receive, Refresh the wait and Move forward are off, each with T-WS-19; mr's panel with the fake's failure text shows once, under the actions card's buttons |
| scp_epoch_reads_in_read_job | SP-7 (I-3) | two refuges: the read job's calls end with four FirstReceivableEpochRequests, refuge 0 at min_lead 180 then 0, then refuge 1 at 180 then 0, each with the read's getblockchaininfo blocks and mediantime; the read shows amounts only after them; a refusing fake leaves the read's amounts shown |
| scp_continue_rereads_kind | SP-11 (I-3) | refresh of wallet (0, 1) with o = 1, d = 2 at step 1 and o = 2 at Continue's calls: no AddressRequest is sent, the typed-sentence block (open) shows, unfilled, and T-AC-33 shows under the buttons |
| scp_wait_is_shortest_part | SP-2 (I-6) | a receive label with a 144-block and a 288-block relative part: <WAIT> is `wait_text(144)`; a confirmed coin with c = 10 at blocks 1,000 shows T-WS-13 with `when(1,135)` |
| scp_seconds_wait_has_no_open_height | SP-2 (I-6) | a label whose only relative lock is 172,800 seconds: <WAIT> is the built seconds text; a confirmed deposit row reads <AMOUNT> alone; no T-WS-07 or T-WS-08; T-WS-11 shows. A label with a 144-block and a 172,800-second part: <WAIT> is `wait_text(144)`, " or ", the seconds text, in label order, and no T-WS-07 |
| scp_label_parts_split_date | SP-2 (architect lock-kind sweep Q4) | label `@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2033-05-18`: a wait wallet with the calendar date 2033-05-18 (picker T-RC-08, wait card T-WS-07 then T-WS-24); label `@0, @1 each UTXO's confirmation + 52,560 blocks; 1 of @0, @1 each UTXO's confirmation + 52,560 blocks and from 2033-05-18; @0, @1 from 2033-05-18`: the calendar date 2033-05-18 from its third part and no floor, as its first part has no `from` lock |
| scp_label_parts_floor | SP-2 (architect lock-kind sweep truth QT) | label `@0 any time; @1 from 2033-05-18 and each UTXO's confirmation + 52,560 blocks` (probe B2) at o(k) at most e: a calendar floor 2033-05-18; subtitle T-WS-31, picker T-RC-11, deposits lead T-WS-33, card T-WS-32, rows <AMOUNT> alone, no due note, no open note, no refresh block, change fallback body T-SD-20 with Build on and no sentence; at o(k) above e: the card T-WS-07 at the coin's h + 52,560; label `@0 any time; @1 each UTXO's confirmation + 52,560 blocks and from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)`: a coin confirmed at block 1,000,000 has open height 1,260,000, not 1,052,560, deposits lead T-WS-34 |
| scp_coin_opening_oldest | SP-2 A coin's opening (Brian 2026-11-19) | label `@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)`, tip 1,250,000, coins confirmed at 1,200,000 and 1,240,000: T-WS-07 names block 1,252,560 (the oldest coin's wait first); coin rows 1,252,560 and 1,260,000; picker T-RC-12 at block 1,260,000 (a deposit in the next block, 1,250,001 + 52,560 is later); refresh of the oldest coin confirmed at 1,250,010: T-WS-07 names block 1,260,000 at the next read |
| scp_coin_opening_no_confirmed | SP-2 A coin's opening (Brian 2026-11-19) | same label, tip 1,000,000: no counted output: T-WS-10 and the lead T-WS-34 at block 1,052,561; one unconfirmed output: T-WS-07 at block 1,052,561 and its row T-WS-14 |
| scp_label_parts_both_dates | SP-2 (architect lock-kind sweep Q6) | label `@0 any time; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); @1 from 2033-05-18`: both dates, H 1,260,000 and <DATE> 2033-05-18; picker T-RC-09, date card T-WS-30; at o(k) above e: T-WS-28, T-SD-18, T-AC-39; inside the lead: T-WS-29, T-SD-19, T-AC-40, T-AC-41, T-AC-42 |
| scp_action_psbt_call | SP-11 (I-8) | refresh of wallet (0, 2) holding confirmed outputs A, B, an unconfirmed C and a variant (2, 1) output V: the `walletcreatefundedpsbt` call has inputs exactly {A, B}, outputs `[{<target>: A+B}]`, options `add_inputs` false and `subtractFeeFromOutputs` [0] and no `changeAddress`; no `getaddressinfo` call follows; step 1 shows T-AC-09 with C's amount; Move forward of the same wallet gives the same call with wallet (0, 3)'s address |
| scp_r14_names_pressed_button | SP-7 (I-9) | a Syncing reply to Continue of a refresh: "... Press Continue when it has caught up."; to T-RH-02's Receive read: "... Press Show the next address when it has caught up."; to the Receive read a Recheck balance press started: "... Press Recheck balance when it has caught up." |
| scp_texts_q18 | SP-10 | SAME_COINS_TEXT = T-SD-07; COINS_GONE_TEXT = T-SD-08; neither contains "may" |

## SP-21 STOPs (questions for Brian; nothing marked with them is built until answered)

### STOP-1 Where the saved-PSBT note is kept between sessions
Pass 1 Q9 (c) says "local settings". UI §10.3 says everything the app stores is in the holder's encrypted save files. A note holds the PSBT's inputs and amount, which identify the holder's coins.
- (a) In this Refugium's save item (encrypted), written at the holder's next Save; it survives a restart only after a Save.
- (b) In a plain file in the app's config folder, beside the scan record, written at once; anyone with the computer can read which coins it names.
- (c) This session only (pass 1 Q9 (b)).
- Recommendation (a): it keeps §10.3's rule and needs no new file; Save is already the holder's way to keep work.
- **Ruled (a), Brian 2026-11-18 (AskUserQuestion), with his typed addition:** "tell user that these notes are not part of the backup plate system. Also, we will have to think carefully about how to incorporate an ever-growing list of notes in our fixed size save files." The first is T-PN-06; the second is the budget of SP-12 (P2, P3).

### STOP-2 Controls whose targets are not built
The rail's Plates, Signers and Settings screens, the Recovery manual, the glossary, and the "How Refugium works" tour (and so the way to "Finding your way") have no built content and no content spec.
- (a) Build this spec's controls now; each opens a page that says only "Not in this version yet." with "Close".
- (b) Hide each control until its target is built; the rail shows Dashboard and Node only until then.
- (c) Build this spec only after those content specs exist.
- Recommendation (a): the shell and its five places match the rulings now, and the holder sees plainly what is missing.
- **Ruled (a), Brian 2026-11-18 (AskUserQuestion):** SP-13's unbuilt targets; the texts are T-NV-01 and T-NV-02.

### STOP-3 Send's change fallback: the acknowledgement's texts and its place
SP-10's change fallback (P4 (a), ruled) names the heading T-SD-09 and says the acknowledgement is the typed sentence when the From wallet's epoch e is open to the heir, and a tick box naming the date when e is inside the lead. The architect's report gives no other text and no place, and SP-11's acknowledgement texts speak of "this refresh". Open, with no recommendation of this spec:
- the body text under T-SD-09, the field label and the sentence for the typed case, the tick box's label, and the text beside Build while it is off (SP-11's T-AC-17 to T-AC-29 are written for a refresh, so none can be reused word for word);
- where on the Send screen the block appears (before Build, or after Build reports that no later epoch takes deposits);
- what Build does when e is neither open nor inside the lead (for example the case where mr refuses e as beyond the heir's default scan), or when o and d cannot be read.
- **Ruled, architect 11-18 under Brian's overnight grant (FYI Brian):** the fallback applies only when d(k) has no value; the block shows between Fee rate and Build after the first Build finds it, with T-SD-09 to T-SD-15, T-AC-22 to T-AC-24 and T-AC-28 (SP-10). "Neither open nor inside the lead" cannot arise once d(k) has no value (every epoch is then below o, or at or after it and within the lead); an o that cannot be read counts as open. A refusal of epoch c (beyond the heir's default scan included) stops Build with mr's refusal, as P4 (a)'s accept_deadline cannot lift it and the GUI cannot tell that refusal apart without reading mr's text.

### STOP-4 Where T-PN-07 shows, and whether a note that was not kept shows this session
P2 (a) says the save line says T-PN-07 and the note is not kept. Open: (a) T-PN-07 replaces the built "Saved to <path>." line (the holder then loses the path), or (b) T-PN-07 shows as a second line under "Saved to <path>."; and (a) the unkept note shows on the wallet screen for the session and is lost at the next save, or (b) it never shows.
- **Ruled (b) under "Saved to <path>.", and the note never shows, architect 11-18 under Brian's overnight grant (FYI Brian):** the path stays shown, T-PN-07 loses its "Saved. " and stands on the line under it; a note shown but not kept would make T-PN-06's "They are kept in your save file" false.

### STOP-5 Entry points for the Recovery manual and the glossary while their host screens are unbuilt
Brian (pass 1 Q12) ruled the Recovery manual is reached from the Plates header, a Settings row and "How Refugium works", and the glossary from a Settings row and "How Refugium works". Under STOP-2 (a) and P5 (a), Plates and Settings are bare T-NV-01 pages and "How Refugium works" carries only the "Finding your way" entry, so in this build none of those controls exists, and T-FW-04, T-FW-07 and T-FW-11 name them. Open: (a) each of those three pages also carries a "Recovery manual" and a "Glossary" button, each opening a T-NV-01 page; (b) none is built until its host is, and T-FW-04, T-FW-07 and T-FW-11 lose the sentences that name them until then.
- **Ruled (a), architect 11-18 under Brian's overnight grant (FYI Brian):** Plates carries a "Recovery manual" button at the top; Settings the rows "Recovery manual" and "Glossary"; "How Refugium works" the entries "Finding your way", "Recovery manual", "Glossary", in that order; each of the four new controls opens the T-NV-01 page (SP-13). It follows STOP-2 (a) (build the controls, each opening T-NV-01) and keeps T-FW-04, T-FW-07 and T-FW-11 as written.

## SP-22 Not in this spec, and follow-ups owed

- Grid body (cells, rings, tags, hover card, order menu, banner, key, footer): a grid spec (owner: screens-plan, next spec), from board D1 and the grid rulings.
- Variant stack, variant screens and "Move them into this wallet" (with pass 1 Q8's registration line): a variants spec. Until then the move-in button is not shown.
- Plates, Signers and Settings contents (UI §7 D-4, D-5; pass 1 Q13, Q14): their own specs.
- Create steps 6-9, with Create's finish (SP-4 item 3).
- Wallet screen visuals (ring geometry, deposit lanes, Activity and its Opens column, pass 2 Q11): the wallet visual spec.
- Follow-up `screens-deposit-epoch-choice` (pass 1 Q19, owner: mr-gui test of the built screens): test mr's deposit-epoch choice once the binary is built.
- Follow-up `screens-coin-selection` (pass 2 architect 7): whether Send should spend the oldest coins first.
- Follow-up `screens-save-note-kind`: the save-load spec's kinds table gains kind 0x000B, the saved-PSBT note record (E11); owner: the screens-plan build.

## SP-23 Build impact

- **mr, a separate full-track change** (architect ruling 11-18, Q1): the printed wait format of SP-18 item 4 and E10 is one mr-codec function, `hot::blocks_wait_text(blocks)`, used by mr and by Refugium Wallet. Its printed form: `<N> blocks (<A> to <B> <unit>)`, N with comma separators ("1 block" for 1); A is N times 540 seconds rounded down, B is N times 660 seconds rounded up; the unit is days when A is at least one day, else hours when A is at least one hour, else minutes, both bounds in that unit, always plural. A is below B for every N of 1 or more. Examples the architect ran: 1 gives "1 block (9 to 11 minutes)"; 7 gives "7 blocks (1 to 2 hours)"; 160 gives "160 blocks (1 to 2 days)"; 52,560 gives "52,560 blocks (328 to 402 days)"; 65,535 gives "65,535 blocks (409 to 501 days)". A lead typed in days (`--lead 180d`) is not a block wait and keeps its days text; dates keep their "estimated between" form. This spec does not specify mr's internals beyond that printed form. **The same mr change** makes `api::first_receivable_epoch`'s no-epoch case an answer, not a refusal (architect r1 I-1, 11-18 under Brian's overnight grant): its body returns `Result<Option<u64>, Failure>` without the `.ok_or(Error::NoReceivableEpoch)` (mr:crates/mr-codec/src/app/address.rs@3815bb4e:L318-320), so the call gives `Ok` (exit 0) with `None` when no epoch is receivable and `Err` only on a refusal; mr's API spec §3.10 and its row `api_first_epoch_none` change with it (the architect ran it: RED 15/16 at `3815bb4e`, GREEN 16/16 and all 1,254 `codec_tests` with the change). No mr command prints this call, so no CLI text or toolkit manual line changes for it.
- **Why a separate change:** 55 of mr's 5,030 tests change (including both corpus gates, so vectors are regenerated), the mr spec names the "after N days" family in 27 places (E33's paragraph is replaced by an E-entry), and the toolkit manual (mnemonic-toolkit docs/manual/src/40-cli-reference/) changes in lockstep. Order: mr spec change, then mr build with the manual, then the rw pin bump inside the screens-plan build. The list of the 55 tests is in the architect's report (agent-reports/architect-screens-plan-rulings.md, Q1).
- **rw build dependency:** the screens-plan build cannot reach its RED rows for SP-18 item 4 until rw's pin carries `hot::blocks_wait_text`. rw sites that change: `dashboard/format.rs` `wait_text` (returns the block-wait form), `balance/title.rs` (routes block locks through it instead of `days_text`) and `balance/plain.rs` `after_deposit` (Q-40: a block lock's words become `wait_text(n)` and " after each deposit"; seconds locks keep `days_text`). The 20 rw tests that change with it are in SP-19.
