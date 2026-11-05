# W-14 Stage 2: staging note

Source: the W-14 Stage 2 GUI walk (coordinator `handoffs/w14s2-gui-walk.md`,
W1-W100). Each item's class, status, decision and stage is in
`design/W14S2_LEDGER.tsv`; `scripts/w14s2-ledger-check.sh <walk>` checks it
mechanically (its header says what it does not check). This note sets the
stages a later spec/plan pair will follow. It contains no spec text.

Abbreviations: **rw** = refugium-wallet `design/SPEC_ui_refugium_wallet.md`;
**mr** = mnemonic-refugium `design/SPEC_refugium_mr1.md`; **manual** =
mnemonic-toolkit `docs/manual/src/40-cli-reference/45-mr.md`.

Out of scope: work already landed (the glossary, mr#136; the gift
excision, mr §14). In flight, not landed: the FIXED excision, which makes
every refuge ETERNAL (mr#142 spec, #144 plan, #146 build; toolkit#139; all
open, and mr master still has `--accept-creator-cannot-spend`). Presets are parked as they are (W71); the ledger
gives preset-only rows the stage `parked`.

## Order

**S1 goes first.** It lands the open mr#142/#144/#146 stack and toolkit#139,
then bumps rw's mr-codec pin. It depends on nothing else in this walk, and
every later stage assumes it (S4's wizard never offers a creator-cannot-
spend refuge). Removing a flag before S2-S6 add surface keeps the flag
removal small. **S2 comes second**: S3 and S4 both show numbers and
reminders that S2's rules define. S3 and S4 can then run in parallel
(different screens of one repo); S5 and S6 follow S4.

## Stages

### S1: land the open FIXED-excision stack, then bump rw's mr-codec pin

- **Goal:** land mr#142 (spec), #144 (plan), #146 (build) and toolkit#139,
  in that order. They make `mr create` and `mr upgrade` refuse any refuge
  the creator cannot spend from, with no override (the flag is dropped; a
  run given it exits 2), and the why tells the holder to sweep to a cheaper
  wallet instead. Then refugium-wallet bumps its mr-codec rev pin
  (Cargo.lock).
