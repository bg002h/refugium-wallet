# Preset multi-role: one person, several roles, in the Preset entry of Create (spec)

## PM-0 Form, scope, sources

**Form.** A delta to SPEC_ui §8.3 (Create, the Preset entry), written like
design/SPEC_w14s2_s4_create.md and design/SPEC_w14s2_s5_seeds.md. Where this file and
SPEC_ui differ, this file wins, and §PM-9 lists each SPEC_ui, S4 or S5 sentence it
overrides. Every text the holder sees is given in full. A ```text block whose id begins
`PT-` is drafted here and goes to the wording review (§PM-11); every other text is
ruled or already in SPEC_ui. `scripts/preset-spec-gate.sh` checks this file (§PM-14).

**Scope.** The Preset entry's step 2 (People and roles) and what follows from it: step
2's gate, the `role` and `heir_card` values Mint sends, step 4's "What Mint makes" item
4, and the names later steps print. The preset shapes, step 1's cards, the slot tables
and the Build my own entry are unchanged (presets frozen, W71), except the S4 spec Minors §PM-13 folds (architect s4-close Q1). A row that holds one
role sees and does exactly what it does today, except for the Roles checkboxes (§PM-1),
the instruction (§PM-1), item 4's sentence (§PM-6), Co-signer's disabled
checkbox on `owner-heir` and `owner-heir-tr` (§PM-1) and a step 1 preset change that unticks a lone
Co-signer (§PM-2).

**Sources, binding, newest first** (coordinator paths; `coord:` cites read the
coordinator repository):
- The architect's post-walk pass, R1-R8, Q2 (item 4) and O1-O7
  (at coord:coordinator/agent-reports/architect-preset-multi-role-redo.md@1c4df22b:81 "Fold: none. The spec author takes R1-R8 as binding.").
- The Preset multi-role walk, Brian 2026-11-07: Q1
  (at coord:coordinator/agent-reports/preset-multi-role-walk-notes.md@1c4df22b:4 "RULING: no. The Creator's row holds no other role on Preset"),
  Q3 (at coord:coordinator/agent-reports/preset-multi-role-walk-notes.md@1c4df22b:5 "a role with no seat in the chosen preset is disabled"),
  Q6 (at coord:coordinator/agent-reports/preset-multi-role-walk-notes.md@1c4df22b:7 "refuse at step 2 across ALL of a person's roles"),
  Q7 (at coord:coordinator/agent-reports/preset-multi-role-walk-notes.md@1c4df22b:8 "ratify today's behaviour for all five as spec lines").
- S6 walk K2 (at coord:coordinator/agent-reports/s6-walk-notes.md@1c4df22b:4 "two kits for one person").
- S5 walk Q14 (at coord:coordinator/agent-reports/s5-walk-notes.md@1c4df22b:25 "RULING: one seed per ROLE").

**Citations block.** Line cites are true at: this repository (refugium-wallet) at
9edc220 (2026-11-07), read in the working tree of branch spec/preset-multi-role; mr
(mnemonic-refugium) at 93643997 (2026-11-05), the commit of the installed
`mr 0.1.0-alpha.1 (93643997)` (its `crates/mr-codec/src/kits.rs` is the same at
e329ab29); the coordinator repository at 1c4df22b (2026-11-07). `mnemonic 0.106.0`
derives the rows' key records.

**Pins.** Every mr row of §PM-8 runs with `mr create --template-preset <preset>
--preset none --network signet --height 324700 --time 1790985704
--no-other-cards-on-these-paths`, signet test seeds only (one word repeated 24 times).

**Example** (used throughout). Preset `2of3-heir`, slot table none. Step 2 has three rows:
- Alice: Creator, ticks B.
- Bob: Co-signer and Heir; his Co-signer set ticks M, his Heir set ticks G; his card
  is Sealed.
- Carol: Co-signer, ticks F.

Seats: Key 1 of 3 = B, Key 2 of 3 = M, Key 3 of 3 = F, Heir = G. Bob's token is
`cosigner1` (his first role in the order Creator, Co-signer, Heir, Executor is
Co-signer, number 1); he also holds Heir number 1. Carol is `cosigner2`. Mint sends
`role` = `creator=creator:B`, `cosigner1=cosigner:M`, `cosigner1=heir:G`,
`cosigner2=cosigner:F`; `heir_card` = `cosigner1=sealed`; `seat_map` = `B,M,F,G` (row
PM-01's four `kit` lines: four kits). Item 4 reads "Mint makes one card (mr1) and the kit notes of each
person at step 2, one kit per role: 4 kits." Had Bob's Co-signer set ticked M and F,
step 2's gate would refuse with "An heir cannot keep seeds that spend at any time: Bob
keeps the seeds of Key 2 of 3, Key 3 of 3. Untick some of them, or pick another role
for Bob." (§PM-4), although mr mints that request (row PM-02).

**Walk-ruled texts** (the gate checks each against its walk-note line and finds it in a ```text block below):
| Q3 | `This setup has no keys for co-signers` | coord:coordinator/agent-reports/preset-multi-role-walk-notes.md@1c4df22b:5 |
| Q6 | `An heir cannot keep seeds that spend at any time: <row title> keeps the seeds of <seat names>. Untick some of them, or pick another role for <row title>.` | coord:coordinator/agent-reports/preset-multi-role-walk-notes.md@1c4df22b:7 |
| K2a | `Bob's kit (Heir)` | coord:coordinator/agent-reports/s6-walk-notes.md@1c4df22b:4 |
| K2b | `Bob's kit (Co-signer)` | coord:coordinator/agent-reports/s6-walk-notes.md@1c4df22b:4 |

## PM-1 Step 2's row

Each row is a card as today (at design/SPEC_ui_refugium_wallet.md:4515 "card (`panel` ground, 1 px `line` border, radius 12 px, padding 16 px), top to bottom:"), holding, top to bottom:
1. The row title and "Remove", unchanged.
2. "Roles" (field label role) and four checkboxes, Creator, Co-signer, Heir and
   Executor, drawn and spoken as Build my own's step 2 Roles checkboxes
   (at design/SPEC_w14s2_s4_create.md:140-141 "and four checkboxes, Creator, Co-signer, Heir and Executor"). They replace "Role" and the role pills.
