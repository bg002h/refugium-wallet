# SPEC: the wallet screen's variant notice and "Move them into this wallet" (canvas S-8; class B, funds path)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-22. Coordinator brief `briefs/spec-variants-move-in.md`.

## VM-0 Status, base, scope and sources

- Status: DRAFT r0, for Opus review. One STOP (VM-17, STOP-VM-1) is a funds question no ruling settles; the rows it
  governs are marked "STOP-VM-1" and are not built until Brian answers. Every other point is decided here; texts the
  boards do not give are marked PROPOSED in VM-11 and go to `design/WORDING_REVIEW.md` with the build.
- Base: refugium-wallet `df590a4a` (origin/main). Every rw cite is `path@df590a4a:Lnnn[-mmm]`. mr cites are
  `mr:path@<sha>:Lnnn`: the design spec at mnemonic-refugium `6e2072e72` (origin/master), the codec at the pinned
  rev `7fc61f6a` (rw `Cargo.lock@df590a4a:L2981`).
- Boards (the boards win over every spec, Brian 2026-11-22, `C:memory/canvas-rulings-2026-11-22.md` item 2):
  - D3 frame 1, the notice under the header: image `/scratch/cache/cmp1122/page/img/T__D3-wait-wallet-part00.jpg`,
    text `/scratch/cache/rcv-logs/boardtext/D3-wait-wallet.txt:L14-20`.
  - D5 frame 3, the move confirm: image `/scratch/cache/cmp1122/page/img/T__D5-confirm-step1-part02.jpg`, text
    `/scratch/cache/rcv-logs/boardtext/D5-confirm-step1.txt:L85-127`.
  - VariantHiddenRuled frames 2 and 3: images `/scratch/cache/cmp1122/page/img/T__VariantHiddenRuled-part01.jpg`,
    `-part02.jpg`, text `/scratch/cache/rcv-logs/boardtext/VariantHiddenRuled.txt:L75-163`. Where its words differ
    from D3 f1 or D5 f3, D3 and D5 hold (VM-12 item 1).
  - VariantsRuledV3 (variant names, ruling 3): `/scratch/cache/rcv-logs/boardtext/VariantsRuledV3.txt:L158`.
- In scope: the header's epoch line, the variant notice and its button on the wallet screen (SP-8), the move-in
  confirm (step 1 "What changes", step 2 "Save for signing", reusing SP-11 and the built confirm picture of rw#167),
  its Build job, its saved-PSBT note (SP-12), every refusal, what the grid shows after, funds safety, the SP-22 erratum.
- Not in scope: the variant stack, variant screens and variant lists (a future version, GR-26); the grid's variant
  marks and banners (SPEC_grid, built); any change to mr.

## VM-1 Rulings applied

| ruling | where | applied in |
|---|---|---|
| Brian 2026-11-21 recon Q4: "the canvas note holds over SP-22: the variant notice + 'Move them into this wallet' + its confirm are v1, wording final (funds path: needs a spec, class B)" (`C:memory/v1-scope-screens-1121.md:15`) | the whole spec | VM-3 to VM-9 |
| BD-WI3 (Brian 2026-11-18): the button reads "Move them into this wallet" (`C:status/design-pre-brainstorm-visual.md:236`) | T-VM-06 | VM-5 |
| Hidden-variants v1 (Brian 2026-11-18) and VARIANT MARKS v1 (2026-11-19): variant coins are counted, the share is named on the Main wallet screen, one move-in action; no variant screen (`C:status/design-pre-brainstorm-visual.md:235`, `:250`) | VM-4, VM-5 | VM-4, VM-5 |
| Backlog 2 Q2: one action through the usual confirm step (D5 f3 note, `D5-confirm-step1.txt:L126`) | VM-6, VM-8 | VM-6 |
| Pass 1 Q8 (b): the registration line is definite: "Your signer needs Variant 1's policy registered before it signs this." (`D5-confirm-step1.txt:L126`) | T-VM-20 | VM-6 |
| GRID WALK Q7: step 1 "What changes", step 2 saves an unsigned PSBT; no in-app signing or broadcast | VM-6, VM-8 | VM-8 |
| GRID WALK Q3: after the action the holder returns to the same wallet screen; the crumb gains the action's part | VM-6, VM-8 | VM-6 |
| Ruling 3 (VariantsRuledV3 L158): names "Variant 1, 26,280-block wait (164 to 201 days)", "Variant 15, no wait"; no mr slot number beyond the variant's own number | T-VM-01, T-VM-02 | VM-2 |
| 11-21 confirm fee: step 1 shows a labelled estimate, exact at step 2 | VM-6 Details | VM-6 |
| Q11 (Brian 2026-11-22): adopt "Nothing moves until the signed transaction is sent and confirms." | T-VM-22 | VM-6 |
| Lesson (11-19): say "this version does not show variants", never "hidden" | every T-VM text | VM-11 |

## VM-2 Terms

- **Wallet (k, e)**, **d(k)**, **o(k)**, **the lead**, **a read with amounts**, **counted output**: as SP-2
  (`design/SPEC_screens_plan.md@df590a4a:L61-84`).
- **Variant (k, e, s)**, s >= 1: mr member (e, s) of shape k (`mr:design/SPEC_refugium_mr1.md@6e2072e72:L13461-13489`,
  "Member (e, s) ... slot s"; the built `classic` preset's rows are at `:L14399-14412`). Its **receive descriptor**
  is the kept export's `WatchDescriptor` whose label begins `member (e, s) ` and whose last `; ` part is
  `shape k (id ...)`; its **change descriptor** is the export's descriptor right after it (the built change rule,
  SP-10, PMD-7b). Its **counted outputs** are the read's `listunspent` entries whose `parent_descs` contain one of
  those two descriptors (the built split, `crates/refugium-view/src/balance/read.rs@df590a4a:L157-194`). Both
  descriptors are in the node wallet already: Restore's watch step (and Create's finish, which runs it,
  `design/SPEC_create_6_9.md@df590a4a:L421`) imports every descriptor `api::export` lists, every slot of every
  exported epoch (`mr:design/SPEC_mr_codec_api.md@6e2072e72:L43`), and an output is counted only through them.
