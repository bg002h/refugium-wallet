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
excision, mr §14; the FIXED excision, mr#146 and toolkit#139, which made
every refuge ETERNAL). Presets are parked as they are (W71); the ledger
gives preset-only rows the stage `parked`.

## Order

**S1 goes first.** It is one refusal in one repo plus its manual and the
mr-gui consent it removes. It depends on nothing else in this walk, and
every later stage assumes it (S4's wizard never offers a creator-cannot-
spend refuge). Removing a flag before S2-S6 add surface keeps the flag
removal small. **S2 comes second**: S3 and S4 both show numbers and
reminders that S2's rules define. S3 and S4 can then run in parallel
(different screens of one repo); S5 and S6 follow S4.

## Stages

### S1: W-LOUD becomes a refusal (mr)

- **Goal:** `mr create` refuses any refuge the creator cannot spend from,
  with no override, and the why tells the holder to sweep to a cheaper
  wallet instead.
- **Repos and sections:** mnemonic-refugium (mr §5c W-LOUD, today a
  warning with `--accept-creator-cannot-spend`; §5e; §7 `create`; §11.2;
  §14, every place the flag is named); manual (the flag's entry removed); refugium-wallet (rw §8.3,
  §8.4: the mr-gui consent for the flag removed).
- **W items:** W54 (supersedes W52, W53).
- **Depends on:** nothing. It needs the two architect checks W54 names
  first (Undecided U1).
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
  half), W72, W73 (open), W75, W76, W77, W78, W79, W80, W81, W82, W84,
  W89, W92, W93, W95, W96.
- **Depends on:** S1 and S2. mr-gui calls `mr create` once per refuge,
  since each refuge is one shape and one wallet set (W14). No mr-codec
  change is assumed; if the spec round finds one, it moves to S2.
- **Holder can use it once it ships:** yes. Today's seed, mint and
  plate-plan steps stay as they are until S5 and S6 replace them.

### S5: seeds and letters (mr-gui)

- **Goal:** the Seeds step assumes no seed exists and guides making each
  one offline (pills, dice, coins) to fit its letter. Each seed is chosen
  as independent or derived from a named parent, with the parent warning.
  Its 128-word block and final word are shown.
- **Repos and sections:** refugium-wallet (rw §4.6.1, §4.6.3 Seed
  sitting, §4.6.4 Hot seed, §8.3); mnemonic-refugium (mr §5c only if a
  grown heir seed is allowed, U5); manual (EDGE firmware for a Coldcard
  seat, root procedures).
- **W items:** W3, W5, W6 (open), W7, W16 (open), W17, W39, W45, W47, W48
  (Seeds half), W57, W58, W60, W61, W64.
- **Depends on:** S4 (seats come from the paths S4 collects).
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

## Undecided

Each item gives the options and a recommendation; none is decided here.

- **U1 (W54) the two architect checks before S1.** Check (a): `upgrade` takes no root, so every refuge it
  handles counts as W-LOUD (mr L16134-16137); with no override, `upgrade`
  would refuse them all. Options: exempt `upgrade`, or let it refuse.
  Check
  (b): is W52's handed-over emergency plate a creator-cannot-spend case
  after the hand-over? Options: count it as the creator's (today's rule),
  or not. Recommend: exempt `upgrade` (it mints from a card already
  admitted, and the card is where the funds are), and keep counting the
  plate as the creator's.
- **U2 (W16) a shared letter.** When two independent seeds have the same
  letter: refuse, warn, or say nothing. Recommend: warn, since a shared
  letter does not misbind seats (the seat map is exact, W7).
- **U3 (W6) the independent-seed copy.** When a seed is independent,
  ask whether the creator keeps a copy? Options: ask, never ask, or
  infer it from W65/W66 kit placement. Recommend: infer it from the kit
  rules (S6) and do not ask.
- **U4 (W37/W75) filling a hot seat** for "Alice alone, now". Options:
  the existing hot-seed sitting (rw §4.6.4), or a device-held key with an
  xpub import. Recommend: the existing §4.6.4 sitting.