- **Repos and sections:** mnemonic-refugium (the stack above; mr master
  today still has `--accept-creator-cannot-spend`); mnemonic-toolkit
  (toolkit#139, the manual); refugium-wallet (the pin only). rw has no
  consent for the flag, so there is no mr-gui consent to remove.
- **W items:** W54 (supersedes W52, W53).
- **Depends on:** nothing. U1 is ruled (below).
- **Holder can use it once it ships:** yes. It is a guard on today's
  `create`.

### S2: unlock-order and epoch rules (mr policy, no GUI)

- **Goal:** mr knows the walk's multi-path refuge rules, so every later
  screen only shows what mr has decided. Those rules are: an emergency
  path older() before the primary heir's older() before the secondary
  heir's after() AND older(65535), an order that holds on every UTXO and
  across an epoch move; the month-11 boundary; and the next-epoch
  receive/change default.
- **What exists already (not re-planned):** mr already admits multi-path
  templates, `thresh` with timelocks, and after() AND older() on one path
  (spec vectors L211-214; admission "Mixing an absolute with a relative
  lock is legal, whatever their kinds"). Its §6 reorder test already
  compares the order of two paths between slot 0 and a member. older()
  is capped at 65,535 blocks by its 16-bit field, and each lock kind on a
  path keeps one unit (height or time).
- **New:**
  - The per-UTXO order invariant (W97): a deposit's older() clocks start
    at its own confirmation, so a late deposit could open the primary
    heir after the secondary heir. W100 settles it: the secondary heir's
    path carries after() AND older(65535), which keeps the order for any
    deposit time.
  - The secondary heir's after() at least 455 days from Finish (W81).
  - The reminder boundary: Carol's date minus Bob's wait, which is month
    11 with the defaults (W95, W96, W97).
  - The receive/change default: from the boundary, change and receive go
    to the next epoch, with a per-action override (W100).
  - The default values: 6 / 13 / 24 months; Carol's older is 65535
    (W96, W100).
- **Repos and sections:** mnemonic-refugium (mr §4 admission, §5 epoch
  axis, §6 guardrails beside the reorder test, §7 the verbs that report
  the boundary, e.g. the address and status output); manual.
- **W items:** W80, W81, W89, W91, W93, W94, W95, W96, W97, W100
  (superseded inputs: W86, W87, W88, W90, W98, W99).
- **Depends on:** S1 (only so the two mr changes do not overlap in one
  spec section).
- **Holder can use it once it ships:** yes, from the `mr` CLI. A holder
  can build the Vault refuge by hand and `mr` reports its boundary and
  next-epoch addresses.

### S3: wallet epoch surfaces (refugium-wallet, not the wizard)

- **Goal:** the running wallet acts on S2's rules. The Dashboard reminder
  fires at the boundary (one reminder covers liveness and the epoch
  move). Receive and Send default to the next epoch from the boundary,
  with an override per action. The funding documentation is added.
- **Repos and sections:** refugium-wallet (rw §7 Dashboard, next to
  RefreshSoon/MoveSoon; §11 reminders; §12.2 balance and addresses;
  §12.3 Send); manual (funding from a conventional wallet).
- **W items:** W25, W27, W84, W95, W97, W100; W44 (the Coldcard rollover
  question, open, lands here if the spec round keeps it).
- **Depends on:** S2.
- **Holder can use it once it ships:** yes, for any refuge `mr` created,
  including one made by hand after S2.

### S4: Create wizard structure and spending paths (mr-gui)

- **Goal:** Create runs people and roles once, then K ≥ 1 refuges placed
  on the pool-size × spending-cost plane, each opened with "add the first
  spending path". The heir, emergency and delay options use S2's
  defaults and warnings, and Finish states each date and who can then
  spend alone.
- **Repos and sections:** refugium-wallet (rw §8 Create wizard: §8.1
  steps, §8.2, §8.3; §5.4 dates shown as estimates; §10.2 guardrails as
  shown).
- **W items:** W1, W2, W19, W22, W36, W40, W41, W48 (Refuges screen
  half), W72, W73, W75, W76, W77, W78, W79, W80, W81, W82, W84,
  W89, W92, W93, W95, W96.
- **Depends on:** S1 and S2. mr-gui makes one `mr create --shapes` call per card, with one shape block per refuge (up to mr's 8), so the card's refuges share one seat list and one set (W28, W40, W72). No mr-codec
  change is assumed; if the spec round finds one, it moves to S2.
- **Holder can use it once it ships:** yes. Today's seed, mint and
  plate-plan steps stay as they are until S5 and S6 replace them.

### S5: seeds and letters (mr-gui)

- **Goal:** the Seeds step assumes no seed exists and guides making each
  one offline (pills, dice, coins) to fit its letter. Each seed is chosen
  as independent or derived from a named parent, with the parent warning.
  Its 128-word block and final word are shown.
- **Repos and sections:** refugium-wallet (rw §4.6.1, §4.6.3 Seed
  sitting, §4.6.4 Hot seed, §8.3); manual (EDGE firmware for a Coldcard
  seat, root procedures).
- **W items:** W3, W5, W6, W7, W16 (open), W17, W39, W45, W47, W48
  (Seeds half), W57, W58, W60, W61, W64.
- **Depends on:** S4 (seats come from the paths S4 collects).
- **Needs only rw and the manual** (U5, U6 remove the conditional mr
  change).
- **Holder can use it once it ships:** yes. It replaces the current seed
  step whole.

### S6: backup kits (mr-gui)

- **Goal:** the kit step is driven by paths, seats and roles, never
  presets, and its title says what the kits are for. Every grown seed
  gets its own plate in its holder's kit; a holderless key goes in the
  creator's kit; kits whose paths open only after a wait are sealed.
- **Repos and sections:** refugium-wallet (rw §8.3 plate plan); mnemonic-
  refugium (mr §5c kit construction, where it fixes plates per kit).
- **W items:** W56, W63, W65, W66, W67, W92 (the emergency plate stored
  apart from seed A).
- **Depends on:** S4 and S5.
- **Holder can use it once it ships:** yes. It replaces the plate-plan
  step.

## Rulings

The architect's rulings (`design/agent-reports/architect-w14s2-staging.md`)
replace the former open items. Five recommendations were overturned: U1,
U3, U7, U14, U19.

- **U1 (W54), overturned.** (a) `upgrade` refuses; it is not exempt (it
  refuses only a refuge none of whose seats the creator role lists).
  (b) The plate counts as the roles list it. Already in the mr#142 stack.
- **U2 (W16): warn.** Text: "Seeds of <name1> and <name2> both have letter
  <L>. Refugium tells them apart by fingerprint, but a plate read by its
  letter alone could be taken for the other. Choose a free letter for one
  of them." (S5)
- **U3 (W6), overturned: ask**, at the Seeds step, only for an independent
  seed another person holds. Default No. Text: "Will you keep a copy of
  <name>'s seed? A copy goes in your kit and lets you spend wherever <name>
  can." The answer goes in the creator's journal. (S5)
- **U4 (W37/W75): the existing hot-seed sitting (rw §4.6.4).**
- **U5 (W57): allow** a grown spouse or heir seed, grown from a root, with
  W47's warning: "<parent> grows <children>: anyone holding <parent>'s
  plate can remake them, so keep it as safe as everything they can spend."
  S5 offers only root parents until mr's stage 5a ships.
- **U6 (W60): signer entry is optional;** mr-gui builds no draw-entry
  helper. mr-gui names the letter's block and shows its 128 words with
  7-bit numbers (W17). (S5)
- **U7 (W73), overturned: adopt, amended.** The holder decides people and
  roles (once), spending paths (per refuge), and each seed's parentage and
  copy. Derived and shown: how many seeds, the seat letters, the
  seat-to-person map, each refuge's template. (S4, S5)
- **U8 (W76/W78/W79): offer, do not pre-fill.** The plane shows Everyday,
  Middle and Vault; each band offers its choices (Middle offers M1-M3); a
  band may hold none or several refuges, up to mr's 8 shapes. (S4)
- **U9 (W81): the wizard's floor, and an mr warning.** The date control
  starts at 65,535 blocks past the Finish tip. mr warns when a path with
  after() and an heir role has after() minus anchor under 65,535 blocks
  (or 39,321,000 s): "warning: refuge <k><q>, spending path <j>: its
  after() opens <n> blocks after the anchor, under 65,535, so it can open
  before an older() wait at mr's cap". (S2, S4)
- **U10 (W82): warn,** with W75's dominated-path warning: "Spending path
  <j> never opens first: spending path <i> lets the same people spend as
  soon or sooner. Move it to a refuge of its own, or remove it." (S4)
- **U11 (W96): heights and blocks throughout,** shown as mr prints them,
  with W22's warning: "Dates are estimates: a block height can be reached
  earlier or later than the date shown." Block-unit defaults (blocks; mr's
  days at 540 s; days at 600 s): Alice 13,140 (82; 91.2); E 26,280 (164;
  182.5); Bob 56,940 (355; 395.4); Carol older 65,535 (409; 455.1); Carol
  after = Finish tip + 105,120 (657; 730.0); Δ 52,560. The boundary is
  computed in blocks (105,120 - 56,940 = 48,180), never from dates. (S2, S4)
- **U12 (W97): Alice's delay is 13,140 blocks (3 months);** the order is
  enforced in mr §6 beside the slot-0 reorder test. Warning: "warning:
  refuge <k><q>: spending path <j> opens before spending path <i> for a
  coin deposited at height <h> or later: give path <j> an older() of at
  least <b> blocks to keep the order for every coin". The wizard's defaults
  never trigger it. (S2)
- **U13 (W100): texts, no separate per-coin late-deposit reminder.** Send:
  "Change goes to Epoch <n+1>." Toggle: "Keep the change in Epoch <n>".
  Receive: "These addresses are Epoch <n+1>'s." Button: "Show an Epoch <n>
  address". One reason line under both: "From <date> (height <h>), a coin
  left in Epoch <n> lets <secondary heir> spend sooner than the plan."
  Per-coin liveness is the RefreshSoon tag (dashboard/mod.rs:34), still a
  fixture value (mod.rs:27); S3 must make it real.
- **U14 (W36), overturned: keep it now:** warn below 13,140 blocks. Text:
  "<name> can spend alone <N> days after each deposit or move (<b> blocks),
  under the suggested 13,140 blocks (about 3 months)." (S4)
- **U15 (W44): grade (a) in the S3 spec round.** (b) is an mr text fix at
  the §9 Q35 text (mr L34326-34329) and its §3 source; L455-456 is fold
  history and stays. W64's Key Expression -> Custom Path is source-only, and
  the fix says so. (S3)
- **U16 (W71 vs W89-W96): the later items govern.** "Emergency key" means E
  on the creator's path: or(pk(A), and(pk(E), older(61,215) (Brainstorm 2026-11-05; in the menu entry it is its own spending path, Emergency key))). W71's
  longest-timeout reading is parked with the presets; if a preset revives
  it, it takes another name. (S4 glossary line)
- **U17 (W75): two seats of one seed** (mr's own remedy, §3). No fold.
- **U18 (W95/W100): yes.** The wizard fixes Δ = 52,560 blocks and shows no
  Δ field; reminders come yearly. mr's floor (16,384, `--small-delta`) is
  unchanged. (S4)
- **U19 (J2 note), overturned: no walk.** Show mr's existing line at the
  Refuges screen: "spending path <j> of refuge <k> needs <m> keys, yet
  <name> alone can spend it: <reason>". (S4)

Supersession: W37 stays superseded by W75. W6, W73 are binding. W32, W42,
W49, W50, W51 are binding with stage `parked` (W51 keeps its owed
follow-up line for option (b)).