3. "Name" and the name field, unchanged.
4. One tick set per ticked seat-holding role (Creator, Co-signer, Heir), in the order
   Creator, Co-signer, Heir. Executor has no set (mr's helper keeps no seed,
   `<token>=helper`). Each set is a label and today's A to P ticks.
   - A row with one set labels it "Seeds this person keeps", as today.
   - A row with two or more sets labels each set with PT-3, <Role> being the set's
     role word, Creator, Co-signer or Heir.
5. With Heir ticked, after the last set: "How this heir's card is kept", the pills and
   the chosen pill's line, as today, except that the row offers no "Executor: <row
   title>" pill for itself (as Build my own,
   at design/SPEC_w14s2_s4_create.md:143-144 "pill for the row itself"). The other "Executor: <that row's title>"
   pills are one per other row with Executor ticked, in row order.

```text PT-3
Seeds this person keeps as <Role>
```

The instruction above the rows reads PT-6 (it replaces "Pick their role and type their
name.", at design/SPEC_ui_refugium_wallet.md:4489-4490 "Add each person who keeps a seed, starting with yourself. Pick their role and type their name.").

```text PT-6
Add each person who keeps a seed, starting with yourself. Tick their roles and type their name.
```

**Who may tick what** (R1; walk Q1, Q3).
- Any row may tick any role whose checkbox is enabled. The Creator holds no other
  role: a row with Creator and another role ticked is refused by step 2's gate (§PM-3
  item 5), not by a disabled checkbox; mr refuses it too (row PM-06).
- A role with no seat in the chosen preset is disabled on every row: on `owner-heir`
  and `owner-heir-tr`, Co-signer (those presets have no Key seat,
  at design/SPEC_ui_refugium_wallet.md:4578 "`owner-heir` | @0 | Owner"). Creator, Heir and Executor are enabled on
  every preset, and Co-signer on every other preset.
- A disabled checkbox shows the not-allowed cursor on hover and ignores a click
  (memory disabled-action-cursor). Its reason, PT-1, is its spoken description and
  stands under the row's four checkboxes in the hint role, one line, not a selectable
  block. This is the pattern of Guided's disabled seed pills
  (at design/SPEC_ui_refugium_wallet.md:4559-4561 "(as its spoken description, and in the hint role under the block; not a selectable block)").

```text PT-1
This setup has no keys for co-signers.
```

**One letter, one set in a row** (R2; walk Q14). A letter ticked in one of a row's sets
is disabled in the row's other sets (not-allowed cursor, click ignored). Its reason is
PT-2, with <row title> the row's title and <Role> the role of the set that holds the
letter: the disabled tick's spoken description, and a hint-role line under that set,
one line per disabled letter in letter order, not a selectable block. A letter may
still be ticked in two different rows' sets, as today (a seed two people hold). A set
may hold one or more letters, as today.

```text PT-2
Seed <L> is already in <row title>'s kit (<Role>): each role keeps its own seed.
```

In the Example, Bob's Heir set shows M disabled with "Seed M is already in Bob's kit
(Co-signer): each role keeps its own seed." and his Co-signer set shows G disabled
with "Seed G is already in Bob's kit (Heir): each role keeps its own seed."

**Title, token and numbers** (R3, S4-8 unchanged). The row title is the name as typed,
or, while the name is empty, the fallback of its first ticked role in the order Creator,
Co-signer, Heir, Executor ("Creator", "Co-signer <n>", "Heir <n>", "Executor <n>"), or
"New participant" while no role is ticked. A row holds one number per ticked role:
ticking a role gives it that role's lowest number from 1 that no other row holds for
that role; unticking frees it
(at design/SPEC_w14s2_s4_create.md:643 "A row holds one number for each role it has ticked"). The row's one token is its first role's: `creator`,
`cosigner<n>`, `heir<n>` or `helper<n>`.

## PM-2 Ticks and changes

- **Ticking a role** adds its set, empty (a seat-holding role), or adds an "Executor:
  <row title>" pill to every other Heir row (Executor). Ticks already made stay in the
  set they were made in. It is a step 2 change that changes no seat's letter: key
  fields are kept (at design/SPEC_ui_refugium_wallet.md:5149-5151 "Any other step 2 change (a name, a role, an heir's card mode, a tick that changes no seat's letter) keeps them").
- **Unticking a role** unticks every letter of its set, one by one, each with an
  untick's effects: a letter no kit holds any more leaves every seat that chose it with
  no seed, and that seat's key field clears. It frees the role's number. This
  generalises "A row that takes the Executor role loses its ticks" (R3; §PM-9 PE-3).
  Unticking Executor removes that row's "Executor: <row title>" pill; an heir whose
  mode named it keeps that mode, as today (§PM-9 PE-4).
- **Ticking or unticking a letter** in a set is today's tick.
- **A step 1 preset change** to a preset that disables Co-signer unticks Co-signer on
  every row that has it, with an untick's effects, as part of that step 1 change (R1).
  A row whose only role was Co-signer then has no role, and step 2's gate says "Pick a
  role for <row title>." The change clears every key field as any preset change does,
  and shows the cleared-keys notice when one held text. Choosing the preset already
  chosen is no change (§PM-7 line 3).
- **An heir's card mode when Heir is unticked and ticked again:** the row keeps the mode it
  had; ticking Heir again does not reset it to Sealed (§PM-13). Only the mode's own control
  sets it (at crates/refugium-view/src/create/mod.rs:2308 "pub fn set_heir_card") (at crates/refugium-view/src/create/menu/people.rs:168 "pub fn set_heir_card"),
  and the summary before Mint names it (at crates/refugium-view/src/create/mod.rs:3817 "match r.heir_card {").

## PM-3 Step 2's gate

Step 3 opens and "Continue to Seeds and keys" is enabled when no item below applies.
Otherwise the button is disabled with the first that applies, in this order (R4):
1. "Add a participant first." (no row; unchanged)
2. "Pick a role for <row title>." (the first row in order with no role ticked; unchanged)
3. "Make one person the Creator: the one making this setup, who keeps a seed of it."
   (no row has Creator ticked; unchanged)