- **U5 (W57) a grown heir or spouse seed.** mr refuses `--hot-child` on a
  parent an heir lists (mr L243-247); a seed grown for an heir is the
  converse case. Options: allow it with the W47 warning, or refuse.
  Recommend: architect ruling; allow it with W47's warning, because the
  heir's seed is cold.
- **U6 (W60) signer entry for draw helpers.** Required or optional.
  Recommend: optional, given W61 (least code) and W64 (steering only by
  typed words).
- **U7 (W73) what the holder is asked and what is derived.** The
  coordinator proposed that the holder decides people+roles and paths,
  and seeds, letters and shape are derived and shown. It is awaiting
  Brian. Recommend: adopt the proposal; S4 and S5 are staged as if it
  holds.
- **U8 (W76/W78/W79) plane details.** Does the plane allow more than one
  refuge per band, can a band be empty, and does the wizard pre-fill the
  three middles M1-M3 or offer them? Recommend: offer M1-M3 as choices,
  one refuge per band by default, more allowed.
- **U9 (W81) the 455-day rule.** Refuse below 455 days, or warn.
  Recommend: refuse in the wizard and warn in `mr` (a hand-built refuge
  may have reasons).
- **U10 (W82) the same person as primary and secondary heir.** Allow,
  warn, or refuse. Recommend: warn.
- **U11 (W96) exact values and units.** Months to blocks (6 → 26,280; 13 →
  56,940), and whether Carol's after() at 24 months is a block height or
  a time. W22's estimate warning applies to heights. Recommend: a height
  (the epoch Δ is in blocks and Δ moves only after()), shown with W22's
  warning.
- **U12 (W97) Alice's own delay of older() 3 months** (a coordinator
  reading put to Brian for correction, unconfirmed), and where the
  per-UTXO invariant is enforced: mr §6 or mr-gui. Recommend: keep 3
  months, enforce in mr §6 next to the reorder test.
- **U13 (W100) the override wording** for keeping change in the source
  epoch or receiving into the current refuge, and whether W97's
  late-deposit reminder per UTXO stays once W100 makes the order
  deposit-proof. Recommend: keep the reminder for the liveness half only.
- **U14 (W36) the spouse-wait warning under the menu.** Is the ~3-month
  threshold still the right one for a primary heir's older()?
  Recommend: re-check it at S4 spec time against the W96 default of 13
  months.
- **U15 (W44) the Coldcard recon.** Item (a): the rollover
  FraudulentChangeOutput on EDGE. Item (b): the mr spec L455-456 conflict
  ("Coldcard (edge) ... have no ..."). Recommend: grade both in the S3
  spec round; (b) is an mr text fix.
- **U16 (W71 vs W89-W96) "emergency key".** W71 parks the presets'
  emergency key as the longest-timeout key; W89-W96 make it a key that
  opens before the heirs. Recommend: the later items govern the menu, and
  the W71 reading stays parked with the presets.
- **U17 (W75, mr admission) one key in two paths of one refuge.** mr
  refuses a repeated @i, so seed A cannot appear on two paths with one
  key. Options: two seats of one seed (different paths, one fingerprint),
  or relax the refusal. Recommend: two seats of one seed.
- **U18 (W95/W100 with the epoch Δ) the reminder cadence.** After the
  month-11 move, the next epoch's Carol date is 24 months + Δ from
  Finish, so the next boundary is Δ later. Does the wizard fix Δ at the
  suggested 52,560 blocks, about a year, so reminders are yearly?
  Recommend: yes, with the existing `--small-delta` floor unchanged.
- **U19 (unwalked J2 note) bob as heir and cosigner holds a quorum.**
  With `bob=heir:H` and `bob=cosigner:I` on a 2-of-3, bob alone holds a
  quorum, and his sealed heir bag protects nothing. Options: walk it, or
  warn in S4's people/roles step. Recommend: a S4 warning, walked at the
  S4 spec.
