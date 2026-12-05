# SPEC: the wallet screen's variant notice and "Move them into this wallet" (canvas S-8; class B, funds path)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-22. Coordinator brief `briefs/spec-variants-move-in.md`.

## VM-0 Status, base, scope and sources

- Status: GREEN after r3 FINAL (folds reviews r1, r2 and r3 I-1, `C:agent-reports/review-spec-variants-move-in-r1.md`, `-r2.md` and `-r3.md`, the architect's `C:agent-reports/architect-vm-r2-i2-i3.md`, and Brian's rulings of
  2026-11-22). STOP-VM-1 is RULED (b), STOP-VM-2 is RULED (a), STOP-VM-3 is RULED (a) and STOP-VM-4 is RULED by the architect (VM-1, VM-17). No STOP
  remains. Every other point is decided here; texts the boards do not give are marked PROPOSED in VM-11 and go
  to `design/WORDING_REVIEW.md` with the build.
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
  its Build job, its saved-PSBT note (SP-12; built with SP-12's build, VM-8), every refusal, what the grid shows after,
  funds safety, the SP-22 erratum, and the errata for SPEC_screens_plan.md and SPEC_grid.md (VM-13).
- Not in scope: the variant stack, variant screens and variant lists (a future version, GR-26); any change to mr. The
  grid's variant marks are built; its banners T-GR-117/118/119 change their last words (E-VM-5, VM-13).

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
| STOP-VM-1 RULED (b), Brian 2026-11-22 (changed from (a)): the button stays on when epoch e is open, inside the lead, or d(k) is none; the holder confirms with Refresh's typed sentence (open) or one tick box (inside the lead), accepting the earlier opening; no redirect to the depositing epoch (`C:memory/variant-move-in-open-epoch-off-2026-11-22.md`) | VM-5, VM-6, VM-7 | VM-6 item 8 |
| Brian 2026-11-22 follow-up (2), read as the option text "the same typed sentence + tick box" (coordinator 2026-11-22): ANY move that makes ANY coin open to the heirs sooner, also in an epoch that takes deposits, needs BOTH Refresh's typed sentence and a tick box, naming the new opening (same memory file) | VM-6 items 1 and 8, VM-7 step 2 | VM-6 item 8, F5 |
| STOP-VM-2 RULED (a), Brian 2026-11-22: when `hv`, `hy` or `h` is unknown in an epoch that takes deposits or later, the button stays on and the move-in shows the confirm block (typed sentence and tick box) naming the moved coins' opening (VM-2), which is epoch e's date when that comes first (same memory file; architect r2 2026-11-22: the date alone named a later opening than the real one) | VM-6 items 1 and 8, VM-7 step 2, VM-17 | T-VM-48, T-VM-49a, T-VM-49b, T-VM-43, vm_unknown_label_confirm, vm_unknown_date_confirm, vm_calendar_wallet_unknown_block |
| STOP-VM-3 RULED (a), Brian 2026-11-22: a wait wallet (k, e) with no epoch date and an unreadable variant label keeps the button on; the typed sentence and tick box name `h` (the end of the new wait) as the opening, in T-VM-43's form | VM-6 items 1 and 8, VM-17 | VM-6 |
| STOP-VM-4 RULED, architect 2026-11-22 (Brian's standing delegation): when Refugium cannot tell when the moved coins open (VM-2, K4), the button stays on and the holder confirms the worst case, that heirs may spend them as soon as the move confirms | VM-5, VM-6 items 1 and 8, VM-17 | T-VM-53, T-VM-54, T-VM-55, vm_cannot_tell_block |
| Brian 2026-11-22 follow-up (3): the variant's policy for T-VM-21 comes from a "Show details" fold on step 1 holding V's receive descriptor (with checksum) and label from the kept export, and a row asserts it equals the export's for (k, e, s) (same memory file) | VM-6 item 7 | T-VM-46, T-VM-47, vm_policy_fold_equals_export |
| Brian 2026-11-22 follow-up (1): the grid banners T-GR-117/118/119 take the reviewer's proposed words (same memory file) | VM-13 | E-VM-5 |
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
  variant's receive label and of wallet (k, e)'s receive label; `read_label` leaves out mr's `row: <row>` part
  (mr writes it into the label of every slot above 0; rw#189 s1 I-1). `Nv` and `Nm` are their `wait_blocks`.
- **V's opening** `hv`: `wallet_open_height(V's reading, blocks, c)` (`label.rs@df590a4a:L367-383`), c the
  confirmations of the variant's oldest confirmed counted output; none when the variant has no confirmed counted
  output or the function answers none. `hv` and `hy` are also none when V's reading has a `from <YYYY-MM-DD>` lock in any part: `coin_open_height` skips such a part (`label.rs@df590a4a:L420-421`), so its height is not V's opening. **M's first opening** `hm`: the same for wallet (k, e)'s confirmed counted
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
- **`hy`**: the opening of the move set's YOUNGEST confirmed coin, `wallet_open_height(V's reading, blocks, c_min)`, `c_min`
  its confirmations; `hv` (above) is the oldest's. **`h`**: the After height of VM-6 item 3 (for a wait wallet
  `coin_open_height(blocks + 1)` on M's reading: the earlier of epoch e's height date and the end of the new wait; it skips every part with a `from <YYYY-MM-DD>` lock, `label.rs@df590a4a:L420-421`, so with a calendar date or a calendar floor `h` is not the moved coins' opening, below). `<H>` is
  `format::block(h)`; `<DAYS>` is `days_to_date(h, blocks)`; `<EPOCH WHEN>` is the date form of epoch e that the
  built block text puts after "opened to your heirs at/on" (T-AC-18's height form, T-AC-35's calendar form, T-AC-39's
  both-dates form, `crates/refugium-view/src/action/block.rs@df590a4a:L97-105`).
- **The moved coins' opening** (coins moved into wallet (k, e), once the move confirms, epoch e not open; SP-2 "A coin's opening" and "Unordered locks", `design/SPEC_screens_plan.md@df590a4a:L78-79`), the first case that applies: **K4** (cannot be told): M's label is not read (`read_label` none), or M's reading has a seconds wait, or a part with both a wait and a `from <YYYY-MM-DD>` lock (a calendar floor), or `h` is none and M's reading has no calendar date; **K1**: no calendar date: `h`; **K2**: a calendar date `<DATE>` (the reading's `calendar_date`, as mr printed it) and `h` a number: `h` or `<DATE>`, whichever comes first (the date is not reached while epoch e is not open, and rw never compares a height with a date); **K3**: a calendar date and `h` none: `<DATE>`. `<AFTER WHEN>` is its form after "open to your heirs": K1 "at <H>, <DAYS> from now"; K2 "at <H>, <DAYS> from now, or on <DATE>, whichever comes first"; K3 "on <DATE>". K4 has none.
- **Kind of wallet (k, e)** at a tip: SP-2's kinds (open, inside the lead, takes deposits, later). With d(k) none, SP-2's
  rule (`design/SPEC_screens_plan.md@df590a4a:L71`): open when o(k) is none or refused or e < o(k), else inside the lead.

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
     `hv`, and M's reading has no `from <YYYY-MM-DD>` lock) and wallet (k, e) has one or more counted outputs; T-VM-12 when wallet (k, e) has no counted output;
     T-VM-13 otherwise.
   - (d) Any other variant (the same wait as the Main wallet, a seconds wait, date locks only, a label the rule does
     not read): T-VM-14, then "Show details" (the built fold) holding the variant's receive label.
3. T-VM-15 when the variant has unconfirmed counted outputs and confirmed ones too (case (b) already says so when
   it has no confirmed ones).
4. The button T-VM-06 with its off reason beside it while off (VM-5). The off button is drawn at 0.5 with its
   reason (G3, as SP-8's actions).

## VM-5 The button "Move them into this wallet": on, off, and its reasons

On when every condition holds; otherwise off with the reason of the **first** row that applies. (A read with amounts
is always there: VM-4 shows no notice, so no button, without one.)

| order | condition that turns it off | reason beside it |
|---|---|---|
| 1 | a job runs (G3, walk-1118 Q5) | the running job's line |
| 2 | d(k) refused | T-WS-19 and mr's panel (as SP-8) |
| 3 | o(k) refused while e < d(k) (the kind of epoch e cannot be told; the built `block_text` answers none for it, `crates/refugium-view/src/action/block.rs@df590a4a:L36-41`) | mr's panel (as SP-8) |
| 4 | the variant has no confirmed counted output | T-VM-18 |
| 5 | the variant's receive descriptor begins `tr(` | the built taproot text (`crates/refugium-view/src/send/texts.rs@df590a4a:L38`) |
| 6 | the variant's receive descriptor does not begin `wsh(`, or V's label has no part ending ` any time` | the built no-any-time text (`send/texts.rs@df590a4a:L41`) |
| 7 | wallet (k, e)'s receive descriptor is not in the kept export (no target) | T-RH-06 (as SP-8's Move forward) |

The button is NOT turned off by epoch e's kind (STOP-VM-1 RULED (b), VM-1): an open epoch, an epoch inside the lead and
d(k) none leave it on, and step 1 asks the holder to confirm (VM-6 item 8). Nor is it turned off when Refugium cannot tell when the moved coins open (VM-2, K4; STOP-VM-4): VM-6 item 8's cannot-tell block asks the holder to confirm.

Pressing it opens the move-in step 1 (VM-6) for that variant. The Main wallet's own conditions (its coins, its
any-time part) do not enter it: the PSBT spends only the variant's outputs.

## VM-6 Step 1, "What changes"

The crumb gains the part T-VM-06 (SP-5; D5 f3 L96). Title T-VM-06. The stepper T-AC-10. Top to bottom:

1. **The lead**: T-VM-19, by wallet (k, e)'s kind at step 1's tip (VM-2). (o) Epoch e open: T-VM-19f, no ending. Otherwise the first sentence is the first case that applies: (a) wallet (k, e) is a wait wallet (`Nm` a number) with an epoch date or a calendar date: T-VM-19a; (b) a wait wallet with neither: T-VM-19b; (c) any other wallet (a date wallet, a seconds wait, a label not read): T-VM-19c. (i) Epoch e inside the lead: that sentence, then T-VM-19g, no other ending; with the moved coins' opening K4 (VM-2) the sentence ends with a full stop instead. Epoch e takes deposits or later: that sentence, then the first ending that applies: V is a no-wait variant, or the moved coins' opening is K1 and `h` is above `hy`: T-VM-19d; the moved coins' opening is K1 and `h` equals `hy`: T-VM-19i, no block; the moved coins' opening is K4: a full stop, and the cannot-tell block of item 8 applies; `hv` or `hy` unknown, or the moved coins' opening is K2 or K3 (a date cannot be compared with a height): a full stop, and the unknown-opening block of item 8 applies (STOP-VM-2 RULED (a)); `h` is at or below `hv`: T-VM-19e; `h` is above `hv` and below `hy`: T-VM-19h. A full stop ends the sentence after its date clause (T-VM-19b, which has none, after `<MWAIT>`). (`hy` is at or above `hv`: the youngest coin opens last, so T-VM-19e and T-VM-19h are exactly the moves that open a coin sooner than it opens now.)
2. **T-VM-15** when the variant has unconfirmed counted outputs.
3. **The picture** (the built confirm picture, `crates/refugium-view/src/action/picture.rs@df590a4a:L261-338`), drawn
   as a third action kind, move-in, with:
   - Before head T-VM-23. Before tile and caption: the built `before_wait` on V's reading with the variant's oldest
     confirmed output (`picture.rs@df590a4a:L169-195`: "Opens in <N blocks (A to B days)>", "Wait nearly over",
     "Open to your heirs now"); for a no-wait variant, the amber calendar page of e with "Open to your heirs now"
     (`OPEN_NOW`); for any other variant with no wait, the built Move's date Before (`picture.rs@df590a4a:L290-301`)
     on V's reading. For the move-in, `Facts.src_kind` is `None` and `Facts.oldest` is the move set's oldest confirmed
     coin's confirmations: V's own reading alone decides the Before (open now only when `hv` is at or below `blocks`, or
     V is a no-wait variant). (The built `before_wait` returns "Open to your heirs now" whenever `src_kind` is
     `Some(Kind::Open)`, `picture.rs@df590a4a:L169-180`; epoch e's kind must not reach it, because a variant in an open
     epoch can still be closed.)
   - Into head T-VM-24, refuge line T-VM-25, epoch line `<E>`, amount `amount_pair(<MAIN COUNTED>, <VCONF>)`
     (`picture.rs@df590a4a:L252-258`), `<MAIN COUNTED>` being wallet (k, e)'s counted outputs, confirmed and not.
   - After head T-VM-26. After tile and caption: the built `after_tile` on M's reading for epoch e, as Move forward
     draws its target (`picture.rs@df590a4a:L302-308`, `:L204-250`: "Opens to your heirs at block H, about D: in
     <WAIT>, or on <E>'s date if that comes first"); a date wallet (k, e): the built Move's date After
     (`picture.rs@df590a4a:L309-321`). No time line. With the moved coins' opening K4 (VM-2) the After tile is the built `calendar(e, false)` page and its caption is T-VM-56; the built after-caption, `Full wait again` and the Move's date caption are not used.
4. **The Fee rate field**: the built field, its refusal and rules (UI §12.3, as SP-11).
5. **Details** (heading "Details"), rows in this order:
   - T-VM-27 | `<VCONF>`.
   - "Network fee, paid from these coins" | the built fee value ("about <FEE>", or "Shown at the next step").
   - T-VM-28 | "<VCONF> minus about <FEE>" (the built form, `picture.rs@df590a4a:L340-358`).
   - For a wait wallet (k, e) whose moved coins' opening is not K4, with an After height h: T-VM-29 | `format::block(h)` then " · " and `about_when(h)`
     when it answers (the built Move form). For a date wallet (k, e) with an epoch date: "Opens to your heirs" | the
     built Move form. Otherwise no row.
   - T-VM-30 | T-VM-31, only when all hold: no other variant (k, e, s'), s' != s, has coins; the variant has no
     unconfirmed counted output; wallet (k, e) is a wait wallet whose moved coins' opening is K1 (VM-2); the cell's first opening after the move, `f` = the
     smaller of `hm` (when a number) and the After height h, is above `blocks`. `<LEFT>` in T-VM-31 is
     `wait_text(f - blocks)`. Otherwise no row.
6. **T-VM-32**, amber, under Details, when the fee estimate is known and is at or above `<VCONF>`.
7. **The box** headed T-AC-13 "Signing and sending", lines in this order: T-VM-20 (board), T-VM-21 (board), then
   directly under T-VM-21 the built "Show details" fold (closed on every open of step 1) holding two rows: T-VM-46 |
   V's receive descriptor, exactly the string of the kept export's receive `WatchDescriptor` for (k, e, s) (VM-2), with
   its checksum; T-VM-47 | that descriptor's label, exactly the export's label. Then T-AC-15 with `<PATHS>` the any-time
   paths of **V's** label in role words (the built `not_signed` paths, canvas Q19), T-VM-22, T-AC-16. The fold is what T-VM-21's "policy" is: the
   holder registers that descriptor on the signer. Nothing in the fold is typed or edited.
8. **The acknowledgement block**, by wallet (k, e)'s kind at step 1's tip (VM-2; with d(k) none, SP-2's rule). Exactly
   one of:
   - Epoch e **open**: amber block, solid: heading T-VM-38, body T-VM-39 (T-VM-39n when epoch e has no date to name: `Dates::None`, or M's label not read), the field label T-VM-40, the sentence T-AC-22
     shown once (the built `send::fallback::SENTENCE`), a text field (empty on every open of step 1), under it T-AC-23
     until it matches and T-AC-24 once it matches, matched by SP-11's rule (trim, runs of white space made one space,
     Unicode lower case of both; paste allowed).
   - Epoch e **inside the lead**: amber block, outlined: heading T-VM-41, body T-VM-42 (T-VM-42n when epoch e has no date to name), one tick box T-VM-43, unticked
     on every open of step 1.
     With the moved coins' opening K4 (VM-2): heading T-VM-53, body T-VM-54, one tick box T-VM-55, unticked on every open of step 1 (one tick box, the inside-lead shape of STOP-VM-1).
   - Epoch e **takes deposits or later** and the move opens a coin **sooner** (the lead's ending is T-VM-19e or
     T-VM-19h; Brian 2026-11-22 follow-up (2), "the same typed sentence + tick box"): amber block, outlined: heading
     T-VM-44, body T-VM-45, the field label T-VM-40, the sentence T-AC-22 shown once, a text field (empty on every open
     of step 1) with T-AC-23 until it matches and T-AC-24 once it matches (the same match rule as the open block), and
     under it one tick box T-VM-43, unticked on every open of step 1. BOTH must be satisfied.
   - Epoch e **takes deposits or later** and item 1 gives the unknown-opening ending (`hv` or `hy` unknown, or the moved coins' opening K2 or K3; STOP-VM-2 and STOP-VM-3 RULED (a), Brian 2026-11-22): amber block, outlined: heading T-VM-48, body T-VM-49a when `hv` or `hy` is unknown, else T-VM-49b, the field label T-VM-40, the sentence T-AC-22, a text field and T-AC-23/T-AC-24 as in the sooner block, and one tick box T-VM-43, unticked on every open of step 1. BOTH must be satisfied. The block names the moved coins' opening (VM-2), never epoch e's date alone: with K1 that is `h`, epoch e's height date when it comes before the new wait ends, the new wait's end when it does not or when epoch e has no date. The button stays on.
   - Epoch e **takes deposits or later** and item 1 gives the cannot-tell ending (the moved coins' opening K4, V not a no-wait variant; STOP-VM-4 RULED, architect 2026-11-22): amber block, outlined: heading T-VM-53, body T-VM-54, the field label T-VM-40, the sentence T-AC-22, a text field and T-AC-23/T-AC-24 as in the sooner block, and one tick box T-VM-55, unticked on every open of step 1. BOTH must be satisfied. The button stays on.
   - Otherwise (takes deposits or later, and T-VM-19d): no block.
   The tick box T-VM-43 names the moved coins' opening (VM-2) in the built tick forms, never epoch e's date alone; T-VM-55 names the worst case when that opening cannot be told. No T-AC-19 and no T-AC-20: no redirect to
   another epoch (Brian 2026-11-22). Do not call `action::block::block_text`: build the move-in block with these
   texts, reusing only `Ack`, `SENTENCE` and the built match function.
9. "Cancel" and "Continue". Cancel and Esc return to wallet (k, e) and keep nothing.

**Continue** is on when the fee rate is accepted, the acknowledgement block (if any) is satisfied, T-VM-32 does not
show, and no job runs; otherwise off with the first that applies of: the running job's line, T-AC-25 (a typed sentence not matched: the open, sooner, unknown-opening and cannot-tell blocks) or
T-AC-29 (a tick box unticked, in any block that has one), T-VM-33, the Fee rate refusal text. In the sooner and
unknown-opening blocks and the cannot-tell block of an epoch that takes deposits or later, which have both a field and a tick box, the sentence is read first: T-AC-25 shows until the
field matches, then T-AC-29 until the box is ticked, and Continue is on only when both hold.

## VM-7 Continue's Build job

One Build job (the built SP-11 Continue job, `crates/refugium-view/src/action/job.rs@df590a4a:L1-4`), its calls in
this order, stopping at the first refusal or error:

1. `getblockchaininfo` (the tip; checks 5 to 7, row R14: a node that is not synced stops here with the built text).
2. d(k) and o(k) again with that tip (SP-7's two calls). When d(k) is now refused, or o(k) is refused while e < d(k),
   Build stops before any hand-out and wallet (k, e) shows with the button off and its VM-5 reason (T-WS-19 or mr's
   panel). When the acknowledgement block that applies at this tip (VM-6 item 8: none, open, inside the lead,
   sooner, unknown-opening, or cannot-tell) differs from step 1's, Build stops before any hand-out, step 1 is drawn again for the new block with its
   acknowledgement cleared (field emptied, box unticked), and T-AC-33 shows under the buttons (SP-11's rule,
   architect r1 I-3). (Only the block is compared, not the height: the After height only grows with the tip, so the
   opening the holder accepted is never later than the real one.)
3. `listunspent` with `minconf` 1 on wallet N. The **move set** is every entry with 1 or more confirmations whose
   `parent_descs` contain the variant's receive or change descriptor, and no other entry. When the move set is empty:
   Build stops before any hand-out and step 1 shows T-VM-34 under the buttons. When its outpoints differ from the
   ones step 1 was drawn for: Build stops before any hand-out, step 1 is drawn again for the new set, and T-AC-33
   shows under the buttons.
4. The target address: Receive's steps 1 to 4 on wallet (k, e)'s receive descriptor (the built hand-out with the
   node-against-mr address cross-check), `api::address` given `epoch` e, `slot` 0, `shape` k, `change` false,
   `guards.min_lead` 180, `guards.accept_deadline` true exactly when the kind confirmed at step 2 is open or inside the
   lead (its block was satisfied), else false (the sooner and unknown-opening blocks of a takes-deposits epoch are
   the holder's own acknowledgement; mr's guard is about the epoch's deadline and stays false there).
5. `walletcreatefundedpsbt` on wallet N: `inputs` exactly the move set, `outputs` `[{<target address>: <sum of the
   move set>}]`, options `add_inputs` false, `subtractFeeFromOutputs` [0], `fee_rate` the typed rate, no
   `changeAddress`, no `changePosition` (the built `fund` with `subtract_fee` true and no change,
   `crates/refugium-view/src/send/build.rs@df590a4a:L504-575`). `getaddressinfo` and its own-address warning are not
   run (the target is this Refugium's, as SP-11).
6. `decodepsbt`, then three checks before step 2 shows: the decoded transaction's inputs are exactly the move set's
   outpoints, it has exactly one output, paying the target address, and the PSBT bytes pass the bytes check of
   `SPEC_ui_refugium_wallet.md` §12.3. When any fails, Build stops, no PSBT is kept, and step 1 shows T-VM-35 under
   the buttons.

A Bitcoin Core refusal of `walletcreatefundedpsbt` (for example a fee above the amount, or an amount left that is too
small to send) is row R9: the built "Bitcoin Core refused: " and Core's message verbatim under the buttons, step 1
kept. Any other call's error is row R10's text. A refusal or error leaves step 1 with its fee rate kept.

## VM-8 Step 2, "Save for signing", and after

As SP-11's step 2 (`design/SPEC_screens_plan.md@df590a4a:L176`): the built Review lines (outputs, fee, inputs, "Not
signed" with V's any-time paths), the one output marked T-AC-30 with `<W>` wallet (k, e)'s name; mr's panel with every
line the hand-out printed; "Save unsigned PSBT…" (the built dialog). After a save: "Saved to <path>.", T-PN-07 when the
note was not kept (SP-12; not shown until SP-12 is built, see below), then the button T-AC-31 ("Back to <E>"). Before a save T-AC-32 and Esc return to step 1 with
the fee rate kept and the PSBT dropped. After a save, T-AC-31 and Esc open wallet (k, e).

**The saved-PSBT note.** SP-12's note store is not built at df590a4a and is not part of this build. The move-in's note
(T-VM-36, T-VM-37) is built with SP-12's build, with its texts registered now; until then step 2 shows no T-PN-07 and
the wallet screen shows no note, as for Refresh and Move forward today. When built it is kept for the move-in like the
other actions and shown on wallet (k, e)'s screen with heading T-VM-36 and body T-VM-37. Its amount is the PSBT
output's amount before the fee is taken, the move set's sum. Its outpoints are the move set's. Dismiss and its clearing
rule are SP-12's.

mr's panel on step 2 carries the hand-out's warnings (M-03/M-04 for an open epoch, M-06 inside the lead) as SP-11 step 2.

Nothing is signed, sent or broadcast by Refugium Wallet; signing and sending are the holder's, with their own tools.
No seed phrase, plate or key is asked for or read at any step of the move-in: the variant's descriptors are already in
the node wallet (VM-2), so the line T-VM-20's "Refugium added it from your seed phrases and Refugium plate when it set up this wallet" names what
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
| F5 | coins moved into a wallet already open to the heirs, opening within the lead, or (takes-deposits epoch) opening a coin sooner than it opens now or at an opening that cannot be told, so heirs can spend them sooner than the holder agreed | the button is on; Continue stays off until the holder types T-AC-22 (open), ticks T-VM-43, which names the moved coins' opening (VM-2: `h`, `h` or the calendar date, or the calendar date), or T-VM-55, the worst case, when that opening cannot be told (inside the lead), or does both: types T-AC-22 and ticks T-VM-43 (takes deposits or later with T-VM-19e / T-VM-19h, or the unknown-opening block) or T-VM-55 (the cannot-tell block); `accept_deadline` true only for open and inside the lead, only then; Build re-reads the block and clears the acknowledgement when it changed | vm_open_epoch_typed_confirm, vm_inside_lead_tick_names_after_height, vm_sooner_all_tick_names_after_height, vm_sooner_some_tick_names_after_height, vm_unknown_label_confirm, vm_unknown_label_no_epoch_date_confirm, vm_unknown_date_confirm, vm_later_no_block, vm_build_kind_changed, vm_inside_lead_calendar_forms, vm_calendar_wallet_unknown_block, vm_variant_calendar_hv_none, vm_open_no_date_text, vm_inside_lead_no_date_text, vm_cannot_tell_block |
| F6 | the chain moves between step 1 and Continue (an epoch opens, coins confirm or are spent) | Build reads the tip, d(k) and o(k) again and the move set again before any hand-out; a changed set or block stops with T-AC-33 | vm_build_kind_changed, vm_build_d_refused, vm_build_set_changed |
| F7 | the fee eats the coins, or leaves dust | step 1's estimate turns Continue off with T-VM-32 when it is at or above the amount; Core refuses an output too small after the fee (R9, shown verbatim) | vm_fee_estimate_blocks_continue, vm_core_refusal_shown |
| F8 | unconfirmed variant coins left behind unnoticed | T-VM-15 on the notice and on step 1; they stay counted in the variant and the notice stays | vm_notice_unconfirmed_line, vm_after_partial_move |
| F9 | a PSBT is built twice and both are signed | only one can confirm (same inputs); T-VM-37 says so once SP-12 lands | vm_note_texts (owed-to SP-12) |
| F10 | a signer cannot sign (variant policy not registered) and the holder thinks the coins moved | T-VM-21 says the signer needs the variant's policy; T-VM-22 and T-AC-16 say nothing moves until it is sent and confirms; the notice stays until a read sees the spend; the fold shows the variant's descriptor to register | vm_box_lines, vm_policy_fold_shown, vm_policy_fold_equals_export |
| F11 | the holder is led to type seed phrases into this computer | no move-in step asks for or reads a seed phrase, plate or key; the descriptors are already watched (VM-2, VM-8) | vm_no_seed_prompt |
| F12 | a taproot or non-`wsh` variant built with a wrong fee | the button is off with the built taproot or no-any-time text | vm_button_off_taproot |
| F13 | the notice names a wrong amount or wait | amounts come from the read's counted outputs by descriptor; waits from the variant's own label; the T-VM-11 clause "before any coins here" only when it is true (VM-4 case (c)); the Before caption is never "Open to your heirs now" by epoch e's kind (VM-6 item 3) | vm_step1_picture, vm_notice_board_text, vm_notice_main_opens_first |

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
| T-VM-16 | withdrawn | (was the off-button reason for an open epoch; STOP-VM-1 ruled (b); id not reused) | withdrawn |
| T-VM-17 | withdrawn | (was the off-button reason inside the lead; id not reused) | withdrawn |
| T-VM-18 | button off, nothing confirmed | <VSHORT> holds no confirmed coins to move yet. | PROPOSED, from VariantsRuledV3 L589 "Variant 4 holds no coins to move." |
| T-VM-19a | step 1 lead, wait wallet with a date | The <VCONF> in <VNAME> moves into this Main wallet. After it, those coins wait this wallet's <MWAIT>, or until <E>'s date if that comes first | board D5 L98 |
| T-VM-19b | step 1 lead, wait wallet without a date | The <VCONF> in <VNAME> moves into this Main wallet. After it, those coins wait this wallet's <MWAIT> | PROPOSED, from D5 L98 |
| T-VM-19c | step 1 lead, date wallet | The <VCONF> in <VNAME> moves into this Main wallet. After it, those coins open to your heirs with this wallet's coins | PROPOSED, from D5 L98 |
| T-VM-19i | lead ending, same opening | : they open to your heirs no sooner than they do now, at <WHEN h>. | PROPOSED (rw#189 s1 I-2; under the mr-gui speed ruling) |
| T-VM-19d | lead ending, later | : they open to your heirs later than they do now. | board D5 L98 |
| T-VM-19e | lead ending, all sooner | : they open to your heirs sooner than they do now. | PROPOSED (replaces "no later than"; review r1 I-2) |
| T-VM-19f | step 1 lead, open epoch | The <VCONF> in <VNAME> moves into this Main wallet. <E> has opened to your heirs, so they can spend these coins as soon as the move confirms. | PROPOSED (review r1 I-1 item 9) |
| T-VM-19g | lead ending, inside the lead | : they open to your heirs <AFTER WHEN>. | PROPOSED (review r1 I-1 item 9; r2 I-2) |
| T-VM-19h | lead ending, some sooner | : some of them open to your heirs sooner than they do now, at <WHEN h>. | PROPOSED (review r1 I-2) |
| T-VM-20 | box line 1 | When you continue, Refugium saves this transaction as an unsigned PSBT file. This computer's wallet needs <VSHORT>'s descriptor to spend these coins: Refugium added it from your seed phrases and Refugium plate when it set up this wallet. Sign the PSBT on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version. | board D5 L117 (VM-12 item 4) |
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
| T-VM-36 | saved-PSBT note heading (built with SP-12) | You saved a PSBT that moves <AMOUNT> from <VSHORT> into this wallet | PROPOSED, from T-PN-03 |
| T-VM-37 | saved-PSBT note body (built with SP-12) | Until it is signed and sent, and its transaction confirms, these coins stay in <VSHORT>. Once it confirms, they show in this wallet. A PSBT you build before this one confirms spends the same coins: only one of them can confirm. | PROPOSED, from T-PN-05 |
| T-VM-38 | open block heading | <E> has opened to your heirs: they can spend these coins as soon as this move confirms | PROPOSED (review r1 I-1 item 9) |
| T-VM-39 | open block body | <E> opened to your heirs at <EPOCH WHEN>. Moved into this wallet, these coins are under that date: your heirs can spend them as soon as the move confirms<, while in <VSHORT> they open at <WHEN hv>>. | PROPOSED; the bracketed clause only when `hv` is a number above `blocks`; calendar and both-dates forms as T-AC-35/T-AC-39's first sentence; not T-AC-18's "before and after the refresh confirms" (before the move confirms the coins are still in the variant) |
| T-VM-39n | open block body, epoch e has no date to name | Moved into this wallet, your heirs can spend these coins as soon as the move confirms<, while in <VSHORT> they open at <WHEN hv>>. | PROPOSED (r2 I-3); the bracketed clause as T-VM-39 |
| T-VM-40 | field label, open, sooner and unknown-opening blocks (T-VM-48) and cannot-tell blocks (T-VM-53) | To move them anyway, type this sentence: | PROPOSED |
| T-VM-41 | inside-lead block heading | These coins open to your heirs <AFTER WHEN>, once moved into <E> | PROPOSED |
| T-VM-42 | inside-lead block body | <E SENTENCE> Moved into this wallet, these coins open to your heirs <AFTER WHEN><, sooner than in <VSHORT>, at <WHEN hv>>. | PROPOSED; `<E SENTENCE>` is the built inside-lead body's first sentence for M's dates, up to "whatever the wait." (`block.rs@df590a4a:L99`, `:L115`, `:L125`); the bracketed clause only when `hv` and `h` are numbers and `hv` is above `h` |
| T-VM-42n | inside-lead block body, epoch e has no date to name | Moved into this wallet, these coins open to your heirs <AFTER WHEN><, sooner than in <VSHORT>, at <WHEN hv>>. | PROPOSED (r2 I-3); the bracketed clause as T-VM-42 |
| T-VM-43 | tick box, inside-lead, sooner and unknown-opening blocks | K1: I know my heir can spend this from <H>, <DAYS> from now. K2: I know my heir can spend this from <H> or <DATE>, whichever comes first. K3: I know my heir can spend this from <DATE>. | the built T-AC-28, T-AC-42 and T-AC-38 forms (`block.rs@df590a4a:L104`, `:L129`, `:L117`) with the moved coins' opening (VM-2), never epoch e's date alone |
| T-VM-44 | sooner block heading | These coins open to your heirs sooner once moved into <E>: from <H>, <DAYS> from now | PROPOSED (Brian 2026-11-22 follow-up (2)) |
| T-VM-45 | sooner block body | In <VSHORT> <OPENS>. Moved into this wallet, they all open to your heirs at <WHEN h>, so some or all of them open sooner than they do now. | PROPOSED; `<OPENS>` is "these coins open to your heirs at <WHEN hv>" when `hv` equals `hy`, else "your oldest coin opens to your heirs at <WHEN hv> and your newest at <WHEN hy>" |
| T-VM-48 | unknown-opening block heading | Moved into <E>, these coins open to your heirs <AFTER WHEN>, which may be sooner than they do now | PROPOSED (STOP-VM-2, STOP-VM-3 RULED (a); r2 I-1, I-2) |
| T-VM-49a | unknown-opening block body, `hv` or `hy` unknown | Refugium cannot tell when the coins in <VSHORT> open to your heirs, so it cannot tell whether this move opens them sooner. Moved into this wallet, these coins open to your heirs <AFTER WHEN>. | PROPOSED |
| T-VM-49b | unknown-opening block body, `hv` and `hy` known (a calendar date) | Refugium cannot turn <E>'s date into a block height, so it cannot tell whether this move opens these coins sooner. In <VSHORT> <OPENS>. Moved into this wallet, these coins open to your heirs <AFTER WHEN>. | PROPOSED; `<OPENS>` as T-VM-45 |
| T-VM-50 | withdrawn | (merged into T-VM-43, T-VM-48 and T-VM-49a by the moved coins' opening, r2 I-1, I-2; id not reused) | withdrawn |
| T-VM-51 | withdrawn | (merged into T-VM-43, T-VM-48 and T-VM-49a by the moved coins' opening, r2 I-1, I-2; id not reused) | withdrawn |
| T-VM-52 | withdrawn | (merged into T-VM-43, T-VM-48 and T-VM-49a by the moved coins' opening, r2 I-1, I-2; id not reused) | withdrawn |
| T-VM-53 | cannot-tell block heading | Refugium cannot tell when these coins open to your heirs once moved into <E>: your heirs may be able to spend them as soon as the move confirms | PROPOSED (STOP-VM-4) |
| T-VM-54 | cannot-tell block body | This wallet's locks do not give Refugium a block height or a date for when its coins open to your heirs, so it cannot tell whether this move opens these coins sooner. Take it that your heirs may be able to spend them as soon as the move confirms. | PROPOSED (STOP-VM-4) |
| T-VM-55 | tick box, cannot-tell block | I know my heir may be able to spend this as soon as the move confirms. | PROPOSED (STOP-VM-4), from T-AC-22 |
| T-VM-56 | After caption, K4 | Refugium cannot tell when these coins open to your heirs. | PROPOSED (r3 I-1) |
| T-VM-46 | Show details row 1 label | Receive descriptor of <VSHORT> | PROPOSED (Brian 2026-11-22 follow-up (3)) |
| T-VM-47 | Show details row 2 label | Label of <VSHORT> | PROPOSED (Brian 2026-11-22 follow-up (3)) |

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
4. T-VM-20 is the board line with the tense ruled by Brian 2026-11-25 (past tense). Its "Refugium added it from your seed phrases and Refugium plate when it set up this wallet"
   is true of Restore's watch step, which imported the variant's descriptors; the move-in itself asks for and reads
   nothing secret (VM-8, F11). Listed for WORDING_REVIEW (VM-17 Q-1, ruled).
5. Amounts carry the unit and 8 decimals (`sbtc`, ruled sBTC with 8 decimals); the boards' "0.37" is illustration.
6. The Details height uses the built separator " · " (rw#167's Move form), not the board's ", ".
7. The decoded-PSBT check (VM-7 step 6) and the move-set check before the hand-out (VM-7 step 3) are new against
   SP-11's Refresh job: a funds path that spends coins the holder cannot see in any list gets both.

## VM-13 Errata to SPEC_screens_plan.md and SPEC_grid.md (applied with the build)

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

- **E-VM-5** `design/SPEC_grid.md@df590a4a:L322-324` (Brian's 11-19 words; Brian 2026-11-22 follow-up (1) took these
  replacements): T-GR-117 and T-GR-119 replace "; a future version of Refugium Wallet can move them." with "; on <W>'s
  screen, Move them into this wallet moves them into its Main wallet, where your heirs can still spend them."
  (T-GR-119: "on each wallet's screen"). T-GR-118 replaces "; a future version of Refugium Wallet can move it." with
  "; once it confirms, Move them into this wallet on <W>'s screen can move it." Reason: the shipped control now moves
  these coins (STOP-VM-1 ruled (b)), so "a future version can move them" is false.

## VM-14 Tests that change

- E-VM-5 changes these existing rows to the new words: `crates/refugium-view/tests/grid.rs@df590a4a:L2198`, `:L2577`,
  the T-GR-118 rows (`grid.rs@df590a4a:L2585` and any other that prints it), and
  `crates/refugium-view/src/dashboard/grid/texts.rs@df590a4a:L125`, `:L129` (T-GR-118's const), `:L133`.
- No other test: the built wallet-screen and action tests construct no variant-holding wallet screen with an
  expectation of no notice. No test pins T-SD-05 (`git grep -n "stays where it is" crates/*/tests` prints nothing at
  df590a4a). The build runs the full suite; any test that breaks is listed in the build report with its new expected
  value.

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
| vm_open_epoch_typed_confirm | VM-6 item 8 (open), VM-7 step 4, F5 | e = 0 open, d(k) = 2 | button on; step 1 shows T-VM-19f, T-VM-38, T-VM-39, T-VM-40, T-AC-22; Continue off with T-AC-25; typing "  i KNOW my heir  can spend this immediately " turns it on with T-AC-24; Build passes `accept_deadline` true |
| vm_inside_lead_tick_names_after_height | VM-6 item 8 (inside the lead), F5 | e = 1 inside the lead, d(k) = 2, Main wait 52,560, E's date 20,000 blocks ahead; a second case with a Main wait of 4,320 and E's date 20,000 ahead | the tick reads "I know my heir can spend this from block <tip+20,000>, <DAYS> from now."; second case names block <tip+1+4,320>; Continue off with T-AC-29 until ticked; `accept_deadline` true |
| vm_dk_none_kinds | VM-6 item 8, VM-2 kinds | d(k) none, o(k) = 1 | e = 0 gets the open block, e = 1 the inside-lead block; the button is on |
| vm_deposits_no_block | VM-6 item 8 | e = d(k), variant wait 26,280 with a coin of 2 confirmations, Main wait 52,560 (the move opens later: T-VM-19d) | no block; Continue on with the fee accepted; `accept_deadline` false |
| vm_sooner_all_tick_names_after_height | VM-6 items 1 and 8, T-VM-19e, T-VM-44, T-VM-45, F5 | e = d(k), variant (0, 1, 1) wait 105,120 with a coin of 1 confirmation (`hv` = `hy` = tip+105,120), Main wait 52,560, E's date far ahead | lead ends T-VM-19e; block T-VM-44, T-VM-45 (the "these coins open ... at" form), tick "I know my heir can spend this from block <tip+1+52,560>, <DAYS> from now."; the block also shows T-VM-40 and T-AC-22 with an empty field; Continue off with T-AC-25; typing the sentence turns T-AC-25 into T-AC-24 and Continue stays off with T-AC-29; ticking with the field empty again leaves Continue off with T-AC-25; field matched and box ticked turns Continue on; `accept_deadline` false |
| vm_sooner_some_tick_names_after_height | VM-6 items 1 and 8, T-VM-19h, T-VM-45, F5 | variant (0, 1, 1) wait 26,280, coin A with 20,000 confirmations (`hv` = tip+6,281) and coin B with 1 (`hy` = tip+26,280), wallet (0, 1) takes deposits, wait 52,560, epoch date at tip+26,000 (so `h` = tip+26,000, above `hv`, below `hy`) | lead ends T-VM-19h "at <WHEN h>"; block T-VM-44, T-VM-45 (the "oldest ... newest" form); the block shows T-VM-40, T-AC-22 and the field; the tick names block tip+26,000; Continue off until BOTH the field matches (T-AC-25 first) and the box is ticked (T-AC-29); on when both hold |
| vm_unknown_label_confirm | VM-6 items 1 and 8 (unknown source: variant label not readable), T-VM-48, T-VM-49a, T-VM-43, F5 | e = d(k), wallet (0, 1) a wait wallet, wait 52,560, epoch date at tip+30,000; variant (0, 1, 1) whose label has a heir path with a seconds wait and a path ending ` any time`, one coin of 2 confirmations (`hv` and `hy` none); a second case with the epoch date at tip+300,000 | button on (no VM-5 reason); lead T-VM-19a ending in a full stop (no T-VM-19d, e, g or h); block T-VM-48 naming "at block <tip+30,000>, <DAYS> from now", body T-VM-49a, T-VM-40, T-AC-22, the field, and the tick T-VM-43 "I know my heir can spend this from block <tip+30,000>, <DAYS> from now."; Continue off with T-AC-25; field matched and box unticked: off with T-AC-29; box ticked and field empty: off with T-AC-25; both: on; Build passes `accept_deadline` false; second case: T-VM-48, T-VM-49a and the tick name block <tip+1+52,560>, not the epoch date |
| vm_unknown_label_no_epoch_date_confirm | VM-6 items 1 and 8 (unknown source: variant label not readable, epoch e has no date), T-VM-19b, T-VM-48, T-VM-49a, T-VM-43, F5 | e = d(k), wallet (0, 1) a wait wallet, wait 52,560, no epoch date and no calendar date; variant (0, 1, 1) whose label has a heir path with a seconds wait and a path ending ` any time`, one coin of 2 confirmations (`hv` and `hy` none, `h` = tip+1+52,560) | button on (no VM-5 reason); lead T-VM-19b ending in a full stop after the wait (no T-VM-19d, e, g or h); block T-VM-48, body T-VM-49a, T-VM-40, T-AC-22, the field, and the tick T-VM-43 "I know my heir can spend this from block <tip+1+52,560>, <DAYS> from now."; Continue off with T-AC-25; field matched and box unticked: off with T-AC-29; box ticked and field empty: off with T-AC-25; both: on; Build passes `accept_deadline` false |
| vm_unknown_date_confirm | VM-6 items 1 and 8 (unknown source: date wallet whose date is not a height), T-VM-48, T-VM-49b, T-VM-43 (K3), F5 | e = d(k), wallet (0, 1) a date wallet with a calendar date 2040-01-01 and no height; variant (0, 1, 1) wait 26,280, coin of 2 confirmations (`hv` = `hy` = tip+26,279, `h` none) | button on; lead T-VM-19c ending in a full stop; block T-VM-48 "Moved into Epoch I, these coins open to your heirs on 2040-01-01, which may be sooner than they do now", body T-VM-49b with `<OPENS>` "these coins open to your heirs at <WHEN hv>", T-VM-40, T-AC-22, the field, and the tick T-VM-43 "I know my heir can spend this from 2040-01-01."; Continue off with T-AC-25 until the field matches, then T-AC-29 until the box is ticked; both: on; `accept_deadline` false |
| vm_later_no_block | VM-6 items 1 and 8, T-VM-19d | the same fixture as the row above with the epoch date at tip+40,000 (`h` = tip+40,000, at or above `hy`) | lead ends T-VM-19d; no block |
| vm_inside_lead_calendar_forms | VM-2 K2, K3; VM-6 items 1 and 8 (inside the lead); T-VM-19g, T-VM-41, T-VM-42, T-VM-43; F5 | e = 1 inside the lead, d(k) = 2; wallet (0, 1) label (1) `@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2030-03-01` (`h` = tip+1+52,560); (2) `@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height <tip+30,000>; @1 from 2040-01-01` (`h` = tip+30,000); (3) `@0 any time; @1 from 2040-01-01` (`h` none) | (1) lead ends ": they open to your heirs at block <tip+1+52,560>, <DAYS> from now, or on 2030-03-01, whichever comes first."; T-VM-41 names the same; T-VM-42 begins "Epoch I opens to your heirs on 2030-03-01, whatever the wait."; tick "I know my heir can spend this from block <tip+1+52,560> or 2030-03-01, whichever comes first."; (2) tick "I know my heir can spend this from block <tip+30,000> or 2040-01-01, whichever comes first."; (3) lead ends ": they open to your heirs on 2040-01-01."; tick "I know my heir can spend this from 2040-01-01."; each: Continue off with T-AC-29 until ticked; `accept_deadline` true |
| vm_calendar_wallet_unknown_block | VM-6 items 1 and 8, T-VM-48, T-VM-49b, T-VM-43 (K2), F5 | e = d(k); wallet (0, 1) `@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2030-03-01`; variant (0, 1, 1) wait 26,280, coin of 2 confirmations (`hy` = tip+26,279; by heights alone `h` >= `hy` would give T-VM-19d and no block) | lead T-VM-19a ending in a full stop; block T-VM-48 "Moved into Epoch I, these coins open to your heirs at block <tip+1+52,560>, <DAYS> from now, or on 2030-03-01, whichever comes first, which may be sooner than they do now", body T-VM-49b, T-VM-40, T-AC-22, the field, tick "I know my heir can spend this from block <tip+1+52,560> or 2030-03-01, whichever comes first."; Continue off with T-AC-25, then T-AC-29; both: on; `accept_deadline` false |
| vm_variant_calendar_hv_none | VM-2 `hv`, VM-4 (d), VM-6 items 1 and 8 | e = d(k); wallet (0, 1) wait 52,560, no date; variant (0, 1, 1) `@0 any time; @1 each UTXO's confirmation + 26,280 blocks; @1 from 2030-03-01`, coin of 2 confirmations (the built `wallet_open_height` answers tip+26,279) | notice body T-VM-14, not T-VM-11; lead T-VM-19b ending in a full stop; block T-VM-48 naming "at block <tip+1+52,560>, <DAYS> from now", body T-VM-49a, tick T-VM-43 (K1) |
| vm_open_no_date_text | VM-6 item 8 (open), T-VM-39n | e = 0 open, d(k) = 2; wallet (0, 0) `@0 any time; @1 each UTXO's confirmation + 52,560 blocks`; variant wait 26,280, coin of 2 confirmations; a second case where wallet (0, 0)'s label is not read | T-VM-38; body "Moved into this wallet, your heirs can spend these coins as soon as the move confirms, while in Variant 1 they open at <WHEN tip+26,279>."; no T-VM-39; T-VM-40, T-AC-22, the field; second case the same |
| vm_inside_lead_no_date_text | VM-6 item 8 (inside the lead), T-VM-42n | e = 1 inside the lead, d(k) none, o(k) = 1; wallet (0, 1) `@0 any time; @1 each UTXO's confirmation + 52,560 blocks`; variant wait 26,280, coin of 2 confirmations | T-VM-41 "These coins open to your heirs at block <tip+1+52,560>, <DAYS> from now, once moved into Epoch I"; body "Moved into this wallet, these coins open to your heirs at block <tip+1+52,560>, <DAYS> from now." (no bracket: `hv` below `h`); tick T-VM-43 (K1) |
| vm_cannot_tell_block | VM-2 K4, VM-5, VM-6 items 1 and 8, T-VM-53, T-VM-54, T-VM-55, F5 (STOP-VM-4) | e = d(k); variant wait 26,280, coin of 2 confirmations; wallet (0, 1) label (1) `@0 any time; @1 each UTXO's confirmation + 172,800 seconds`; (2) `@0 any time; @1 each UTXO's confirmation + 172,800 seconds; @1 from height <tip+30,000>`; (3) `@0 any time; @1 from 2033-05-18 and each UTXO's confirmation + 52,560 blocks`; (4) a label `read_label` does not read; (5) case (1) with e = 1 inside the lead, d(k) = 2; (6) case (1) with a no-wait variant | (1)-(4): button on (no VM-5 reason); lead T-VM-19c ((3): T-VM-19b) ending in a full stop; block T-VM-53, T-VM-54, T-VM-40, T-AC-22, the field, tick "I know my heir may be able to spend this as soon as the move confirms."; no text of the block names a block or a date; Continue off with T-AC-25, then T-AC-29; both: on; `accept_deadline` false; the After caption is T-VM-56, never `Full wait again` or a block; no T-VM-29 row; (5) T-VM-53, T-VM-54, the tick T-VM-55 and no field; Continue off with T-AC-29 until ticked; `accept_deadline` true; (6) lead T-VM-19c then T-VM-19d; no block |
| vm_build_d_refused | VM-7 step 2, VM-5 orders 2, 3 | at Continue d(k) is refused; then o(k) refused with e < d(k) | no `api::address` call; wallet (k, e) shows with the button off and T-WS-19 (then mr's panel) |
| vm_button_off_o_refused | VM-5 order 3 | e < d(k), o(k) refused | off with mr's panel's text; no block drawn |
| vm_button_off_taproot | VM-5 orders 5, 6 | variant receive descriptor `tr(`; then `wsh(` with no any-time part | off with the built taproot text; then with the built no-any-time text |
| vm_button_order | VM-5 | a job runs and a `tr(` variant | off with the running job's line (order 1 wins) |
| vm_step1_picture | VM-6 item 3 | as row 1, fee not typed; plus a second case: epoch e open, variant label with the wait and no `from height` part, coin with 2 confirmations | Before head "Before, in Variant 1", caption "Opens in <wait_text(hv - blocks)>"; Into "Into" / "Main wallet" / "Epoch I" / "0.35000000 + 0.02000000 sBTC"; After head "After, in the Main wallet", caption the built after_line for wallet (0, 1); second case: caption "Opens in <wait_text(hv - blocks)>", not "Open to your heirs now" (`src_kind` None) |
| vm_step1_details | VM-6 item 5 | as row 1, fee estimate 1,000 sat | rows in order: "Coins moved, from Variant 1, 26,280-block wait (164 to 201 days)" 0.02000000 sBTC; "Network fee, paid from these coins" "about 0.00001000 sBTC"; "Arrives in the Main wallet" "0.02000000 sBTC minus about 0.00001000 sBTC"; "Their new wait ends" "block <h> · about <date>"; "After this, the Epoch I cell" "follows the Main wallet: <LEFT> left, no stack marks" |
| vm_step1_details_no_cell_row | VM-6 item 5 | a second variant with coins | no "After this, the Epoch I cell" row |
| vm_step1_lead_cases | T-VM-19a to h | (1) wait wallet with an epoch date, variant wait 26,280, coin of 2 confirmations; (2) wait wallet without a date, same variant; (3) a date wallet whose epoch date is a height, a no-wait variant; (4) wait wallet with an epoch date, a variant with a 105,120 wait and a coin of 1 confirmation; (5) the A/B fixture of vm_sooner_some_tick_names_after_height; (6) epoch e open; (7) epoch e inside the lead | (1) T-VM-19a + T-VM-19d; (2) T-VM-19b + T-VM-19d; (3) T-VM-19c + T-VM-19d; (4) T-VM-19a + T-VM-19e; (5) T-VM-19a + T-VM-19h; (6) T-VM-19f alone; (7) T-VM-19a + T-VM-19g |
| vm_box_lines | VM-6 item 7, F10 | as row 1 | the box lines in order T-VM-20, T-VM-21, (the fold, closed) T-AC-15 with V's any-time paths, T-VM-22, T-AC-16, `<VSHORT>` "Variant 1" |
| vm_policy_fold_shown | VM-6 item 7 (Brian follow-up (3)) | as row 1, the fold pressed open | the fold sits directly under T-VM-21, closed on open of step 1; opened it shows T-VM-46 "Receive descriptor of Variant 1" with the descriptor and its `#` checksum, and T-VM-47 "Label of Variant 1" with the label |
| vm_policy_fold_equals_export | VM-6 item 7 | the kept export of the fixture card, for (k, e, s) = (0, 1, 1) | the fold's descriptor string equals the export's `WatchDescriptor` descriptor whose label begins `member (1, 1) ` and ends `shape 0 (id ...)`, and the fold's label equals that entry's label, character for character |
| vm_fee_estimate_blocks_continue | VM-6 items 6, 9, F7 | variant 2,000 sat, estimate 2,000 sat | T-VM-32 shows; Continue off with T-VM-33 |
| vm_build_call_exact | VM-7, F1 to F4 | scripted Core: variant outputs A, B confirmed, C unconfirmed; Main wallet output M confirmed; a second variant's output V2 | `walletcreatefundedpsbt` inputs exactly {A, B}; outputs `[{<wallet (0, 1)'s next receive address>: A+B}]`; `add_inputs` false; `subtractFeeFromOutputs` [0]; no `changeAddress`; `api::address` got epoch 1, slot 0, shape 0, change false, accept_deadline false; no `getaddressinfo` call |
| vm_build_set_changed | VM-7 step 3, F6 | step 1 drawn for {A, B}; at Continue `listunspent` gives {A} | no `api::address` call; step 1 redrawn for {A}; T-AC-33 under the buttons |
| vm_build_empty_set | VM-7 step 3 | at Continue the variant has no confirmed output | no `api::address` call; T-VM-34 under the buttons |
| vm_build_kind_changed | VM-7 step 2, F6 | step 1 drawn with e taking deposits (no block); at Continue d(k) moved past e | no `api::address` call; step 1 redrawn with the inside-lead block, box unticked, T-AC-33 under the buttons |
| vm_build_decoded_mismatch_stops | VM-7 step 6, F3, F4 | scripted `decodepsbt` with a second output | no PSBT kept; step 1 with T-VM-35 |
| vm_core_refusal_shown | VM-7, F7 | `walletcreatefundedpsbt` replies -4 "The transaction amount is too small to pay the fee" | step 1 shows "Bitcoin Core refused: The transaction amount is too small to pay the fee" |
| vm_note_texts (owed-to SP-12: not in this build's RED set; goes GREEN with SP-12's note store) | VM-8, F9 | a saved move-in PSBT of 2,000,000 sat | the wallet screen's note: T-VM-36 "You saved a PSBT that moves 0.02000000 sBTC from Variant 1 into this wallet", T-VM-37 |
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
| VM-5 orders 1 to 7 | vm_button_order, vm_build_d_refused, vm_button_off_o_refused, vm_notice_unconfirmed_only, vm_button_off_taproot; orders 1, 2 and 7 also by the built rows of SP-8 (the same predicates); the K4 case keeps it on: vm_cannot_tell_block |
| VM-6 item 8, the acknowledgement blocks | vm_open_epoch_typed_confirm, vm_inside_lead_tick_names_after_height, vm_dk_none_kinds, vm_deposits_no_block, vm_sooner_all_tick_names_after_height, vm_sooner_some_tick_names_after_height, vm_unknown_label_confirm, vm_unknown_label_no_epoch_date_confirm, vm_unknown_date_confirm, vm_later_no_block, vm_inside_lead_calendar_forms, vm_calendar_wallet_unknown_block, vm_variant_calendar_hv_none, vm_open_no_date_text, vm_inside_lead_no_date_text, vm_cannot_tell_block |
| VM-6 item 7, the policy fold | vm_policy_fold_shown, vm_policy_fold_equals_export |
| VM-13 E-VM-5, VM-14 | the changed grid rows listed in VM-14 |
| VM-6 lead | vm_step1_lead_cases |
| VM-6 picture (src_kind None) | vm_step1_picture |
| VM-6 Details | vm_step1_details, vm_step1_details_no_cell_row |
| VM-6 fee and Continue | vm_fee_estimate_blocks_continue |
| VM-6 box | vm_box_lines |
| VM-6 crumb, Cancel, Esc | vm_gui_button_opens_step1 |
| VM-7 steps 1 to 6 | vm_build_kind_changed, vm_build_d_refused, vm_build_set_changed, vm_build_empty_set, vm_build_call_exact, vm_build_decoded_mismatch_stops, vm_core_refusal_shown, vm_regtest_move_in |
| VM-8 step 2 and the note | vm_note_texts (owed-to SP-12); step 2 lines by SP-11's built rows |
| VM-9 after | vm_after_partial_move, vm_after_move_read |
| VM-10 F1 to F13 | as VM-10's rows column |

## VM-17 STOPs and questions

### STOP-VM-1 (funds) RULED (b), Brian 2026-11-22 (changed from (a)): move-in when wallet (k, e)'s epoch is open, inside the lead, or d(k) is none

The button stays on in those epochs; the holder confirms with Refresh's typed sentence (open) or one tick box (inside
the lead), accepting the earlier opening; no redirect to the depositing epoch (VM-1, VM-6 item 8, VM-7 step 4, F5,
`C:memory/variant-move-in-open-epoch-off-2026-11-22.md`). Brian's follow-up (2) extends the same gate to any move that
opens a coin sooner in an epoch that takes deposits (T-VM-19e, T-VM-19h), as BOTH the typed sentence and a tick box
(Brian's option text "the same typed sentence + tick box"). Options (a) off and (c) a redirect are superseded.

### STOP-VM-2 (funds) RULED (a), Brian 2026-11-22: a sooner-opening check that cannot be made

In an epoch that takes deposits or later, VM-6 item 8's sooner block needs `hv`, `hy` and `h` as numbers. When one is
unknown (a variant label the reading rule cannot turn into an opening, or a date wallet whose date is not a height),
the spec cannot tell whether the move opens a coin sooner. RULED (a): the button stays on and the move-in shows the
confirm block naming epoch e's date as the opening: VM-6 item 1 (the lead's full stop), VM-6 item 8 (the
unknown-opening block: T-VM-48, T-VM-49a or T-VM-49b, T-VM-40, T-AC-22 and the field, the tick T-VM-50), VM-7 step 2,
rows `vm_unknown_label_confirm` and `vm_unknown_date_confirm`. Architect r2 (2026-11-22): the block names the moved coins' opening (VM-2), which is epoch e's date when that comes first; the date alone named a later opening than the real one for a wait that ends first (review r2 I-1), a seconds wait and a calendar date (r2 I-2), so T-VM-50 is withdrawn into T-VM-43. Options (b) button off and (c) no block are superseded.

### STOP-VM-3 (funds) RULED (a), Brian 2026-11-22: the unknown-opening block when epoch e has no date

STOP-VM-2's block names epoch e's date. A wait wallet (k, e) with no epoch date and an unknown `hv` or `hy` (a variant
label that cannot be read) has no date to name. RULED (a): the button stays on and the block names `h`, the end of the
new wait (the moved coins' real new opening), with the tick in T-VM-43's form: VM-6 item 1 (the lead's full stop after
`<MWAIT>`), VM-6 item 8 (T-VM-51, T-VM-52, T-VM-40, T-AC-22 and the field, the tick T-VM-43), row
`vm_unknown_label_no_epoch_date_confirm`. Options (b) button off and (c) no block are superseded
(`C:memory/variant-move-in-open-epoch-off-2026-11-22.md`, last paragraph). Architect r2: T-VM-51 and T-VM-52 are merged into T-VM-48 and T-VM-49a (same words for K1).

### STOP-VM-4 (funds) RULED, architect 2026-11-22 (Brian's standing delegation, `C:briefs/architect-standing.md`): coins moved into a wallet whose opening Refugium cannot tell

Wallet (k, e)'s moved coins' opening is K4 (VM-2: its label is not read, a seconds wait, a calendar floor, or no height and no calendar date), so no block or date can be named. RULED as STOP-VM-2 and STOP-VM-3 were: the button stays on and the holder confirms; the cannot-tell block names the worst case, that heirs may be able to spend the coins as soon as the move confirms (T-VM-53, T-VM-54, T-VM-55). An epoch that takes deposits or later: T-AC-22 and the tick, BOTH; inside the lead: the tick alone; a no-wait variant: no block. Rejected: the button off (review r2 I-3's T-VM-53), and no block. Row `vm_cannot_tell_block`. No STOP remains.

### Q-1 (wording, RULED) T-VM-20's "Refugium added it from your seed phrases and Refugium plate when it set up this wallet"

RULED by Brian 2026-11-25: the past tense, exact text "Refugium added it from your seed phrases and Refugium plate when
it set up this wallet" (the board's present-tense "adds it" is replaced). The move-in asks for and reads no seed phrase
(VM-8, F11); the descriptor was added by Restore's watch step, and the present tense read as a request to enter seeds.

## VM-18 Not in this spec

- The variant stack, a variant's own screen, its Receive, Refresh and Move forward (VariantsRuledV3): a later version.
- Moving a variant's coins to another epoch: a later version.
- The grid's marks and banners: SPEC_grid, built; only their last words change, by E-VM-5 (VM-13).