4. "Only one person can be the Creator: untick Creator for <row title>." (the
   second row in order with Creator ticked; text of §PM-13 A16)
5. "<row title> is the Creator, who holds no other role: untick their other roles."
   (the first row in order with Creator and another role ticked; the text of
   at design/SPEC_w14s2_s4_create.md:167 "<row title> is the Creator, who holds no other role: untick their other roles."). New here.
6. The seeds item, per ticked Creator, Co-signer or Heir role whose set has no letter:
   the first row in order, and within it the first such role in the order Creator,
   Co-signer, Heir. A row with one ticked role: "Tick the seeds <row title> keeps, or remove
   them." (unchanged). A row with two or more ticked roles, Executor included: PT-4, <Role> the role.
7. "Choose the seed for <seat name>." (unchanged)
8. The letter item: the first letter ticked in a set that fills no seat, by row, then
   letter. A row with one ticked role: "Seed <L> in <row title>'s kit fills no seat:
   choose it for a seat, or untick it." (unchanged). A row with two or more ticked
   roles, Executor included: PT-5, <Role> the role of the set holding <L> (K2's kit
   name).
9. The heir item: the first Heir-ticked row in order, Creator not ticked, that "An heir's seeds" refuses,
   judged on all of its sets (§PM-4), with the Q6 text WT-HEIR (unchanged).

```text PT-4
Tick the seeds <row title> keeps as <Role>, or untick <Role>.
```

```text PT-5
Seed <L> in <row title>'s kit (<Role>) fills no seat: choose it for a seat, or untick it.
```

**Notices** (amber, warning icon, each its own selectable block, one per item that
fails, as today): items 2, 4 and 5 under the row's card; item 6 under the set it names;
item 8 under the set that holds <L>; item 9 under the row's first set, in the order Co-signer, Heir, that holds a seed of a seat it names; item 7 under the
seat's block. Under one set they stand in the order seeds, letter, heir. A set's PT-2 hint lines stand directly under its ticks, before its notices. Items 1 and 3
show only in the bar, as today.

## PM-4 An heir's seeds, over all of a person's roles

An Heir-ticked row fails when the seats filled by the letters ticked in **any** of its
sets (its Co-signer set and its Heir set; a row with Creator and Heir ticked is refused
by item 5 first) include,
among the seats whose Spends text says "any time": the Owner seat (`owner-heir`); two
or more Key seats (`2of3-heir`); three or more Key seats (`3of5-2heirs`); each `-tr`
form as its `wsh` form, with either slot table. This is today's rule
(at design/SPEC_ui_refugium_wallet.md:4616-4620 "the seats filled by the letters it ticks include, among the seats whose Spends text says"), with "the letters it ticks" read
as the union of its sets (walk Q6, R4). <seat names> are those any-time seats' names,
in seat order, joined by ", ". The text is the heir line, unchanged
(at crates/refugium-view/src/create/texts.rs:121 "const HEIR_ANY_TIME"):

```text WT-HEIR
An heir cannot keep seeds that spend at any time: <row title> keeps the seeds of <seat names>. Untick some of them, or pick another role for <row title>.
```

mr checks the heir rule per kit, not per person
(at mr:crates/mr-codec/src/kits.rs@93643997:2709 "for r in &heirs"), so it mints a person whose Co-signer kit holds two
Keys and whose Heir kit holds the Heir seed (rows PM-02, PM-10). Only this gate item
refuses that person. A person who wants it anyway can enter a second person for the
second kit; Brian's Q6 note accepts that route and it needs no guard and no advice.

## PM-5 The request Mint sends

- `role`: one value per ticked role, in row order, and within a row in the order
  Creator, Co-signer, Heir, Executor, every value under the row's one token (R5). A
  Creator, Co-signer or Heir value is `<token>=<role>:<letters>`, the letters of that
  role's own set in letter order joined by ","; mr's role words are `creator`,
  `cosigner` and `heir`. An Executor value is `<token>=helper`. This replaces "one value
  per participant" (§PM-9 PE-1).
- `heir_card`: one value per Heir-ticked row, in row order, `<token>=sealed`,
  `<token>=open` or `<token>=executor:<the named row's token>`; while the named row has
  no Executor ticked, or was removed, `<token>=executor:` (today's value; row PM-09).
- `seat_map`, `template_preset`, `preset`, keys and consents: unchanged.

Examples: the Example's request is row PM-01. On `owner-heir`, Alice Creator B and Bob
Heir P and Executor (token `heir1`): `creator=creator:B`, `heir1=heir:P`,
`heir1=helper` (row PM-04). On `2of3-heir`, Bob Co-signer M and Executor (token
`cosigner1`) keeping an Heir's card: `heir1=executor:cosigner1` (row PM-12).

## PM-6 Names and counts on later steps

- **Row-title lists.** "<the row titles of the kits that hold L, joined by ', '>"
  names each row once, with no role (R6): the seat pills
  (at design/SPEC_ui_refugium_wallet.md:4555 "<the row titles of the kits that hold L, joined by ', '>"), step 3's seat blocks and first-word checks, step
  4's seat rows and step 5's to-do lines. Under §PM-1's one-letter-one-set rule a row
  holds a letter in one set only, so it appears once by construction. In the Example
  the seat pills read "B · Alice", "M · Bob", "F · Carol" and "G · Bob".
- **Item 4 of "What Mint makes"** (architect Q2) reads, for every Preset setup:

```text AT-ITEM4
Mint makes one card (mr1) and the kit notes of each person at step 2, one kit per role: <k> kits.
```

  <k> is the number of `role` values; "1 kit" when it is one (as Build my own,
  at crates/refugium-view/src/create/menu/mint.rs:90 "pub const SUMMARY_KITS"). The Example's item 4 ends "one kit per role: 4 kits."
- **Item 3** keeps one line per Heir-ticked row, in row order, unchanged.
- **Kit titles** (step 5) follow walk K2 for Preset kits: a row with more than one
  kit (more than one ticked role, Executor included) titles each kit "<row title>'s kit
  (<Role>)", <Role> the kit's role word Creator, Co-signer, Heir or Executor (the role
  line's words, at design/SPEC_ui_refugium_wallet.md:5051-5052 "<role> Creator, Co-signer, Heir or Executor (mr's `helper`)");
  a row with one kit keeps "<row title>'s kit". The S6 kits spec (branch spec/w14s2-s6)
  owns the kit step's text; this file changes none of it, except that a Preset heir's no-card line is S6's two-kit form "The card and this heir's key plates are in <the Executor row's title>'s kit (Executor)." (`NO_CARD_LINE_EXECUTOR_KIT`, S6-E7) when the Executor row its mode names has more than one kit.