- **A variant with coins**: a variant (k, e, s) with counted outputs (confirmed or not) summing above 0 in the latest
  read with amounts. The same test as Send's stays line T-SD-05 (`crates/refugium-view/src/send/mod.rs@df590a4a:L707-740`).
- **V's reading**, **M's reading**: `read_label` (`crates/refugium-view/src/wallet/label.rs@df590a4a:L248`) of the
  variant's receive label and of wallet (k, e)'s receive label. `Nv` and `Nm` are their `wait_blocks`.
- **V's opening** `hv`: `wallet_open_height(V's reading, blocks, c)` (`label.rs@df590a4a:L367-383`), c the
  confirmations of the variant's oldest confirmed counted output; none when the variant has no confirmed counted
  output or the function answers none. **M's first opening** `hm`: the same for wallet (k, e)'s confirmed counted
  outputs; none when it has none.
- **No-wait variant**: every part of V's reading has kind `Open` (`label.rs@df590a4a:L28-37`).
- **Open now**: a no-wait variant, or `hv` at or below `blocks`.
- `<VNAME>` (ruling 3): T-VM-01 when `Nv` is a number; T-VM-02 for a no-wait variant; else T-VM-03.
  `<VSHORT>` is "Variant <s>". `<VWAIT>` and `<MWAIT>` are `wait_text(Nv)` and `wait_text(Nm)`
  (`crates/refugium-view/src/dashboard/format.rs@df590a4a:L129-131`, mr's `blocks_wait_text`,
  `mr:crates/mr-codec/src/hot.rs@7fc61f6a:L671-694`: "26,280 blocks (164 to 201 days)"). T-VM-01's
  `<N>-block wait (<A> to <B> days)` is `<VWAIT>` with its first " blocks (" replaced by "-block wait (" (and
  "1 block (" by "1-block wait (").
- `<VAMT>`: `sbtc` of the variant's counted outputs, confirmed and not (`balance/amount.rs@df590a4a:L38`).
  `<VCONF>`: `sbtc` of its confirmed counted outputs only. `<VUNCONF>`: `sbtc` of its unconfirmed ones.
- `<E>`: `epoch_title(e)` ("Origin", "Epoch I"; `format.rs@df590a4a:L172`). `<EPOCH SUM>`: `sbtc` of the counted
  outputs, confirmed and not, of every member (e, s), s >= 0, of shape k (the grid cell's total).
- `<WHEN h>`: `format::block(h)` followed by ", " and `about_when(h, tip)` when that answers, else `format::block(h)`
  alone (`format.rs@df590a4a:L53`, `:L150`).

## VM-3 The header's epoch line

Beside "This wallet <total>" (the built `WalletScreen.total`, `crates/refugium-view/src/wallet/screen.rs@df590a4a:L81-82`),
when wallet (k, e) has one or more variants with coins, a muted line T-VM-04 (one variant with coins) or T-VM-05 (two
or more). With none, nothing shows and the header is as built. Source: D3 f1 (`D3-wait-wallet.txt:L14`).

## VM-4 The variant notice

**When.** On wallet (k, e)'s screen (SP-8), whatever epoch e's kind (open, inside the lead, takes deposits, later),
one notice per variant with coins, ordered by s, smallest first. A variant with no counted outputs shows nothing.
Nothing else gates the notice: it shows in the latest read with amounts, and with no read with amounts it is not
shown (the panel's text stands, SP-6).

**Where.** Under the header (SP-8 item 1) and above SP-8 item 2's note, the blue note of D3 f1: info blue, solid,
full width of the content column. With two or more variants, the notices stack, 8 px apart.

**Each notice, top to bottom.**
1. Heading T-VM-07.
2. Body, the first case that applies:
   - (a) Open now: T-VM-08 when it is a no-wait variant, else T-VM-09.
   - (b) The variant has no confirmed counted output: T-VM-10.
   - (c) `Nv` and `Nm` are both numbers, `Nv` differs from `Nm`, and `hv` is a number above `blocks`: T-VM-11 (the
     board's text) when wallet (k, e) has no confirmed counted output opening at or before `hv` (`hm` none or above
     `hv`) and wallet (k, e) has one or more counted outputs; T-VM-12 when wallet (k, e) has no counted output;
     T-VM-13 otherwise.
   - (d) Any other variant (the same wait as the Main wallet, a seconds wait, date locks only, a label the rule does
     not read): T-VM-14, then "Show details" (the built fold) holding the variant's receive label.
3. T-VM-15 when the variant has unconfirmed counted outputs and confirmed ones too (case (b) already says so when
   it has no confirmed ones).
4. The button T-VM-06 with its off reason beside it while off (VM-5). The off button is drawn at 0.5 with its
   reason (G3, as SP-8's actions).

## VM-5 The button "Move them into this wallet": on, off, and its reasons

On when every condition holds; otherwise off with the reason of the **first** row that applies:

| order | condition that turns it off | reason beside it |
|---|---|---|
| 1 | no read with amounts | the panel's text (as Send, SP-8) |
| 2 | a job runs (G3, walk-1118 Q5) | the running job's line |
| 3 | d(k) refused | T-WS-19 and mr's panel (as SP-8) |
| 4 | STOP-VM-1: d(k) none, or e < d(k) (epoch e is open or inside the lead) | STOP-VM-1 (VM-17); until answered, off with T-VM-16 (open) or T-VM-17 (inside the lead) or T-SD-10 (d(k) none) |
| 5 | the variant has no confirmed counted output | T-VM-18 |
| 6 | the variant's receive descriptor begins `tr(` | the built taproot text (`crates/refugium-view/src/send/texts.rs@df590a4a:L38`) |
| 7 | the variant's receive descriptor does not begin `wsh(`, or V's label has no part ending ` any time` | the built no-any-time text (`send/texts.rs@df590a4a:L41`) |
| 8 | wallet (k, e)'s receive descriptor is not in the kept export (no target) | T-RH-06 (as SP-8's Move forward) |

Pressing it opens the move-in step 1 (VM-6) for that variant. The Main wallet's own conditions (its coins, its
any-time part) do not enter it: the PSBT spends only the variant's outputs.

## VM-6 Step 1, "What changes"

The crumb gains the part T-VM-06 (SP-5; D5 f3 L96). Title T-VM-06. The stepper T-AC-10. Top to bottom:

1. **The lead**: T-VM-19, the first case that applies: (a) wallet (k, e) is a wait wallet (`Nm` a number) with an
   epoch date or a calendar date: T-VM-19a; (b) a wait wallet with neither: T-VM-19b; (c) any other wallet (a date
   wallet): T-VM-19c. When V is open now or the new opening (item 3's After height) is later than `hv`, the lead ends
   with T-VM-19d; when the new opening is at or before `hv`, it ends with T-VM-19e; when either height is unknown it
   ends after the first sentence's date clause with a full stop.
2. **T-VM-15** when the variant has unconfirmed counted outputs.
3. **The picture** (the built confirm picture, `crates/refugium-view/src/action/picture.rs@df590a4a:L261-338`), drawn
   as a third action kind, move-in, with:
   - Before head T-VM-23. Before tile and caption: the built `before_wait` on V's reading with the variant's oldest
     confirmed output (`picture.rs@df590a4a:L169-195`: "Opens in <N blocks (A to B days)>", "Wait nearly over",
     "Open to your heirs now"); for a no-wait variant, the amber calendar page of e with "Open to your heirs now"
     (`OPEN_NOW`); for any other variant with no wait, the built Move's date Before (`picture.rs@df590a4a:L290-301`)
     on V's reading.
   - Into head T-VM-24, refuge line T-VM-25, epoch line `<E>`, amount `amount_pair(<MAIN COUNTED>, <VCONF>)`
     (`picture.rs@df590a4a:L252-258`), `<MAIN COUNTED>` being wallet (k, e)'s counted outputs, confirmed and not.
   - After head T-VM-26. After tile and caption: the built `after_tile` on M's reading for epoch e, as Move forward
     draws its target (`picture.rs@df590a4a:L302-308`, `:L204-250`: "Opens to your heirs at block H, about D: in
     <WAIT>, or on <E>'s date if that comes first"); a date wallet (k, e): the built Move's date After
     (`picture.rs@df590a4a:L309-321`). No time line.
4. **The Fee rate field**: the built field, its refusal and rules (UI §12.3, as SP-11).
5. **Details** (heading "Details"), rows in this order:
   - T-VM-27 | `<VCONF>`.
   - "Network fee, paid from these coins" | the built fee value ("about <FEE>", or "Shown at the next step").
   - T-VM-28 | "<VCONF> minus about <FEE>" (the built form, `picture.rs@df590a4a:L340-358`).
   - For a wait wallet (k, e) with an After height h: T-VM-29 | `format::block(h)` then " · " and `about_when(h)`
     when it answers (the built Move form). For a date wallet (k, e) with an epoch date: "Opens to your heirs" | the
     built Move form. Otherwise no row.
   - T-VM-30 | T-VM-31, only when all hold: no other variant (k, e, s'), s' != s, has coins; the variant has no
     unconfirmed counted output; wallet (k, e) is a wait wallet; the cell's first opening after the move, `f` = the
     smaller of `hm` (when a number) and the After height h, is above `blocks`. `<LEFT>` in T-VM-31 is
     `wait_text(f - blocks)`. Otherwise no row.
6. **T-VM-32**, amber, under Details, when the fee estimate is known and is at or above `<VCONF>`.
7. **The box** headed T-AC-13 "Signing and sending", lines in this order: T-VM-20 (board), T-VM-21 (board),
   T-AC-15 with `<PATHS>` the any-time parts of **V's** label (the built `not_signed` paths), T-VM-22, T-AC-16.
8. **STOP-VM-1 block**: none until STOP-VM-1 is answered (VM-17).
9. "Cancel" and "Continue". Cancel and Esc return to wallet (k, e) and keep nothing.

**Continue** is on when the fee rate is accepted, T-VM-32 does not show, and no job runs; otherwise off with the first
that applies of: the running job's line, T-VM-32's short form T-VM-33, the Fee rate refusal text.

## VM-7 Continue's Build job

One Build job (the built SP-11 Continue job, `crates/refugium-view/src/action/job.rs@df590a4a:L1-4`), its calls in
this order, stopping at the first refusal or error:

1. `getblockchaininfo` (the tip; checks 5 to 7, row R14: a node that is not synced stops here with the built text).
2. d(k) and o(k) again with that tip (SP-7's two calls). When the new values put e below d(k), or make d(k) none or
   refused, Build stops before any hand-out, step 1 is left and wallet (k, e) shows, drawn for the new values, with the
   button off and its VM-5 reason (as SP-11's rule R3).
3. `listunspent` with `minconf` 1 on wallet N. The **move set** is every entry with 1 or more confirmations whose
   `parent_descs` contain the variant's receive or change descriptor, and no other entry. When the move set is empty:
   Build stops before any hand-out and step 1 shows T-VM-34 under the buttons. When its outpoints differ from the
   ones step 1 was drawn for: Build stops before any hand-out, step 1 is drawn again for the new set, and T-AC-33
   shows under the buttons.
4. The target address: Receive's steps 1 to 4 on wallet (k, e)'s receive descriptor (the built hand-out with the
   node-against-mr address cross-check), `api::address` given `epoch` e, `slot` 0, `shape` k, `change` false,
   `guards.min_lead` 180, `guards.accept_deadline` false (STOP-VM-1 may change this for the cases it rules).
5. `walletcreatefundedpsbt` on wallet N: `inputs` exactly the move set, `outputs` `[{<target address>: <sum of the
   move set>}]`, options `add_inputs` false, `subtractFeeFromOutputs` [0], `fee_rate` the typed rate, no
   `changeAddress`, no `changePosition` (the built `fund` with `subtract_fee` true and no change,
   `crates/refugium-view/src/send/build.rs@df590a4a:L504-575`). `getaddressinfo` and its own-address warning are not
   run (the target is this Refugium's, as SP-11).
6. `decodepsbt`, then two checks before step 2 shows: the decoded transaction's inputs are exactly the move set's
   outpoints, and it has exactly one output, paying the target address. When either fails, Build stops, no PSBT is
   kept, and step 1 shows T-VM-35 under the buttons.

A Bitcoin Core refusal of `walletcreatefundedpsbt` (for example a fee above the amount, or an amount left that is too
small to send) is row R9: the built "Bitcoin Core refused: " and Core's message verbatim under the buttons, step 1
kept. Any other call's error is row R10's text. A refusal or error leaves step 1 with its fee rate kept.

## VM-8 Step 2, "Save for signing", and after

As SP-11's step 2 (`design/SPEC_screens_plan.md@df590a4a:L176`): the built Review lines (outputs, fee, inputs, "Not
signed" with V's any-time paths), the one output marked T-AC-30 with `<W>` wallet (k, e)'s name; mr's panel with every
line the hand-out printed; "Save unsigned PSBT…" (the built dialog). After a save: "Saved to <path>.", T-PN-07 when the
note was not kept (SP-12), then the button T-AC-31 ("Back to <E>"). Before a save T-AC-32 and Esc return to step 1 with
the fee rate kept and the PSBT dropped. After a save, T-AC-31 and Esc open wallet (k, e).

**The saved-PSBT note** (SP-12; built with SP-12): kept for the move-in like the other actions, shown on wallet
(k, e)'s screen with heading T-VM-36 and body T-VM-37. Its amount is the PSBT output's amount before the fee is taken,
the move set's sum. Its outpoints are the move set's. Dismiss and its clearing rule are SP-12's.

Nothing is signed, sent or broadcast by Refugium Wallet; signing and sending are the holder's, with their own tools.
No seed phrase, plate or key is asked for or read at any step of the move-in: the variant's descriptors are already in
the node wallet (VM-2), so the line T-VM-20's "Refugium adds it from your seed phrases and Refugium plate" names what
Restore's watch step did (VM-12 item 4).

## VM-9 What the grid and the wallet show after

Nothing here is new behaviour; it is what the built reads give, stated so the tests can pin it.

- After the save and before the transaction is sent: nothing changes. The notice, the header line, the cell's stack
  marks and the counts stay; the saved-PSBT note shows (VM-8). The button stays on, so a second PSBT can be built;
  T-VM-37's last sentence says only one of them can confirm.
- Once the node's wallet holds the sent transaction (unconfirmed), the next read (opening the dashboard or Recheck
  balance; there is no timer, ruling S1): the variant's outputs are spent and no longer counted; the new output is a
  counted unconfirmed output of wallet (k, e). When the variant has no counted outputs left, its notice goes; with no
  variant with coins left, the header line goes and the grid cell loses its stack marks (SPEC_grid GR-17) and follows
  the Main wallet's coins. The cell's total drops by the fee.
- Once it confirms, wallet (k, e)'s new output starts its wait from its confirmation (SP-2's opening rule).
- Unconfirmed variant outputs that were not moved stay counted in the variant; its notice stays with T-VM-15 or
  T-VM-10.

## VM-10 Funds safety: each way coins could go wrong, and the rule that prevents it

| # | hazard | rule that prevents it | rows |
|---|---|---|---|
| F1 | coins sent to an address not this Refugium's | the target is only ever wallet (k, e)'s receive address, handed out by mr with the built node-against-mr address cross-check (Receive steps 1 to 4); no text field takes an address | vm_build_call_exact, vm_regtest_move_in |
| F2 | coins sent to another refuge's or another epoch's wallet | the target is found by `wallet_descriptor(descs, k, e)` (`label.rs@df590a4a:L138`) for the same k and e as the notice's variant; `api::address` gets that epoch, slot 0, shape k | vm_build_call_exact |
| F3 | the Main wallet's or another variant's coins swept along | the move set is only the outputs whose `parent_descs` contain the variant's two descriptors; `add_inputs` false; the decoded PSBT's inputs are checked against the move set | vm_build_call_exact, vm_build_decoded_mismatch_stops |
| F4 | a change output to a wrong or unwatched address | there is no change: one output, `subtractFeeFromOutputs` [0], no `changeAddress`; the decoded PSBT must have one output | vm_build_call_exact, vm_build_decoded_mismatch_stops |
| F5 | coins moved into a wallet already open to the heirs, or opening within the lead, so heirs can spend them sooner | STOP-VM-1: until ruled, the button is off for e < d(k) and for d(k) none; `accept_deadline` false so mr refuses such a hand-out anyway | vm_button_off_open_epoch, vm_button_off_inside_lead |
| F6 | the chain moves between step 1 and Continue (an epoch opens, coins confirm or are spent) | Build reads the tip, d(k) and o(k) again and the move set again before any hand-out; a changed set stops with T-AC-33 | vm_build_chain_moved, vm_build_set_changed |
| F7 | the fee eats the coins, or leaves dust | step 1's estimate turns Continue off with T-VM-32 when it is at or above the amount; Core refuses an output too small after the fee (R9, shown verbatim) | vm_fee_estimate_blocks_continue, vm_core_refusal_shown |
| F8 | unconfirmed variant coins left behind unnoticed | T-VM-15 on the notice and on step 1; they stay counted in the variant and the notice stays | vm_notice_unconfirmed_line, vm_after_partial_move |
| F9 | a PSBT is built twice and both are signed | only one can confirm (same inputs); T-VM-37 says so; the saved-PSBT note shows the first | vm_note_texts |
| F10 | a signer cannot sign (variant policy not registered) and the holder thinks the coins moved | T-VM-21 says the signer needs the variant's policy; T-VM-22 and T-AC-16 say nothing moves until it is sent and confirms; the notice stays until a read sees the spend | vm_box_lines |
| F11 | the holder is led to type seed phrases into this computer | no move-in step asks for or reads a seed phrase, plate or key; the descriptors are already watched (VM-2, VM-8) | vm_no_seed_prompt |
| F12 | a taproot or non-`wsh` variant built with a wrong fee | the button is off with the built taproot or no-any-time text | vm_button_off_taproot |
| F13 | the notice names a wrong amount or wait | amounts come from the read's counted outputs by descriptor; waits from the variant's own label; the T-VM-11 clause "before any coins here" only when it is true (VM-4 case (c)) | vm_notice_board_text, vm_notice_main_opens_first |

## VM-11 Texts (every new holder-visible text)

`<...>` are VM-2's values. Source "board" texts are final (recon Q4); PROPOSED texts go to WORDING_REVIEW.

| id | where | text | source |
|---|---|---|---|
| T-VM-01 | `<VNAME>`, a block wait | Variant <s>, <N>-block wait (<A> to <B> days) | ruling 3, VariantsRuledV3 L158 |
| T-VM-02 | `<VNAME>`, no wait | Variant <s>, no wait | ruling 3, VariantsRuledV3 L158 |
| T-VM-03 | `<VNAME>`, any other | Variant <s> | PROPOSED |
| T-VM-04 | header line, one variant | <EPOCH SUM> in <E> with a variant | board D3 L14 |
| T-VM-05 | header line, two or more | <EPOCH SUM> in <E> with variants | PROPOSED |
| T-VM-06 | button, crumb part, step 1 title | Move them into this wallet | BD-WI3, boards D3 L20, D5 L96-97 |
| T-VM-07 | notice heading | This epoch also holds <VAMT> in <VNAME>, which this version does not show | board D3 L18 |
| T-VM-08 | notice body, no-wait variant | A variant is a copy of this wallet with a different wait. This one has no wait: your heirs can spend its coins now. The dashboard counts them in <E>'s <EPOCH SUM>. A future version shows each variant as its own wallet. | PROPOSED, from T-VM-11 |
| T-VM-09 | notice body, wait ended | A variant is a copy of this wallet with a different wait. This one's wait has ended: your heirs can spend its coins now. The dashboard counts them in <E>'s <EPOCH SUM>. A future version shows each variant as its own wallet. | PROPOSED, from T-VM-11 |
| T-VM-10 | notice body, no confirmed coin | A variant is a copy of this wallet with a different wait. Its coins are not confirmed yet. The dashboard counts them in <E>'s <EPOCH SUM>. A future version shows each variant as its own wallet. | PROPOSED, from T-VM-11 |
| T-VM-11 | notice body, the board's case | A variant is a copy of this wallet with a different wait. This one waits <VWAIT>, not <MWAIT>: its coins have <wait_text(hv - blocks)> left and open to your heirs at <WHEN hv>, before any coins here. The dashboard counts them in <E>'s <EPOCH SUM>. A future version shows each variant as its own wallet. | board D3 L19 |
| T-VM-12 | notice body, Main wallet empty | as T-VM-11 without ", before any coins here" | PROPOSED, from T-VM-11 |
| T-VM-13 | notice body, Main coins open first | as T-VM-11 without ", before any coins here" | PROPOSED, from T-VM-11 |
| T-VM-14 | notice body, other variants | A variant is a copy of this wallet with other locks, so its coins may open to your heirs at another time than the coins here. The dashboard counts them in <E>'s <EPOCH SUM>. A future version shows each variant as its own wallet. | PROPOSED |
| T-VM-15 | notice and step 1, unconfirmed | <VUNCONF> in <VSHORT> is not confirmed yet and stays there. Once it confirms, move it too. | PROPOSED, from T-AC-09 |
| T-VM-16 | button off, epoch open (STOP-VM-1) | <E> has opened to your heirs, so moving these coins into it would not close them again. A future version of Refugium Wallet can move them. | PROPOSED, STOP-VM-1 option (a); last sentence T-GR-117's |
| T-VM-17 | button off, inside the lead (STOP-VM-1) | <E> opens to your heirs within 180 days, so these coins would open soon after the move. A future version of Refugium Wallet can move them. | PROPOSED, STOP-VM-1 option (a) |
| T-VM-18 | button off, nothing confirmed | <VSHORT> holds no confirmed coins to move yet. | PROPOSED, from VariantsRuledV3 L589 "Variant 4 holds no coins to move." |
| T-VM-19a | step 1 lead, wait wallet with a date | The <VCONF> in <VNAME> moves into this Main wallet. After it, those coins wait this wallet's <MWAIT>, or until <E>'s date if that comes first | board D5 L98 |
| T-VM-19b | step 1 lead, wait wallet without a date | The <VCONF> in <VNAME> moves into this Main wallet. After it, those coins wait this wallet's <MWAIT> | PROPOSED, from D5 L98 |
| T-VM-19c | step 1 lead, date wallet | The <VCONF> in <VNAME> moves into this Main wallet. After it, those coins open to your heirs with this wallet's coins | PROPOSED, from D5 L98 |
| T-VM-19d | lead ending, later | : they open to your heirs later than they do now. | board D5 L98 |
| T-VM-19e | lead ending, not later | : they open to your heirs no later than they do now. | PROPOSED |
| T-VM-20 | box line 1 | When you continue, Refugium saves this transaction as an unsigned PSBT file. This computer's wallet needs <VSHORT>'s descriptor to spend these coins: Refugium adds it from your seed phrases and Refugium plate. Sign the PSBT on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version. | board D5 L117 (VM-12 item 4) |
| T-VM-21 | box line 2 | Your signer needs <VSHORT>'s policy registered before it signs this. | board D5 L118, Q8 (b) |
| T-VM-22 | box line 4 | Nothing moves until the signed transaction is sent and confirms. | board D5 L120, Q11 adopted |
| T-VM-23 | Before head | Before, in <VSHORT> | board D5 L102 |
| T-VM-24 | Into head | Into | board D5 L105 |
| T-VM-25 | Into refuge line | Main wallet | board D5 L106 |
| T-VM-26 | After head | After, in the Main wallet | board D5 L107 |
| T-VM-27 | Details row 1 label | Coins moved, from <VNAME> | board D5 L111 |
| T-VM-28 | Details row 3 label | Arrives in the Main wallet | board D5 L113 |
| T-VM-29 | Details row 4 label | Their new wait ends | board D5 L114 |
| T-VM-30 | Details row 5 label | After this, the <E> cell | board D5 L115 |
| T-VM-31 | Details row 5 value | follows the Main wallet: <LEFT> left, no stack marks | board D5 L115 |
| T-VM-32 | under Details, fee at or above the amount | The network fee at this rate, about <FEE>, is as much as these coins hold. Lower the fee rate, or leave them where they are. | PROPOSED |
| T-VM-33 | beside Continue, fee too high | Continue turns on when the fee is below the amount. | PROPOSED, from T-AC-25 |
| T-VM-34 | under the buttons, nothing to move at Continue | <VSHORT> holds no confirmed coins to move now. Press Recheck balance on the wallet screen to read again. | PROPOSED |
| T-VM-35 | under the buttons, PSBT check failed | Bitcoin Core built a transaction that does not match what this screen shows, so Refugium did not keep it. Nothing was saved. | PROPOSED |
| T-VM-36 | saved-PSBT note heading | You saved a PSBT that moves <AMOUNT> from <VSHORT> into this wallet | PROPOSED, from T-PN-03 |
| T-VM-37 | saved-PSBT note body | Until it is signed and sent, and its transaction confirms, these coins stay in <VSHORT>. Once it confirms, they show in this wallet. A PSBT you build before this one confirms spends the same coins: only one of them can confirm. | PROPOSED, from T-PN-05 |

## VM-12 Decided by the author (each with its reason)

1. Where VariantHiddenRuled frames 2 and 3 and D3 f1 / D5 f3 differ in words (VHR: "not 52,560 (328 to 402 days)",
   "[N] blocks ... left" Before caption, "Opens to your heirs" Details row, its Signing box order), D3 and D5 hold:
   D5 f3's note says it was drawn from D3 f1 and keeps VHR's descriptor line (`D5-confirm-step1.txt:L124-126`), so
   D5 is the later board; the gap reports cite D5 f3 (`C:agent-reports/canvas-cmp-1122/cmp-G3.md:L44-47`).
2. One notice and one button per variant with coins, rather than one button for every variant: "Move them" names the
   notice's coins, D5 f3's picture has one Before, and each variant needs its own policy registered (T-VM-21). A
   PSBT never mixes two variants' inputs.
3. The target is wallet (k, e)'s **receive** chain at its next unused index (SP-11's rule for Refresh), not its change
   chain: the change chain is Send's, and a receive address is what the holder can check on a signer.
4. T-VM-20 is kept verbatim (board, wording final). Its "Refugium adds it from your seed phrases and Refugium plate"
   is true of Restore's watch step, which imported the variant's descriptors; the move-in itself asks for and reads
   nothing secret (VM-8, F11). Listed for WORDING_REVIEW as a question (VM-17 Q-1).
5. Amounts carry the unit and 8 decimals (`sbtc`, ruled sBTC with 8 decimals); the boards' "0.37" is illustration.
6. The Details height uses the built separator " · " (rw#167's Move form), not the board's ", ".
7. The decoded-PSBT check (VM-7 step 6) and the move-set check before the hand-out (VM-7 step 3) are new against
   SP-11's Refresh job: a funds path that spends coins the holder cannot see in any list gets both.

## VM-13 Errata to SPEC_screens_plan.md (applied with the build)

- **E-VM-1** `design/SPEC_screens_plan.md@df590a4a:L572`, replace the bullet with: "- Variant stack and variant screens:
  a later version. The variant notice, 'Move them into this wallet' and its confirm (with pass 1 Q8's registration
  line) are v1 (Brian 2026-11-21, recon Q4) and are specified in `design/SPEC_variants_move_in.md`."
- **E-VM-2** `design/SPEC_screens_plan.md@df590a4a:L12`, in "Not in this spec (owner in SP-22)": replace "the variant
  stack and "Move them into this wallet"" with "the variant stack (a later version) and "Move them into this wallet"
  (`design/SPEC_variants_move_in.md`)".
- **E-VM-3** `design/SPEC_screens_plan.md@df590a4a:L64`, replace "they are counted in the dashboard and named in Send's
  stays line (SP-10) only." with "they are counted in the dashboard, named in Send's stays line (SP-10), and named on
  wallet (k, e)'s screen with their move-in (`design/SPEC_variants_move_in.md`)."
- **E-VM-4** `design/SPEC_screens_plan.md@df590a4a:L162`: no change; "Hidden variants' coins never move here" stays
  true (Refresh and Move forward never spend them; only the move-in does).

## VM-14 Tests that change

None: the built wallet-screen and action tests construct no variant-holding wallet screen with an expectation of no
notice. The build checks this with `git grep -n "stays where it is" crates/*/tests` (T-SD-05 rows keep their values)
and by running the full suite; any test that breaks is listed in the build report with its new expected value.

## VM-15 TRACE rows (new tests; the test function carries the row name)

Model rows live in `crates/refugium-view/tests/variants_move_in.rs` and use a new module `refugium_view::variants`
(the notice model, `VariantNotice`) and a third `ActionKind` value `MoveIn { slot }`. Window rows live in
`crates/mr-gui/tests/variants_move_in_behaviour.rs`. The regtest row lives in
`crates/refugium-view/tests/regtest_variants.rs`. Fixture labels follow `picture.rs@df590a4a:L451` (shape 0, card
`0011aabb`), a variant label being the same with `member (1, 1)` and `+ 26,280 blocks`.

**RED against df590a4a.** `cargo nextest run --locked -p refugium-view --test variants_move_in` fails to build with
`error[E0432]: unresolved import` naming `refugium_view::variants` (every model row RED by it);
`cargo nextest run --locked -p mr-gui --test variants_move_in_behaviour` fails each window row with the assertion
message "no Move them into this wallet button" (the label is absent: `git grep -c -F "Move them into this wallet"
df590a4a -- crates` prints nothing). `regtest_variants` fails to build the same way as the model rows.

| row | rule | setup | expected (GREEN) |
|---|---|---|---|
| vm_notice_board_text | VM-4 (c), T-VM-07, T-VM-11 | wallet (0, 1) wait 52,560 holding 35,000,000 sat confirmed with 10 confirmations; variant (0, 1, 1) wait 26,280 holding 2,000,000 sat confirmed with 2 confirmations; tip 1,000,000 | one notice; heading "This epoch also holds 0.02000000 sBTC in Variant 1, 26,280-block wait (164 to 201 days), which this version does not show"; body T-VM-11 with `<VWAIT>` "26,280 blocks (164 to 201 days)", `<MWAIT>` "52,560 blocks (328 to 402 days)", "before any coins here", `<EPOCH SUM>` "0.37000000 sBTC" |
| vm_notice_main_opens_first | VM-4 (c), T-VM-13 | as above, wallet (0, 1)'s coin with 52,000 confirmations | body T-VM-13 (no "before any coins here") |
| vm_notice_main_empty | T-VM-12 | as row 1, wallet (0, 1) with no outputs | body T-VM-12 |
| vm_notice_no_wait | T-VM-02, T-VM-08 | variant label with every path ` any time` | heading names "Variant 1, no wait"; body T-VM-08 |
| vm_notice_wait_ended | T-VM-09 | variant coin with 30,000 confirmations | body T-VM-09 |
| vm_notice_unconfirmed_only | VM-4 (b), T-VM-10, T-VM-18 | variant with one unconfirmed output only | body T-VM-10; no T-VM-15; button off with T-VM-18 |
| vm_notice_unconfirmed_line | T-VM-15 | variant with one confirmed and one unconfirmed output | body T-VM-11 and T-VM-15 with the unconfirmed amount; button on |
| vm_notice_other_variant | T-VM-01, T-VM-03, T-VM-14 | (1) variant with the same 52,560 wait as the Main wallet; (2) variant whose heir path has a `from height` lock and no wait | (1) heading names "Variant 1, 52,560-block wait (328 to 402 days)", body T-VM-14; (2) heading names "Variant 1", body T-VM-14; each with Show details holding the variant's label |
| vm_notice_order | VM-4 When | variants s = 3 and s = 1 with coins, s = 2 empty | two notices, Variant 1 first, then Variant 3; header line T-VM-05 |
| vm_header_line | VM-3, T-VM-04 | as row 1 | "0.37000000 sBTC in Epoch I with a variant"; with no variant with coins, no line |
| vm_no_notice_without_coins | VM-4 When | variant member with no outputs | no notice, no header line |
| vm_button_off_open_epoch | VM-5 order 4 (STOP-VM-1) | e = 0 open, d(k) = 2 | off with T-VM-16 |
| vm_button_off_inside_lead | VM-5 order 4 (STOP-VM-1) | e = 1 inside the lead, d(k) = 2 | off with T-VM-17 |
| vm_button_off_taproot | VM-5 orders 6, 7 | variant receive descriptor `tr(`; then `wsh(` with no any-time part | off with the built taproot text; then with the built no-any-time text |
| vm_button_order | VM-5 | no read with amounts and a `tr(` variant | off with the panel's text (order 1 wins) |
| vm_step1_picture | VM-6 item 3 | as row 1, fee not typed | Before head "Before, in Variant 1", caption "Opens in <wait_text(hv - blocks)>"; Into "Into" / "Main wallet" / "Epoch I" / "0.35000000 + 0.02000000 sBTC"; After head "After, in the Main wallet", caption the built after_line for wallet (0, 1) |
| vm_step1_details | VM-6 item 5 | as row 1, fee estimate 1,000 sat | rows in order: "Coins moved, from Variant 1, 26,280-block wait (164 to 201 days)" 0.02000000 sBTC; "Network fee, paid from these coins" "about 0.00001000 sBTC"; "Arrives in the Main wallet" "0.02000000 sBTC minus about 0.00001000 sBTC"; "Their new wait ends" "block <h> · about <date>"; "After this, the Epoch I cell" "follows the Main wallet: <LEFT> left, no stack marks" |
| vm_step1_details_no_cell_row | VM-6 item 5 | a second variant with coins | no "After this, the Epoch I cell" row |
| vm_step1_lead_cases | T-VM-19a to e | (1) wait wallet with an epoch date, variant wait 26,280; (2) wait wallet without a date, same variant; (3) a date wallet whose epoch date is a height, a no-wait variant; (4) wait wallet with an epoch date, a variant with a 105,120 wait and a coin of 1 confirmation | (1) T-VM-19a + T-VM-19d; (2) T-VM-19b + T-VM-19d; (3) T-VM-19c + T-VM-19d; (4) T-VM-19a + T-VM-19e |
| vm_box_lines | VM-6 item 7, F10 | as row 1 | the box lines in order T-VM-20, T-VM-21, T-AC-15 with V's any-time paths, T-VM-22, T-AC-16, `<VSHORT>` "Variant 1" |
| vm_fee_estimate_blocks_continue | VM-6 items 6, 9, F7 | variant 2,000 sat, estimate 2,000 sat | T-VM-32 shows; Continue off with T-VM-33 |
| vm_build_call_exact | VM-7, F1 to F4 | scripted Core: variant outputs A, B confirmed, C unconfirmed; Main wallet output M confirmed; a second variant's output V2 | `walletcreatefundedpsbt` inputs exactly {A, B}; outputs `[{<wallet (0, 1)'s next receive address>: A+B}]`; `add_inputs` false; `subtractFeeFromOutputs` [0]; no `changeAddress`; `api::address` got epoch 1, slot 0, shape 0, change false, accept_deadline false; no `getaddressinfo` call |
| vm_build_set_changed | VM-7 step 3, F6 | step 1 drawn for {A, B}; at Continue `listunspent` gives {A} | no `api::address` call; step 1 redrawn for {A}; T-AC-33 under the buttons |
| vm_build_empty_set | VM-7 step 3 | at Continue the variant has no confirmed output | no `api::address` call; T-VM-34 under the buttons |
| vm_build_chain_moved | VM-7 step 2, F6 | at Continue d(k) moved past e | no `api::address` call; wallet (k, e) shows with the button off and T-VM-17 |
| vm_build_decoded_mismatch_stops | VM-7 step 6, F3, F4 | scripted `decodepsbt` with a second output | no PSBT kept; step 1 with T-VM-35 |
| vm_core_refusal_shown | VM-7, F7 | `walletcreatefundedpsbt` replies -4 "The transaction amount is too small to pay the fee" | step 1 shows "Bitcoin Core refused: The transaction amount is too small to pay the fee" |
| vm_note_texts | VM-8, F9 | a saved move-in PSBT of 2,000,000 sat | the wallet screen's note: T-VM-36 "You saved a PSBT that moves 0.02000000 sBTC from Variant 1 into this wallet", T-VM-37 |
| vm_after_partial_move | VM-9, F8 | read after the move tx: the variant keeps its unconfirmed C | the notice stays with T-VM-10; the header line stays |
| vm_after_move_read | VM-9 | read after the move tx, the variant has no outputs | no notice, no header line; the cell has no stack marks |
| vm_no_seed_prompt | F11 | walk notice, step 1, Continue, step 2, save | no screen holds a seed, plate or key entry field; no `api::` call other than `address` and the epoch calls |
| vm_gui_button_opens_step1 | VM-5, VM-6 (window) | the window on a wallet with a variant with coins | a button "Move them into this wallet" in the notice; pressing it shows the crumb "All refuges › <R> › Epoch I › Move them into this wallet" and the stepper; Esc returns to the wallet |
| vm_gui_notice_shown | VM-4 (window) | as above | the notice's heading and body texts are on the wallet screen under the header |
| vm_regtest_move_in | VM-7, F1 to F4 (regtest, signet-style test keys) | a regtest node with a Refugium whose wallet (0, 1) and variant (0, 1, 1) are watched; 0.02 sent to the variant | the saved PSBT has the variant's outputs as its only inputs and one output to an address `getaddressinfo` reports with `parent_desc` wallet (0, 1)'s receive descriptor; its amount is the inputs' sum minus the fee |

## VM-16 Coverage map (rule -> rows)

| rule | rows |
|---|---|
| VM-2 names (T-VM-01, 02, 03) | vm_notice_board_text, vm_notice_no_wait, vm_notice_other_variant |
| VM-3 header line | vm_header_line, vm_notice_order, vm_no_notice_without_coins |
| VM-4 when and order | vm_notice_order, vm_no_notice_without_coins, vm_gui_notice_shown |
| VM-4 body cases (a) to (d) | vm_notice_no_wait, vm_notice_wait_ended, vm_notice_unconfirmed_only, vm_notice_board_text, vm_notice_main_empty, vm_notice_main_opens_first, vm_notice_other_variant |
| VM-4 item 3 (T-VM-15) | vm_notice_unconfirmed_line |
| VM-5 orders 1 to 8 | vm_button_order, vm_button_off_open_epoch, vm_button_off_inside_lead, vm_notice_unconfirmed_only, vm_button_off_taproot; order 2 and 8 by the built rows of SP-8 (the same predicates) |
| VM-6 lead | vm_step1_lead_cases |
| VM-6 picture | vm_step1_picture |
| VM-6 Details | vm_step1_details, vm_step1_details_no_cell_row |
| VM-6 fee and Continue | vm_fee_estimate_blocks_continue |
| VM-6 box | vm_box_lines |
| VM-6 crumb, Cancel, Esc | vm_gui_button_opens_step1 |
| VM-7 steps 1 to 6 | vm_build_chain_moved, vm_build_set_changed, vm_build_empty_set, vm_build_call_exact, vm_build_decoded_mismatch_stops, vm_core_refusal_shown, vm_regtest_move_in |
| VM-8 step 2 and the note | vm_note_texts; step 2 lines by SP-11's built rows |
| VM-9 after | vm_after_partial_move, vm_after_move_read |
| VM-10 F1 to F13 | as VM-10's rows column |

## VM-17 STOPs and questions

### STOP-VM-1 (funds) Move-in when wallet (k, e)'s epoch is open, inside the lead, or d(k) is none

A variant's coins may sit in an epoch e below d(k): one that has opened to the heirs (e < o(k)) or opens within 180
days (o(k) <= e < d(k)). Moving them into wallet (k, e) puts them under that epoch's date, so they open to the heirs at
once or soon, perhaps sooner than they would have in the variant. No ruling covers it: the boards draw only an epoch
that takes deposits (D3: "Rainy-day refuge Epoch I (takes deposits ...)"); SP-11's acknowledgement blocks are ruled for
Refresh (coins already in that epoch), not for coins arriving from a variant; and Brian's 11-19 grid banner texts
T-GR-117 and T-GR-119 (`design/SPEC_grid.md@df590a4a:L322-324`) already tell the holder, for variant coins in an open
wallet, "a future version of Refugium Wallet can move them".

- (a) **Recommended.** Off for e < d(k) and for d(k) none, with T-VM-16 (open), T-VM-17 (inside the lead) or T-SD-10
  (d(k) none); `accept_deadline` always false. Agrees with T-GR-117/119; no coin is moved to a sooner opening; such
  coins stay where they are until a future version can move them forward.
- (b) On, with SP-11's Refresh blocks reused: the typed sentence T-AC-22 for an open epoch, the tick box for inside
  the lead, `accept_deadline` true; new heading and body texts owed.
- (c) On, but the target becomes the Main wallet of d(k) (as Move forward), with a different label than
  "Move them into this wallet" (the label is ruled final, so this needs a new ruling).

Until answered, VM-5 order 4 is built as (a)'s off state, which is the safe default; nothing in (b) or (c) is built.

### Q-1 (wording, not a STOP) T-VM-20's "Refugium adds it from your seed phrases and Refugium plate"

The board's line is final and kept. The move-in asks for and reads no seed phrase (VM-8, F11); the descriptor was added
by Restore's watch step. A holder may read "adds it from your seed phrases" as a request to enter them. For
WORDING_REVIEW: keep, or a past-tense form such as "Refugium added it from your seed phrases and Refugium plate when it
set up this wallet" (not proposed for the build).

## VM-18 Not in this spec

- The variant stack, a variant's own screen, its Receive, Refresh and Move forward (VariantsRuledV3): a later version.
- Moving a variant's coins to another epoch: a later version (STOP-VM-1 (c) would change this).
- The grid's marks and banners: SPEC_grid, built; T-GR-117/119's words stay (they agree with STOP-VM-1 (a)).