```text WT-K2
Bob's kit (Co-signer)
Bob's kit (Heir)
```

- **Kit notes disclosure.** Each kit card's notes disclosure is its own: opening one of
  a person's kit cards' notes opens no other (FOLLOWUPS s4-wd-s1-m1-kit-notes-disclosure,
  this phase's build).

## PM-7 Create behaviour lines ratified (walk Q7)

Today's behaviour, ratified as spec (walk Q7, Brian "A"); no code changes, and each
line's test already pins it.
1. **Back.** In both entries, the action bar's "Back to <previous step>" is enabled
   whenever the step it opens is open
   (at crates/refugium-view/src/create/mod.rs:3096 "enabled: self.step_open(n - 1)"). So in Build my own, after a date Not before
   at step 3 has gone by, step 4's Back to step 3 stays enabled while step 3's gate
   refuses the date, and the holder can go back and mend it
   (create_menu::s2_back_from_step_four_when_a_date_has_gone_by).
2. **Unchanged values.** Setting a field to the value it already holds is no change:
   nothing clears and a Minted card stays (a person's name, a refuge's name, its classic
   choice, an heir's card mode, a seed's letter); a different value is a change as
   before (create_menu::s2_unchanged_setters_keep_minted_card).
3. **Same preset.** Choosing, at step 1, the preset card already chosen is no change:
   no key field clears and no role is unticked
   (create_round::s2_choosing_the_same_preset_again_keeps_the_keys).
4. **Path picker.** "Add this path" has no reason while no picker is open; removing a
   person drops them from an open picker's ticks; removing a spending path closes the
   path editor only when the editor is that path's
   (create_menu::s2_picker_sanitising_reason_and_editor).
5. **Path numbers.** A refuge's spending paths are numbered from 1 within that refuge
   ("Spending path <j>: …"), and adding a refuge or a path in another refuge changes no
   other refuge's template or numbering
   (create_menu::s2_second_refuge_rows_numbers_and_templates).

## PM-8 mr rows, and the refusals a Preset request can reach

Each row runs with the pins of §PM-0; `seats` lists each seat's seed word, its letter
the word's block (bacon B, flag F, gas G, slice M, summer N, they O, zebra P).

```mr-row PM-01 the Example (probe B): four kits
preset 2of3-heir
seats bacon slice flag gas
role creator=creator:B
role cosigner1=cosigner:M
role cosigner1=heir:G
role cosigner2=cosigner:F
heir-card cosigner1=sealed
exit 0
kit creator (creator):
kit cosigner1 (co-signer):
kit cosigner1 (heir):
kit cosigner2 (co-signer):
err warning: slot 0 ends at epoch 9,488 (height 499,949,280, estimated after the year 9999)
```

```mr-row PM-02 probe A: mr mints a Co-signer kit of two Keys beside the same person's Heir kit; §PM-4 refuses it
preset 2of3-heir
seats bacon slice flag gas
role creator=creator:B
role bob=cosigner:M,F
role bob=heir:G
exit 0
kit creator (creator):
kit bob (co-signer):
kit bob (heir):
```

```mr-row PM-03 probe C: mr mints one seed in both of a person's kits; §PM-1 disables it
preset 2of3-heir
seats bacon slice flag slice
role creator=creator:B
role bob=cosigner:M
role bob=heir:M
role carol=cosigner:F
exit 0
kit creator (creator):
kit bob (co-signer):
kit bob (heir):
kit carol (co-signer):
```

```mr-row PM-04 probe D: Heir and Executor on one row
preset owner-heir
seats bacon zebra
role creator=creator:B
role heir1=heir:P
role heir1=helper
exit 0
kit creator (creator):
kit heir1 (heir):
kit heir1 (helper):
```

```mr-row PM-05 probe E: one Heir set on both heir seats
preset 3of5-2heirs
seats bacon slice flag summer they gas zebra
role creator=creator:B,M,F,N,O
role bob=heir:G,P
exit 0
kit creator (creator):
kit bob (heir):
```

```mr-row PM-06 b1 P4: the Creator with a second role; §PM-3 item 5 pre-empts it
preset owner-heir
seats bacon zebra
role creator=creator:B
role creator=heir:P
exit 1
err mr: role creator=heir: creator is the creator, and the creator holds no other role: give creator one `--role` value, `creator=creator:LETTERS` with every seed creator's kit holds, or, when `--root` or `--root-letters` lets creator regrow a spending path of every refuge, `creator=creator`
```

```mr-row PM-07 b1 P7: two values for one token and role; the GUI never sends it
preset 3of5-2heirs
seats bacon slice flag summer they gas zebra
role creator=creator:B,M,F,N,O
role bob=heir:G
role bob=heir:P
exit 1
err mr: two `--role` values for bob as heir: list every letter in one value
```

```mr-row PM-08 an Heir who is also the Executor keeping another Heir's card
preset 3of5-2heirs
seats bacon slice flag summer they gas zebra
role creator=creator:B,M,F,N,O
role heir1=heir:G
role heir1=helper
role heir2=heir:P
heir-card heir1=sealed
heir-card heir2=executor:heir1
exit 0
kit creator (creator):
kit heir1 (heir):
kit heir1 (helper):
kit heir2 (heir):
```

```mr-row PM-09 the one reachable refusal: an Heir whose mode names a row that unticked Executor
preset owner-heir
seats bacon zebra
role creator=creator:B
role heir1=heir:P
heir-card heir1=executor:
exit 1
err mr: `--heir-card` value 1: the executor names no helper role and no executor role without letters (the run declares no helper role and no executor role without letters)
```

```mr-row PM-10 probe A on the -tr form
preset 2of3-heir-tr
seats bacon slice flag gas
role creator=creator:B
role bob=cosigner:M,F
role bob=heir:G
exit 0
kit creator (creator):
kit bob (co-signer):
kit bob (heir):
err~ warning: Jade cannot sign this set's tap leaves
```

```mr-row PM-11 mr's own heir check, per kit: one Heir kit of two Keys
preset 2of3-heir
seats bacon slice flag gas
role creator=creator:B
role heir1=heir:M,F,G
heir-card heir1=sealed
exit 1
err~ mr: heir heir1's kit spends today: its seeds satisfy a path of slot 0 that is open for a deposit at the tip at epoch 0 (@1 + @2)
```

```mr-row PM-12 a Co-signer who is also the Executor keeping the Heir's card
preset 2of3-heir
seats bacon slice flag gas
role creator=creator:B
role cosigner1=cosigner:M
role cosigner1=helper
role cosigner2=cosigner:F
role heir1=heir:G
heir-card heir1=executor:cosigner1
exit 0
kit creator (creator):
kit cosigner1 (co-signer):
kit cosigner1 (helper):
kit cosigner2 (co-signer):
kit heir1 (heir):
```

**Which mr refusals can a Preset request reach that no gate item pre-empts?** Of mr's
role and heir-card refusals, one: PM-09's, reached by an Heir whose card mode names a
row that has since unticked Executor or been removed. Step 2's gate does not wait for
it, and step 3's path call shows mr's refusal (today's behaviour, D24-E33 (8),
at design/SPEC_ui_refugium_wallet.md:4542-4546 "An heir whose mode names a row that"). Every other one is pre-empted:
- no Creator, two Creators, the Creator's second role (PM-06): §PM-3 items 3, 4 and 5;
- a value that lists no seed: item 6;
- a listed letter no seat uses: item 8; a seat with no letter: item 7;
- an heir kit that spends today or holds every seat (PM-11): item 9, which judges the
  union of the row's sets and so, with item 5 for a row with Creator ticked, refuses everything mr's per-kit check refuses;
- two values for one token and role (PM-07): never sent, since a row ticks each role
  once and tokens are one per row;
- a helper value with letters: never sent (`<token>=helper`).
mr's refusals at Mint that do not concern roles (key records, consents at step 4) are
unchanged by this file.

## PM-9 Errata (rulings against SPEC_ui, S4 and S5 text)

One line each: the text, the ruling, why (Brian's words, or the architect's).

- **PE-1 (R5).** SPEC_ui's step table "`role` = one value per participant"
  (at design/SPEC_ui_refugium_wallet.md:4323 "one value per participant"): one value per ticked role (§PM-5). Why (Brian 2026-11-05): "if one person has multiple roles, each role gets a kit".
- **PE-2 (R3).** "Role" and the role pills, and the one "Seeds this person keeps" set
  (at design/SPEC_ui_refugium_wallet.md:4518-4519 "the role pills Creator, Co-signer, Heir and Executor"), and the instruction's "Pick their role"
  (at design/SPEC_ui_refugium_wallet.md:4490 "Pick their role and type their name."): "Roles" checkboxes, one set per seat-holding role, PT-6 (§PM-1). Why: "One person may have more than one role." and walk Q14 "one seed per ROLE".
- **PE-3 (R3).** "A row that takes the Executor role loses its ticks"
  (at design/SPEC_ui_refugium_wallet.md:4530-4531 "that takes the Executor role loses its ticks"), and "Key fields after a change"'s "an Executor role's untick included"
  (at design/SPEC_ui_refugium_wallet.md:5148 "an Executor role's untick included"): unticking any role unticks its set's letters (§PM-2). Why (architect R3): a letter moved to another role would silently change which kit, and so which safety rule, holds a seed.
- **PE-4 (R3).** D24-E33 (8)'s "a row that is no longer an Executor (it took another role, or was removed)" and "if that row takes the Executor role again"
  (at design/SPEC_ui_refugium_wallet.md:4545-4547 "is no longer an Executor (it took another role, or was removed)"): read "a row with Executor no longer ticked (it unticked it, or was removed)" and "if that row ticks Executor again". Why: "One person may have more than one role."
- **PE-5 (R4, walk Q1, Q6).** "Step 2's gate"
  (at design/SPEC_ui_refugium_wallet.md:4592-4612 "The first-of order is: no row, role, no Creator, second Creator, seeds, seat, letter, heir."), "every row but an Executor's has at least one ticked letter", and "An heir's seeds" "the letters it ticks"
  (at design/SPEC_ui_refugium_wallet.md:4620 "the seats filled by the letters it ticks"): §PM-3's nine items (new item 5; items 6 and 8 per role) and §PM-4's union. Why: Q1 "A" (the Creator holds no other role); Q6 "A. If a creator really wants this they'd create a fake person and give one person their own kit and the fake person kit."
- **PE-6 (architect Q2).** Item 4 "Mint makes one card (mr1) and the kit notes of each person at step 2: <k> kits." with <k> the number of rows
  (at design/SPEC_ui_refugium_wallet.md:4772-4773 "the number of step 2's rows"): AT-ITEM4, <k> the number of `role` values. Why: "if one person has multiple roles, each role gets a kit".
- **PE-7 (R5, S4-8).** "Tokens, not names"'s "a row's number is fixed when it takes its role"
  (at design/SPEC_ui_refugium_wallet.md:4811 "a row's number is fixed when it takes its role"): a row holds one number per ticked role and its token is its first role's (§PM-1). Why: "One person may have more than one role."
- **PE-8 (K2).** The kit card title "<row title>'s kit"
  (at design/SPEC_ui_refugium_wallet.md:5048 "(card title role), for the row whose token is the kit's"): for a row with more than one kit, "<row title>'s kit (<Role>)" (§PM-6). Why (walk K2): "A". The S6 kits spec carries the text; this line only states the rule for Preset kits.
- **PE-9 (R7).** S4's "The preset entry … is unchanged"
  (at design/SPEC_w14s2_s4_create.md:20-21 "The preset entry (step 1's three preset cards and everything after them) is unchanged") and Q3's "the preset entry is untouched"
  (at design/SPEC_w14s2_s4_create.md:1365 "the preset entry is untouched"), and S5's "It does not change the preset entry"
  (at design/SPEC_w14s2_s5_seeds.md:26 "It does not change the preset entry"), "The preset entry, Guided's and Advanced's steps 1 to 3"
  (at design/SPEC_w14s2_s5_seeds.md:354 "The preset entry, Guided's and Advanced's steps 1 to 3") and its letters ruling, "the preset entry keeps today's letters"
  (at design/SPEC_w14s2_s5_seeds.md:622 "preset entry keeps today's letters"): true for those phases; this phase changes the Preset entry's multi-role rows. Each line now ends with a pointer to this file. Why: Brian 2026-11-06, "A person can be assigned a role via preset or Chinese menu."

No spec text affected: Q7 (§PM-7 adds lines, contradicting none).

## PM-10 Tests

**Existing tests that change** (the gate checks each name exists):

| Test | Why |
|---|---|
| refugium-view create_round::create_step2_role_values | §PM-5: one value per ticked role, each with its own set's letters |
| refugium-view create_round::step2_gate_order | §PM-3: item 5 (the Creator's other role) between items 4 and 6 |
| refugium-view create_round::step2_gate_notices | §PM-3: notices under the set they name; item 5 under the card |
| refugium-view create_round::step2_letter_loss | §PM-2: the Executor leg becomes "unticking a role unticks its set" |
| refugium-view create_round::mint_summary_example | §PM-6: item 4 is AT-ITEM4 ("one kit per role: 2 kits.") |
| refugium-view create_round::mint_summary_heir_modes | §PM-6: item 4 is AT-ITEM4 ("3 kits.", "1 kit.") |
| refugium-view create_round::create_disclosures_state | §PM-6: kit notes disclosures keyed per kit, not per token |
| refugium-view create_round::create_texts_are_the_specs | §PM-12 item 1: its table gains PT-1 to PT-6 and AT-ITEM4 and loses the retired item 4 text; it reads them from SPEC_ui |
| mr-gui create_round_behaviour::create_step2_rows_on_screen | §PM-1: "Roles" and checkboxes for "Role" and pills |
| mr-gui create_round_behaviour::create_step4_summary_on_screen | §PM-6: item 4's text |
| refugium-view create_menu::s4_secondary_date_mint_refusal | §PM-13 A1: Mint's refusal reads "at least 456 days" |
| refugium-view create_menu::s4_editor_field_refusals | §PM-13 A4: the Blocks after Mint hint gains its sentence under 4,800 blocks |
| refugium-view create_menu::s4_path_summaries | §PM-13 A7: gains a 1-block Not before ("1 block after Mint") |
| refugium-view create_menu::s4_shapes_file | §PM-13 A2: classic is set on a refuge that has a lock; a lock-less refuge's classic is disabled |
| refugium-view create_menu::slot_table_notice_legs | §PM-13 A2: each leg's refuge keeps a lock while classic is chosen |
| refugium-view create_menu::s4p_page_intros_and_statuses | §PM-13 A11: step 2's Build my own intro names executors |
| refugium-view create_menu::gate_limit_legs | §PM-13 A12: items 10 and 13 read "remove people who hold a key" / "a person who holds a key" |
| refugium-view create_menu::s4_picker_type_gating | §PM-13 A15: the heir pills' none-or-several reason reads "Tick one person, an heir." |
| mr-gui create_menu_behaviour::s4_editor_on_screen | §PM-13 A15: the reason line under the pills reads "Decaying multisig: Tick at least two people." |
| refugium-view create_menu::s4_people_gate_order | §PM-13 A16: Build my own's item 4 reads "Only one person can be the Creator: untick Creator for Bob." |
| mr-gui create_round_behaviour::create_step2_gate_on_screen | §PM-13 A16: the bar and notice of item 4 read "Only one person can be the Creator: untick Creator for Cy." |

The tests that call `set_role`, `role()`, `toggle_kit_letter` or `kit_letters` change
with the model's API (23 in create_round.rs); which API replaces them is the plan's call
(R7: reusing `menu::people::People` is a suggestion).

**New tests** (TRACE row names; refugium-view `tests/create_round.rs` unless marked mr-gui
`tests/create_round_behaviour.rs`). Each is RED before its build step:

| Test | Asserts |
|---|---|
| pm_roles_checkboxes | §PM-1: "Roles" and the four checkboxes; ticking two roles gives two sets in the order Creator, Co-signer, Heir; one set labelled "Seeds this person keeps", two labelled PT-3; Executor has no set; PT-6 |
| pm_cosigner_disabled_on_owner_heir | §PM-1: on `owner-heir` and `owner-heir-tr` Co-signer is disabled on every row with PT-1 as reason, a tick on it does nothing; enabled on the other four presets; Creator, Heir, Executor enabled on all six |
| pm_preset_change_unticks_cosigner | §PM-2: a Co-signer-and-Heir row on `2of3-heir` switched to `owner-heir` keeps Heir and its set, loses Co-signer and its letters; a Co-signer-only row then gives "Pick a role for <row title>."; the same preset re-chosen unticks nothing |
| pm_letter_one_set_per_row | §PM-1: Bob's Co-signer M disables M in his Heir set with PT-2's Example text, and G the other way; a letter in two rows' sets is allowed |
| pm_untick_role_clears_its_set | §PM-2: unticking Heir unticks G alone; the Heir seat then has no seed and its key field clears; Co-signer's M and its key stay; re-ticking Heir gives an empty set; an heir's card mode set to Open before the untick is Open after the re-tick (§PM-2) |
| pm_titles_tokens_numbers | §PM-1: Bob Co-signer and Heir is "Co-signer 1" while unnamed, token `cosigner1`, holds Heir 1; a later Heir-only row is `heir2`; unticking Co-signer makes Bob `heir1` |
| pm_gate_items | §PM-3: each of items 4 (§PM-13 A16's text), 5, 6 (both texts, a Co-signer-and-Executor row gives PT-4), 8 (both texts, a Co-signer-and-Executor row gives PT-5) in order, with notices placed as stated |
| pm_heir_union | §PM-4: Bob Co-signer M,F and Heir G on `2of3-heir` and `2of3-heir-tr` refused with the Example's WT-HEIR text under his Co-signer set; Co-signer M and Heir G passes; `3of5-2heirs` Co-signer M,F,N and Heir G refused, M,F and G passes |
| pm_request_values | §PM-5: the Example's request equals row PM-01's; PM-04's and PM-12's values; an Heir naming a row that unticked Executor sends `executor:` |
| pm_item4_role_count | §PM-6: "one kit per role: 4 kits." for the Example, "1 kit." for one Creator row |
| pm_row_title_lists | §PM-6: the Example's seat pills read "B · Alice", "M · Bob", "F · Carol", "G · Bob" |
| pm_kit_titles_and_notes | §PM-6: step 5 titles "Bob's kit (Co-signer)", "Bob's kit (Heir)", "Alice's kit"; opening one of Bob's notes opens no other |
| create_menu pm_s4_classic_needs_lock | §PM-13 A2: Build my own, Advanced: a refuge none of whose paths is a Decaying multisig or has its wait or Not before box ticked shows classic disabled with A2's reason; ticking a wait box enables it; with classic chosen, unticking the last wait or Not before box makes the pill none and counts as a step 3 change; switching Waits counted in, or emptying the wait field, keeps classic |
| create_menu pm_s4_picker_reason_lines | §PM-13 A15: with one heir ticked `picker_reason_lines()` is exactly ["Decaying multisig: Tick at least two people.", "Emergency key: For you alone: tick only Alice."]; with none ticked it is exactly ["Primary heir and Secondary heir: Tick one person, an heir.", "Multisig: Tick at least one person.", "Decaying multisig: Tick at least two people.", "Emergency key: For you alone: tick only Alice."]; `picker_pill_reason(PrimaryHeir)` stays "Tick one person, an heir." |
| mr-gui pm_step2_multi_role_on_screen | §PM-1 drawn: the checkboxes, two labelled sets, a disabled letter's hint line above that set's seeds notice, the disabled Co-signer's line on `owner-heir` with the not-allowed cursor |

## PM-11 Wording review

Drafted texts (memory wording-review-deferred: auto-approved, one review after all
specs; FOLLOWUPS `preset-wording-review`):
- `PT-1` disabled Co-signer reason (walk Q3's example, with a full stop).
- `PT-2` disabled letter reason.
- `PT-3` a set's label when a row has two or more sets.
- `PT-4` the seeds item for a row with two or more ticked roles.
- `PT-5` the letter item in K2's form.
- `PT-6` step 2's instruction ("Tick their roles", as S4-3's).
- The S4 texts §PM-13 drafts (A2's classic reason, A4's hint sentence, A11's step 2 intro,
  A12's items 10 and 13, A15's heir pills' reason, A16's item 4), and A1's "456 days". They have no PT id; the wording review
  reads them in design/SPEC_w14s2_s4_create.md.

## PM-12 Build impact (FOLLOWUPS lines)

1. (`owed-to-build`, `preset-spec-ui-texts`) SPEC_ui §8.3 takes PE-1 to PE-7's texts
   and PT-1 to PT-6, and a pointer "Multi-role rows of the Preset entry are specified in
   design/SPEC_preset_multi_role.md.", so `create_texts_are_the_specs` keeps reading
   every Create text from SPEC_ui. Closed by the build's GREEN commit.
2. (`owed-to-build`, existing `s4-wd-s1-m1-kit-notes-disclosure`) kit notes keyed per
   kit (§PM-6).
3. No `mr` or `md-cli` flag or printed text changes: no toolkit manual change.
4. (`deferred-minor`, `preset-mr-heir-check-per-kit`) architect O4: propose to mr's
   FOLLOWUPS a Minor, "§5c heir check per role value, not per name" (rows PM-02, PM-10);
   no mr change in this phase.
5. Carried, still open: `s6-emergency-key-own-kit` (a separate emergency-key kit for the
   Creator; walk Q1 left it filed; architect O7, Brian's word needed). This file decides
   nothing about it; its line is on branch spec/w14s2-s6.
6. Stay with this phase's build (architect O2): the nine group E nits and
   `s4-mut-gui-focus-survivors`.
7. (`owed-to-build`, `preset-s4-minors-build`) the code for §PM-13 A1, A2, A4, A7, A11
   and A12 (run.rs's refusal text, the classic pill, the hint, the singular phrases, the
   step 2 intro, gate items 10 and 13), with §PM-10's create_menu rows. Closed by the
   build's GREEN commit.

## PM-13 Rulings: the heir card mode, and the S4 spec Minors

Architect report design/agent-reports/architect-preset-spec-stops.md.

- **An heir's card mode after Heir is unticked and ticked again: kept** (§PM-2). The
  row keeps the mode it had; it does not return to Sealed. Why: today's code in both
  entries already keeps it, since only the mode's own control writes it (at crates/refugium-view/src/create/mod.rs:2308 "pub fn set_heir_card"),
  and the summary before Mint names each heir's mode (at crates/refugium-view/src/create/mod.rs:3817 "match r.heir_card {"),
  so a kept mode cannot reach a card unseen; a reset would cost a re-click after every
  stray untick (memory minimize-user-work).
- **The 18 group A S4 spec Minors are ruled here** (architect s4-close Q1, (at coord:coordinator/agent-reports/architect-s4-close.md@1c4df22b:13 "The 18 spec lines go to")).
  Their code is §PM-12 item 7; the drafted texts go to the wording review (§PM-11).
  - A1 (`s4-spec-r1-m1-same-utc-day`, `s4-spec-r3-2`, `s4-spec-r4-6`): Mint's refusal
    reads "456 days" (at design/SPEC_w14s2_s4_create.md:687 "its date must be at least 456 days after the current block's time").
    The check is 39,321,000 s, 455.104 days (at crates/refugium-view/src/create/run.rs:109 "SECONDARY_DATE_GAP: u64 = 39_321_000"):
    every refused date is under 456 days out, and every date 456 days out passes. m1's
    other half is already in the spec (at design/SPEC_w14s2_s4_create.md:368 "past any Mint on the same UTC day").
    The Date field's "at least 455 days after Mint" stays: Mint enforces it.
  - A2 (`s4-spec-r1-m2-classic-needs-lock`, `s4-spec-r4-2`): classic is disabled, with
    a reason, on a refuge with no lock (at design/SPEC_w14s2_s4_create.md:623 "Classic needs a lock: give one of this refuge's spending paths a wait or a Not before.").
    mr refuses classic without one (at mr:crates/mr-codec/src/rows.rs@93643997:467 "if lock_units(&walk.units).is_empty()").
    A chosen classic then becomes none, as a disabled type pill stops being chosen (at design/SPEC_w14s2_s4_create.md:284 "it is no longer chosen").
  - A3 (`s4-spec-r1-m4-pill-and-field-undecided`): stale; both halves are in the spec
    (S4-5's pill rule above and (at design/SPEC_w14s2_s4_create.md:352 "Choosing the other pill empties the field"))
    and in the code (at crates/refugium-view/src/create/menu/path.rs:404 "self.nb.clear();").
  - A4 (`s4-spec-r1-m5-not-before-low-blocks-hint`): under 4,800 blocks the Blocks after
    Mint hint adds a sentence (at design/SPEC_w14s2_s4_create.md:361 "the card may start this refuge at its next epoch").
    Mint's lead is 30 days (at design/SPEC_ui_refugium_wallet.md:4817 "`min_lead` 30"),
    which mr's `current` counts at 540 s a block, 4,800 blocks (at mr:crates/mr-codec/src/current.rs@93643997:10 "seconds exactly when v");
    Mint's create starts epoch 0 from 4,320 blocks (run 2026-11-07, mr 93643997; row
    (at design/SPEC_w14s2_s4_create.md:865 "mr's first receivable epoch is 1") at 4,319 and 4,320).
    "May" is true under both counts. The Date pill's case is filed
    (`preset-s4-date-not-before-lead`).
  - A5 (`s4-spec-r1-m6-epoch-move-no-warning`): moved to the S3 spec with
    `s4-spec-r3-3`, which owns W84's epoch move text; still deferred-minor.
  - A6 (`s4-spec-r1-m7-ui-spec-lists`): SPEC_ui §8.3 names Build my own's `shapes` and
    its fifth consent, `hot_cold_seed` (at design/SPEC_ui_refugium_wallet.md:4831 "Build my own sets `shapes`").
  - A7 (`s4-spec-r1-n1-singular-days-blocks`): at 1 the phrases are singular (at design/SPEC_w14s2_s4_create.md:405 "1 block after Mint").
  - A8 (`s4-spec-r1-n3-vault-refuge-number`): the example is refuge 0, shape 0, as row
    S4-M01 (at design/SPEC_w14s2_s4_create.md:701 "e.g. `refuge 0").
  - A9 (`s4-spec-r1-n4-who-is-who-join`): emergency seats join in seat order, as the code
    builds them (at design/SPEC_w14s2_s4_create.md:715 "for each emergency seat, in seat order,").
  - A10 (`s4-spec-r1-n5-secondary-heir-range-2038`): ratified, no change. From
    2036-10-20 a Secondary heir's Date range is empty; Blocks after Mint still works.
  - A11 (`s4-spec-r1-n6-step2-intro-executors`): step 2's intro names executors (at design/SPEC_w14s2_s4_create.md:106 "hold a key or be an executor").
  - A12 (`s4-spec-r2-m3-gate10-remedy`, `s4-spec-r4-3`): gate item 10 asks to remove
    people who hold a key until 16 or fewer seeds remain, and offers the emergency key
    remedy only at 17 (at design/SPEC_w14s2_s4_create.md:519 "until it needs 16 or fewer"); item 13 says
    a person who holds a key (at design/SPEC_w14s2_s4_create.md:523 "or remove a person who holds a key at step 2.").
  - A13 (`s4-spec-r2-n2-letter-help-wording`): superseded; S5 replaces the help (at design/SPEC_w14s2_s5_seeds.md:186 "replaces S4-7's (erratum S5-E6)").
  - A14 (`s4-spec-r3-5`): ratified, no change; the spec states the letters (at design/SPEC_w14s2_s4_create.md:646 "A person with no main seed seat lists only their emergency seed's letter").
  - A15 (`s4-picker-reason-lines`, architect walk-2of3 Q3 and Q4): the disabled type pills' reasons
    stand under the pills one line per distinct reason, in pill order, each led by the names of the
    pills it disables (erratum (at design/SPEC_w14s2_s4_create.md:290 "one line per distinct")); a pill's spoken description
    stays its reason alone; the heir pills' none-or-several reason reads "Tick one person, an heir."
    (PROVISIONAL, §PM-11). The model gives the lines as `CreateModel::picker_reason_lines() -> Vec<String>`.
  - A16 (`preset-spec-r1-m1-creator-item4-advice`, both entries): step 2's gate item 4 reads "Only one
    person can be the Creator: untick Creator for <row title>." (PROVISIONAL, §PM-11; erratum (at design/SPEC_w14s2_s4_create.md:166 "untick Creator for <row title>")).
    "Pick another role" left Creator ticked, so item 4 still applied. `ONLY_ONE_CREATOR` is shared, so
    Build my own's gate takes the text too.

## PM-14 What the gate checks and does not

`scripts/preset-spec-gate.sh` checks:
- every `(at <ref>:<line> "<anchor>")` cite: the line holds the anchor (`mr:` and
  `coord:` refs read those repositories at the named commit);
- every walk-ruled text: in its walk-note line, and in a ```text block here;
- every test name in §PM-10's "Existing tests that change";
- every `mr-row`, run against the installed `mr` (exit, exact kit headers, output lines);
- every `PT-` block is listed in §PM-11 and every listed id has a block;
- no placeholder (an open bracket followed by TBD) is left.
`--self-test` plants one fault per check (ten plants).

It does **not** check: screen layout, spoken texts or wording beyond the walk-ruled
texts; whether a rule is wise; that the GUI's gate refuses what §PM-3 and §PM-4 say (the
GUI is unbuilt; rows PM-02, PM-03 and PM-10 show mr mints what only the GUI refuses);
the 580-run heir table behind "An heir's seeds" (not re-run); the FOLLOWUPS lines this
file closes or files; cites written without `(at …)`; the new tests (they do not exist
yet); the S6 kits spec (on its own branch); the toolkit manual.
