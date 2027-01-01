# SPEC W-14 Stage 2 S4: Create's "Build my own" entry, its refuges and the spending-path menu

**Erratum, 2027-01-01.** In S4-5 the picker assigns one or more keys per person on a Multisig or Decaying path. The defaults, limits and thresholds use the number of keys. S4-6 counts each holder’s keys for warnings A and B and items 7 and 10. See the coordinator’s `design/SPEC_several_keys_per_person_v0_1.md`.

Status: draft 1 for review (spec round 1). Every value this author chose is marked
PROVISIONAL with its question number (§S4-14). Branch `spec/w14s2-s4`, base
origin/main b1b2d1c.

## S4-0 Form, scope and sources

**Form: a delta file, not an edit of SPEC_ui §8.** SPEC_ui is one 7,439-line file;
this change adds a second Create entry with its own steps 2 to 4 and leaves the preset
entry's text as it is (§S4-1). A separate file keeps the review and the gate
(`scripts/s4-spec-gate.sh`) to the new text. When the build lands, SPEC_ui §8.3 gets one
pointer line under its title (S4-13 item 1), and this file is SPEC_ui's for the
"Build my own" entry.

**What this delta does.** Create gets a fourth card at step 1, **Build my own**. That
entry asks for people and roles first, then the card's refuges on a plane, each refuge
made of spending paths picked from a menu. The seeds, seats, letters and templates are
derived from those choices and shown (U7). The entry then makes one `mr create --shapes`
call. The preset entry (step 1's three preset cards and everything after them) is
unchanged, because the presets are frozen (W71). Multi-role rows of the preset entry: design/SPEC_preset_multi_role.md.

**What it does not do.** It does not specify mr. mr's S2 lines are quoted as the
installed mr prints them. The reminder is the wallet's (S3: 50% of the next watched path's opening, or 3 months before an after() path's height); this file computes none (S4-9).
It does not touch seeds (S5) or kits (S6). Step 5's plate plan, step 4's Mint job and
consents, and steps 6 to 9 work as SPEC_ui says, except where this file says otherwise.

**Sources.**
- The binding rulings are the brief's: Brian's 2026-11-05 brainstorm in coordinator
  `status/design-q-heir-deadline-choice.md` ("Brainstorm 2026-11-05"), which supersede
  W96's values for the menu.
- Staging S4 and the rulings U2 and U7 to U19 come from `design/W14S2_STAGING.md` on
  origin/design/w14s2-staging.
- The walk's W items are in coordinator `handoffs/w14s2-gui-walk.md`.

The gate checks every W and U number this file names against those two files.

**Pins.** (mr superseded by the re-baselined pin below.) The texts were run on the installed `mr 0.1.0-alpha.1 (34e5a635)` (mr #152,
S2). rw pins mr-codec at d954848b today (`Cargo.lock`). The build bumps the pin to S2's
merge or to S2b's once S2b merges, and at or after mr's creator-warning FIX (S4-13
item 2), the one mr change this entry needs (S4-6 Warning D). No request field is
added: `CreateRequest` already has `shapes` and `hot_cold_seed`
(at crates/mr-codec/src/app/request.rs@34e5a635:198 "pub hot_cold_seed: bool").

**Re-baselined pin (2026-11-23).** The `mr-row` outputs below were re-run on the installed `mr 0.1.0-alpha.2 (34300ff2)` (errata E88 block waits, E92 `--seeds -`); `scripts/spec-gates.sh` refuses to run on any other `mr`.

**The example.** The examples use only signet test wallets. Records come from
`m15_offline::record(word, j)` (mr tests): the 24-word phrase of one repeated word, at
`m/270028'/1'/<j>'`. The gate derives each record with `mnemonic convert`. The tip is
SPEC_ui §8.3's, 324,700 / 1,790,985,704. The people:

| Person | Role | Main seed | Letter |
|---|---|---|---|
| Alice | Creator | bacon | B |
| Alice | emergency key | flag | F |
| Bob | Heir | gas | G |
| Carol | Heir | zebra | P |
| Dave | Co-signer | slice | M |

The flag seed is Alice's emergency key, a second seed of Alice's (U16, W92).

## S4-1 Step 1: the fourth card

Step 1's cards (at design/SPEC_ui_refugium_wallet.md:4526 "Step 1's cards") get a fourth
card after the presets, in Guided and in Advanced. The cards-per-row rule is unchanged:
the card takes the next place. It is a radio button of the same group.
- Title: "Build my own".
- Lines, in body role, one per line:
  - "You choose the people first, then each refuge and who can spend from it."
  - "Up to 8 refuges on one card."
- It has no "Details" disclosure.

Picking it makes the setup's entry **Build my own**. Picking a preset card makes the
entry **Preset**, as today. The rail and steps 2 to 10 then follow the entry (S4-2).

A switch between the two entries keeps each entry's inputs separately for the session. A draft saved in Build my own does not keep the Preset seat choices: after loading it, a switch to a preset starts the Preset seat choices empty, and after loading a draft saved in a preset, a switch to Build my own starts its first-word checks unticked. (Every draft keeps Build my own's letters.)
It clears every key field, as a step 1 change does today
(at design/SPEC_ui_refugium_wallet.md:5270 "A change to step 1 (preset or slot table) clears every").

Step 1's reason text "Pick a refuge for this Refugium first." stays while no card is chosen.

Step 1's page title stays "Who can spend, and when?". Its intro, for both entries, becomes (PROVISIONAL, Q3): "Pick a ready-made refuge, or build your own from the people who will hold keys. Refugium can make a setup only while you have no other Refugium card: another card puts its keys on the same paths ("Other Refugium cards", at Seeds and keys)."

## S4-2 The rail, kickers and action bar for Build my own

Build my own has ten steps (PROVISIONAL, Q3):

| Disc | Rail title | Page title |
|---|---|---|
| 1 | Setup | Who can spend, and when? |
| 2 | People and roles | Who is in this Refugium? |
| 3 | Refuges | What goes in each refuge? |
| 4 | Seeds and keys | Bring each seat's public key |
| 5 | Check and mint | Check, then mint the card |
| 6 | Plate plan | What each kit gets |
| 7 | Engrave | (disabled) |
| 8 | Closing sitting | (disabled) |
| 9 | Register signers | (disabled) |
| 10 | First address | (disabled) |

**Kickers.** Each page's kicker reads "CREATE A REFUGIUM · STEP <n> OF 10", spoken "Step <n> of 10" [D24-E37].

**Disabled steps.** Steps 7 to 10 are disabled with today's reason, "Engraving, the
closing sitting, signer registration and the first address are not part of this
version."

**Intros.**
- Step 2: "Add everyone who will hold a key or be an executor, starting with yourself, and tick each one's
  roles. Names stay on this computer and never go on a card or plate."
- Step 3: "A refuge is one wallet with its own coins. Put each refuge where it fits:
  small and cheap to spend at the top, large and costlier to spend at the bottom. Then
  say who can spend from it, and when."
- Steps 4 to 6 keep today's step 3 to 5 intros. Step 5's intro reads "steps 1 to 4" in
  place of "steps 1 to 3".

**Action bar.** It follows today's rule
(at design/SPEC_ui_refugium_wallet.md:4490 "The action bar"), with Build my own's rail
titles:
- "Continue to People and roles", "Continue to Refuges", "Continue to Seeds and keys",
  "Continue to Check and mint".
- "Back to Setup", "Back to People and roles", "Back to Refuges", "Back to Seeds and
  keys", "Back to Check and mint".

Step 4 has no gate of its own, as step 3 has today. Step 5's Mint and step 6's Save act
as today's steps 4 and 5.

**Rail statuses** (at design/SPEC_ui_refugium_wallet.md:4476 "The rail"). They map one
step on:
- Step 1 is done while a card is chosen.
- Step 2 is done while S4-3's gate passes.
- Step 3 is done while S4-6's gate passes.
- Steps 4 and 5 follow today's step 3 and 4 rules.

## S4-3 Step 2: People and roles (Build my own)

Step 2's page is today's "People" part only
(at design/SPEC_ui_refugium_wallet.md:4617 "Step 2's page"), with three changes.
- It has no "Your setup at a glance" card, no letter help, no letter table, no "Seeds
  this person keeps" ticks and no seat pickers. Letters move to step 4 (S4-7).
- The instruction reads "Add each person who will hold a key, starting with yourself.
  Tick their roles and type their name."
- Each row is the same card, in this order: the row title and "Remove"; "Roles" and
  four checkboxes, Creator, Co-signer, Heir and Executor; "Name" and the name field; for
  a row with Heir ticked, "How this heir's card is kept" with its pills and lines,
  unchanged, except that it offers no "Executor: <row title>" pill for the row itself
  (an heir who keeps their own card is the Open mode).

**Roles.** A person has one or more roles, ticked from Creator, Co-signer, Heir and
Executor (Brian 2026-11-05: "One person may have more than one role."; W2's "role(s)").
The Creator holds no other role: mr refuses one (row S4-M14), and the Creator's own
seeds already sign every type of path but an heir's (PROVISIONAL, Q18). Any other person
may tick any of Co-signer, Heir and Executor. A person keeps one seed whatever their
roles: each of their roles but Executor lists it, and mr makes one kit per role, each
with its own plate of that seed (rows S4-M15, S4-M15b).

**Rows and titles.**
- A new Create starts with one Creator row, as today.
- "Add a person" (a secondary button, below the last row) adds a row with no role.
- The row title is the name as typed (trimmed of outer spaces), or today's fallback
  ("Creator", "Heir <n>", …) of its first role in the order Creator, Co-signer, Heir,
  Executor. Every later step names people by their row title.

**Step 2's gate.** The reason in the bar is the first of the following that applies:
1. "Add a participant first." (no row; unchanged)
2. "Pick a role for <row title>." (unchanged)
3. "Make one person the Creator: the one making this setup, who keeps a seed of it."
   (unchanged)
4. "Only one person can be the Creator: untick Creator for <row title>." (erratum: Preset spec §PM-13 A16)
5. "<row title> is the Creator, who holds no other role: untick their other roles." (a
   Creator row with another role ticked; row S4-M14; PROVISIONAL, Q18)
6. "Two people are called "<row title>": give each their own name." when the two titles
   are equal, and "Two people are called "<earlier row title>" and "<later row title>":
   names that differ only in capitals count as one. Give each their own name." when they
   differ only in letter case. The later row is the first row, in row order, whose title
   equals an earlier row's title compared ignoring letter case (each lowercased as Rust's
   `str::to_lowercase` does; PROVISIONAL, Q9); the earlier row is the lowest such row.

Items 2, 4, 5 and 6 also show as amber notices under the row they name (item 6 under
the later row), each its own
selectable block. This is today's rule
(at design/SPEC_ui_refugium_wallet.md:4729 "Step 2's gate").

**Changes at step 2 that touch step 3** (PROVISIONAL, Q20).
- Removing a row, or leaving Executor as its only role, removes every spending path the
  person is on, in every refuge. Step 3 then shows this notice, in amber at the top of
  the plane, until the next change at step 3:
  "Removing <row title> removed <n> spending path(s), from <refuge names joined by ', '>."
  The notice says "spending path" for n = 1 and "spending paths" otherwise. "<row title>" is the row title before the change. When the person stays with Executor as their only role the notice reads "<row title> is now only an executor, so <n> spending path(s) <was|were> removed, from <refuge names joined by ', '>." "was" is used for n = 1 and "were" otherwise. Nothing shows when n = 0. Each such change adds its own notice below the earlier ones, in the order made, and all go at the next change at step 3. The refuge names are those of the refuges a path was removed from, each once, in plane order (S4-4), as their name fields read.
- Any other role change keeps the paths. If a kept path no longer fits its type, S4-6's
  gate says so.
- A name change renames the person everywhere.

## S4-4 Step 3: the plane

The page, after the kicker, title and intro, holds these parts in order.

**1. The bands.** Three band cards, stacked top to bottom:

| Band | Caption (hint role) | Offers |
|---|---|---|
| Everyday | "Small amounts you spend often: one key, no wait, the cheapest to spend." | "Add: <creator> alone, any time" |
| Middle | "Savings: a wait, a multisig, or both." | "Add: <creator> alone after a wait"; "Add: <creator> in a multisig"; "Add: a multisig with a wait" |
| Vault | "Most of your coins: heirs, an emergency key and long waits. The costliest to spend." | none |

Each band card has its title (card title role) and its caption. The axis lines are in
hint role: "Smaller pool, cheaper to spend" above the Everyday band and "Larger pool,
costlier to spend" below the Vault band (W76 to W78). Each band card then shows:
- its refuges, in the order they were added;
- its offers, as secondary buttons;
- "Add a refuge here", a secondary button.

`<creator>` is the Creator row's title. All captions and offer texts are PROVISIONAL, Q11.

**2. W22's warning** (U11), once, in the hint role with the info icon: "Dates are
estimates: a block height can be reached earlier or later than the date shown."

**Offers and the refuge count.** An offer adds a refuge to its band and fills its first
spending path (U8: offered, not filled until pressed; Q11):

| Offer | Type and people | Keys needed | Locks |
|---|---|---|---|
| Everyday | Multisig, the Creator | 1 | none |
| M1 | Multisig, the Creator | 1 | wait 13,140 blocks (U12) |
| M2 | Multisig, the Creator ticked, and the person picker opens on it (S4-5) | majority | none |
| M3 | as M2 | majority | wait 13,140 blocks |

"Add a refuge here" adds an empty refuge.

M2 and M3 add the refuge and open the person picker in it (S4-5) with the Creator ticked and the Multisig pill chosen. "Add this path" then adds a Multisig of the people ticked, needing the majority of them, and, for M3, a wait after each deposit of 13,140 blocks. The holder may choose another pill instead, which adds that type's defaults. "Cancel" on this first picker removes the refuge the offer added. M2 or M3 pressed while a picker is open first does what that picker's "Cancel" does (architect s4-build-choices-3 Q5). Everyday and M1 open neither the picker nor the editor, and leave an open picker or editor as it is (Q3).

A card holds at most 8 refuges (mr's 8 shapes). At 8 refuges, every offer and every
"Add a refuge here" is disabled with the reason (hint role, once, under the plane's
first band) "A card holds at most 8 refuges."

**The order of refuges.** Refuges are numbered in plane order: the Everyday band's
first, then the Middle's, then the Vault's, each band in the order it was added. This
order is the shapes file's (S4-8) and so mr's "refuge <k>".

**A refuge's card** (`panel-raised` ground, 1 px `line` border, radius 12 px, padding
16 px) holds, top to bottom:
- **"Refuge name"** (field label role) and its field. The default is the first of "<band>", "<band> 2", "<band> 3", … that no refuge on the card is named (PROVISIONAL, Q22).
- **Its spending paths**, one row each: "Spending path <j>: <the path's summary>"
  (S4-5), then "Edit" and "Remove", spoken "Edit spending path <j> of <refuge name>" and "Remove spending path <j> of <refuge name>". The rows are numbered 1 to m in the order they were
  added. This is the template's order (S4-8). mr may list a refuge's paths in another
  order, and its own lines keep its numbering (S4-9).
- **Its warnings** (S4-6), each in amber with the warning icon, each its own selectable
  block. Warning A's come first, then B's, then D's (architect s4-build-choices-4 Q3), then
  E's, then F's with its tick under it.
- **"Add the first spending path"** (W72) while the refuge has no path, and **"Add a
  spending path"** once it has one. Both are primary-styled secondary buttons that open
  the person picker (S4-5).
- **"Remove refuge"**, a quiet button, spoken "Remove <refuge name>". It removes the refuge and its paths, and closes the picker or editor open in it (architect s4-build-choices-3 Q4).

**Refuge names.** A name follows mr's rule: 1 to 40 characters, no control character (Rust's `char::is_control`), no
space at its start or end (Rust's `str::trim` must leave the name unchanged), unique on the card. When it breaks the rule, the field shows
the first that applies:
1. "Type a name for this refuge." (empty)
2. "A refuge name has at most 40 characters." (over 40; over 200 the field's length rule, UI §4.6.1, refuses and clears it instead)
3. "A refuge name cannot start or end with a space." (outer space)
4. "A refuge name cannot hold a tab, a line break or another control character."
5. "Another refuge is named "<name>": give each its own name." (a later refuge with an
   equal name)

The name goes into the shapes file's `name` line. It is not on the card, and the kit
notes print it as `refuge <k> "<name>"` (row S4-M02).

## S4-5 Adding and editing a spending path

### The person picker

"Add the first spending path" or "Add a spending path" opens a panel inside the refuge
card. It holds, in order:
1. The title "Who can sign this path?" (field label role).
2. One checkbox per person with a role other than Executor, in step 2's row order, each
   labelled with the row title.
3. The hint "A person who is only an executor keeps no seed, so they are not listed."
   This shows only while step 2 has a row whose only role is Executor.
4. The path types, as pills (S4-5 "The types").
5. "Add this path", a primary button.
6. "Cancel", a secondary button that closes the panel and changes nothing, except on the picker an M2 or M3 offer opened, where it also removes that offer's refuge (S4-4).

No person is ticked and no pill is chosen when the panel opens, except from M2 or M3 (S4-4: the Creator ticked and the Multisig pill chosen).

"Add this path" is disabled until a type pill is chosen, with the reason (hint role,
beside it) "Tick who signs, then pick a kind of path."

When the chosen pill becomes disabled (a change of ticks), it is no longer chosen, and "Add this path" is disabled with the reason above.

### The types

There are five types (the brief), in this order, as pills. Each type's info button (W41)
opens its text below the pills (PROVISIONAL, Q10): after each pill, a quiet button "About", spoken "About <type>" and enabled whatever its pill, shows that type's info text alone directly under the pill row; a second press hides it, and another type's button shows that type's text in its place (architect s4-build-choices-11 Q2). Each pill is enabled or disabled by
the people ticked, and the disabled pills' reasons stand under the pills, one line per distinct reason, in pill order: "<the names of the pills it disables, joined by ', ' with ' and ' before the last>: <reason>".
Each pill's spoken description stays its reason alone.

| Pill | Enabled when | Disabled reason |
|---|---|---|
| Primary heir | exactly one person is ticked and Heir is one of their roles | none ticked or several: "Tick one person, an heir." (PROVISIONAL); one non-heir: "<row title> is not an heir: tick Heir for them at step 2.", or, when they are the Creator, "<row title> is the Creator, who cannot also be an heir: tick an heir instead, or add one at step 2." |
| Secondary heir | as Primary heir | as Primary heir |
| Multisig | at least one person is ticked | "Tick at least one person." |
| Decaying multisig | at least two people are ticked | "Tick at least two people." |
| Emergency key | exactly one person is ticked and their role is Creator | "For you alone: tick only <creator>." (PROVISIONAL, Q15) |

**Info texts** (body role):
- **Primary heir:** "A primary heir, often a spouse, can spend alone once each coin has waited: by default 26,280 blocks (about 164 days) after it was deposited or last refreshed. Refreshing your coins (sending them to a new address of this refuge) starts the wait again."
- **Secondary heir:** "A secondary heir can spend alone only from a set block, by default 105,120 blocks (about 657 days) after you mint this card, and once each coin has waited 65,535 blocks (about 409 days), the longest wait Bitcoin allows. Before that block, move the refuge's coins to its next epoch: each epoch opens 52,560 blocks (about 328 days) later."
- **Multisig:** "These people sign together: the path needs as many of their keys as
  you choose. With one person, it is that person alone."
- **Decaying multisig:** "These people sign together, and once a coin has waited, fewer
  of their keys are needed."
- **Emergency key:** "A second key of yours, made from its own seed and kept apart from your main seed (some call it zenHodl). By default it can spend alone once each coin has waited 61,215 blocks (about 382 days), 4,320 blocks (about 27 days) less than a secondary heir's wait, so you can still move your coins if your main seed is lost."

### Defaults

"Add this path" adds the path with its type's defaults (from M3, a Multisig also gets a wait after each deposit of 13,140 blocks, S4-4), numbers it next in the refuge,
closes the panel and opens the path's editor. In the table, n is the number of people
ticked.

| Type | Keys needed | Wait after each deposit | Not before | Source |
|---|---|---|---|---|
| Primary heir | the heir | 26,280 blocks | off | brainstorm (supersedes W96's 13 months) |
| Secondary heir | the heir | 65,535 blocks | 105,120 blocks after Mint | brainstorm, U9, W81, W93 |
| Multisig | majority, floor(n/2)+1: 1, 2, 2, 3, 3, 4 … for n = 1, 2, 3, 4, 5, 6 … | off | off | brainstorm |
| Decaying multisig | at first the majority, floor(n/2)+1; after the wait, 1 | off; the decay wait is 52,560 blocks | off | brainstorm; for n ≠ 3, PROVISIONAL, Q4 |
| Emergency key | the Creator's emergency seed | 61,215 blocks | off | brainstorm |

Every wait is counted in blocks by default. Δ is 52,560 blocks, fixed, with no field
(U18).

### The path editor

The editor is shown under the path's row while it is open. "Edit" opens it, and "Done"
(a secondary button at its end) closes it. One editor is open at a time: opening another
closes this one. The editor holds, in order:

1. **"People:"** followed by the row titles, joined by ", " with " and " before the
   last. Under it, in the hint role: "To change who signs, remove this path and add it
   again." (PROVISIONAL, Q20)
2. **Keys** (only for Multisig with n ≥ 2, and for Decaying multisig).
   - Multisig: "Keys needed" with a stepper from 1 to n. Its buttons are spoken "Fewer keys" and "More keys".
   - Decaying multisig: "Keys needed at first" with a stepper from 2 to n, then "Keys
     needed after the wait" with a stepper from 1 to (keys at first − 1). Lowering the
     first value below the second lowers the second to (first − 1). The first stepper's
     buttons are spoken "Fewer keys at first" and "More keys at first", and the second's
     "Fewer keys after the wait" and "More keys after the wait".
3. **"Waits counted in"**, the pills "Blocks" and "Days". The choice holds for every
   wait of this path (both of BIP 68's units cannot meet in one path; row S4-M09).
   Switching empties every wait field of the path, and each then shows its refusal until
   it is filled (PROVISIONAL, Q6).
4. **"Wait before fewer keys are needed"** (Decaying multisig only), a number field.
5. **"Wait after each deposit"**, a checkbox and a number field. The field shows while
   the box is ticked.
6. **"Not before"**, a checkbox, then the pills "Blocks after Mint" and "Date (UTC)",
   then a field. The field and pills show while the box is ticked; the default pill is
   Blocks after Mint. On a Secondary heir path the box is always ticked and cannot be unticked: it is drawn ticked and disabled, shows the not-allowed cursor and ignores clicks and the Space key, and the hint "A secondary heir's path always has a Not before." (hint role) stands under it. On every other type the box unticks as above. Choosing the other pill empties the field, which then shows its refusal until it is filled.

Each number field takes a whole number written as digits only (26280) or with a comma before each group of three digits from the right (26,280); any other comma, a space, a sign or a decimal point is refused with that field's refusal (architect s4-build-choices-2 Q1). A default fills its field as digits only. A field with no default starts empty when its box is ticked and shows its refusal until it is filled. An empty field on a Secondary heir path's Not before is refused with that row's Secondary heir refusal (for the Date pill, its Date refusal); the box cannot be unticked to avoid it. It shows its
hint, or its refusal in amber, under it:

| Field | Accepted | Refusal | Hint (hint role) |
|---|---|---|---|
| a wait, Blocks | 1 to 65,535 | "Enter a whole number of blocks from 1 to 65,535." | "About <wait_text(b)> after each deposit or refresh." |
| a wait, Days | 1 to 388 | "Enter a whole number of days from 1 to 388." | "Bitcoin counts a wait in days in steps of 512 seconds, so up to 388 days." |
| Not before, Blocks after Mint | 1 to 525,600; 65,535 to 525,600 on a Secondary heir path (U9) | "Enter a whole number of blocks from 1 to 525,600."; Secondary heir: "Enter a whole number of blocks from 65,535 to 525,600: a secondary heir's date is at least 65,535 blocks after Mint." | "About <wait_text(o)> after Mint."; under 4,800 blocks it adds "Under 4,800 blocks, the card may start this refuge at its next epoch, so this path may open 52,560 blocks later." (§PM-13 A4) |
| Not before, Date (UTC) | YYYY-MM-DD, after today's UTC date and no later than 2038-01-19; on a Secondary heir path, from today's UTC date + 457 days | "Enter a date as YYYY-MM-DD, after today and no later than 2038-01-19."; Secondary heir: "Enter a date as YYYY-MM-DD, from <today + 457 days> to 2038-01-19: a secondary heir's date is at least 455 days after Mint." | "Bitcoin's date locks end at 2038-01-19. Block heights have no such limit." |

Notes on the table:
- `wait_text` is `refugium_view::dashboard::format::wait_text`
  (at crates/refugium-view/src/dashboard/format.rs:140 "pub fn wait_text").
- 525,600 blocks is ten Δ, about 9 years. mr refuses a path whose earliest estimate opens in 2046 or later unless `--accept-late-unlock`, which this entry does not pass, and one after 2140 always (rows S4-M18, S4-M19; PROVISIONAL, Q14).
- 457 days keeps the date 39,321,000 s (U9's seconds) past any Mint on the same UTC day.
  Mint checks it again against the tip (S4-9).

**A far Not before** (FIX_pq_protect_v0_1, 2026-12-21). Under the row of a path of Build my own whose accepted Not
before is 239,073 blocks or more, or a date 157,788,000 s or more after now, stands a note: PN-3, PN-4 and two buttons
of equal weight. For Blocks they are "Use 105,120 blocks" and "Keep <n> blocks"; for Date "Use <today + 730 days>" and
"Keep <date>". "Use" writes the value into the field; either button answers for this path for good, in the draft too, whatever
its Not before is later. Until then the note stays, and no other act answers it.
A copy of a refuge copies the answers. The note does not show while the path's editor is open, for a preset's path,
while Warning E applies to the refuge, or with a Minted card or a written offline approval. It never blocks Continue.

**What a lock becomes in the template** (S4-8):
- A wait of b blocks is `older(b)`.
- A wait of d days is `older(4194304 + ceil(d × 86400 / 512))`. This is BIP 68's type
  flag plus 512-second units, rounded up so the wait is at least d days. mr prints
  "<d> days after each deposit" for it (row S4-M08; PROVISIONAL, Q6).
- Not before, Blocks after Mint, o, is `after(<the request's tip height> + o)`. At Mint
  that is Mint's tip; for step 4's keyless path call, it is the session tip that call is
  made at.
- Not before, Date, is `after(<the date's 00:00:00 UTC as a Unix time>)`, e.g.
  2038-01-19 is `after(2147472000)` (row S4-M07).

### The path's summary

The row text after "Spending path <j>: " is built only from the holder's inputs, as
`<type>: <who>, <when>`. A wait or Not before field that is empty or refuses is left out, as if its box were unticked; its refusal shows in amber (S4-6 gate item 4).

**`<type>`** is the type label, so the text starts "Primary heir: ", "Secondary heir: ",
"Multisig: ", "Decaying multisig: " or "Emergency key: ".

**`<who>`:**
- One person: "<name> alone".
- Emergency key: "<name>'s emergency key alone".
- Several people, k = n: "<names> together".
- Several people, k < n: "<k> of <names>".

`<names>` are the row titles joined by ", ", with " and " before the last.

**`<when>`:**
- No lock: "any time".
- A wait only: "<wait> after each deposit".
- Not before only: "from <nb>".
- Both: "from <nb>, and <wait> after each deposit".

`<wait>` is "<b> blocks (about <wait_text(b)>)" or "<d> days". `<nb>` is "<o> blocks
after Mint" or "<YYYY-MM-DD> (UTC)". At 1 they read "1 block (about <wait_text(1)>)", "1 day" and "1 block after Mint" (§PM-13 A7).

**Decaying multisig.** `<who>, <when>` reads "<k0> of <names> <when0>, then <k1> of them
once a coin has waited <w1>". `<when0>` is the path's own `<when>`, so "any
time" when the path has no lock. `<w1>` is the second phase's wait of Warning A, the larger of the path's wait and the decay wait, written as `<wait>` is; a path wait that refuses is left out of it. When the decay wait refuses, the text after `<when0>` reads ", then <k1> of them after the wait" (architect s4-build-choices-2 Q4).

**Examples** (the Vault of S4-8):
- "Spending path 1: Multisig: Alice alone, any time"
- "Spending path 2: Emergency key: Alice's emergency key alone, 61,215 blocks (about 382
  days) after each deposit"
- "Spending path 3: Primary heir: Bob alone, 26,280 blocks (about 164 days) after each
  deposit"
- "Spending path 4: Secondary heir: Carol alone, from 105,120 blocks after Mint, and
  65,535 blocks (about 409 days) after each deposit"

`wait_text` gives 382 days for 61,215 blocks, 164 days for 26,280 and 409 days for
65,535, at 540 s a block. mr prints the same (row S4-M01).

## S4-6 Step 3's warnings and gate

### Warnings

Warnings show in the refuge card and do not block Continue.

**Warning A. Dominated path** (U10, W75). Path j is dominated by another path i of the same
refuge when every way to spend j can spend i at the same time or sooner. It is decided
by seeds, not by people: a person's emergency seed is a different seed from their main
one. Decided as follows:
- Each path is one **phase**, or two for a Decaying multisig: at first, and after the
  decay wait.
- A phase is (S, k, w, a): the set S of seeds, the keys needed k, the wait w (unit and
  value, or none) and the Not before a (kind and value, or none).
  - A Decaying multisig's second phase has k1 keys.
  - Its w is the larger of the path's wait and the decay wait, both in the path's one
    unit.
- Phase i covers phase j when all three hold:
  - k_j − |S_j minus S_i| ≥ k_i;
  - i has no wait, or both have one in the same unit and w_i ≤ w_j;
  - i has no Not before, or both have one of the same kind and a_i ≤ a_j.
- Path j is dominated by path i when every phase of j is covered by some phase of i.
- Path j gets the warning when another path i of the refuge dominates it, except when i
  comes after j and j also dominates i: of two equal paths, only the later is warned.
  The warning names the lowest such i.

Text (U10, verbatim): "Spending path <j> never opens first: spending path <i> lets the
same people spend as soon or sooner. Move it to a refuge of its own, or remove it."

Two cases this produces:
- A Primary heir and a Secondary heir path for the same heir: the secondary one is
  dominated (W82).
- The Creator alone any time with the Creator in a multisig: the multisig is dominated
  (W75).

**Warning B. A short wait for an heir** (U14, W36). This fires for a path that lets an Heir
spend alone, has a wait and no Not before, when the wait is under 13,140 blocks or under
91 days. A path lets an Heir spend alone when:
- it is a one-person path of an Heir;
- it is a Multisig with k = 1 and an Heir among its people; or
- it is a Decaying multisig whose second phase has k1 = 1 and an Heir among its people.
  For this path the wait tested is the second phase's.

There is one warning per (heir, path), in the heirs' step 2 order.
- Blocks text (U14, verbatim) [D24-E37]: "<name> can spend alone <wait_text(b)> after each deposit
  or refresh (<b> blocks), under the suggested 13,140 blocks (about 3 months)."
- Days text (PROVISIONAL, Q13): "<name> can spend alone <d> days after each deposit or
  refresh, under the suggested 91 days (about 3 months)." At d = 1 it reads "1 day" (architect s4-build-choices-4 Q3).

U14's "<N> days" is `wait_text(b)`, which reads "1 day" or "less than 1 hour" for short
waits.

**Warning C. mr's alone line** (U19). U19 quotes the line as "spending path <j> of refuge <k>
needs <m> keys, yet <name> alone can spend it: <reason>"; the installed mr prints the refuge's
name after its number, `spending path 1 of refuge 0 "Vault" needs 2 keys, yet creator alone can
spend it: creator holds seeds B and F`. It prints this line when one person holds two seeds of one
multi-key path (row S4-M10). This entry's derivation puts each person on a path once,
with one seed, so this step cannot reach it. Step 5 shows it, verbatim with mr's other
lines, if a Mint prints it (S4-9).

**Warning D. A refuge you can never spend** (Brian 2026-11-05: "a creator can never
open refuge shouldn't be categorically excluded, just warned about"). It fires for a
refuge with at least one spending path, none of which has the Creator among its people
(an Emergency key path counts). Text: "<creator> is on no spending path of this refuge:
once it is funded, <creator> can never spend it or take it back." The holder ticks
nothing. Mint prints mr's own warning for it (row S4-M16), with mr's other warnings
(S4-9).

**Warning E. A refuge nobody can move for years** (FIX_pq_protect_v0_1, 2026-12-21). It fires for a refuge of Build my
own with at least one spending path when every path has a Not before that is accepted and is 105,120 blocks or more, or
a date 63,072,000 s or more after now. Text: PN-5, naming the first path to open (blocks counted at 540 s each to
compare them with a date; on a tie, the upper row). A wait after each deposit does not count. The holder ticks nothing
and Continue is not blocked. Mint prints mr's own warning for it too. While it shows, no path of that refuge shows the
note of S4-5 "A far Not before". Warnings D and E can both show, D first.

**Warning F. A person the coins always need** (paper walk of a dead co-signer, 2026-12-25). It fires for a refuge
whose paths name two or more people, when there is a person without whose seeds no path can ever be satisfied. It
counts people (rows of step 2), never keys: one person who holds every key of a refuge gets no warning, no tick and
nothing new. A path can be satisfied without a person when the keys of its other people are as many as it asks for
at its fewest: a Decaying multisig's keys after its wait, a Multisig's keys, one for any other type. A wait or a Not
before changes nothing: a path that another person can satisfy later is a way to spend. The people it names stand in
step 2's row order.
- The refuge names exactly two people and needs both: "Every way to spend from this refuge needs both <A> and <B>.
  If one of them dies, disappears or refuses, and nobody has a plate of that person's seed, its coins can never be
  moved. Decaying multisig avoids this: once the coins have waited, one of the two can spend alone, whichever it is."
- Otherwise: "Every way to spend from this refuge needs <names>. If one of them dies, disappears or refuses, and
  nobody has a plate of that person's seed, its coins can never be moved. Ask for fewer signatures, choose Decaying
  multisig, or add an heir." With one name, "If one of them dies" reads "If <name> dies".

Under it stands a tick: "I understand that these coins need <names>." It is a warning with a tick, not a refusal: the
type offered for two people stays Multisig, and the tick opens Continue (gate item 14). The tick is set for the
refuge's paths and people as they are: any change of a path of this refuge, or of the name or the roles of a person on
it, takes it back, and changing back does not set it again; so does removing the refuge. A copy of a refuge asks
for its own. Setting or taking back the tick changes nothing else. It is saved in the draft ("needs_ticked"), as the answers to the far-date notes are; it is
never in an offline approval, which is written only once every such tick is set, and an import keeps the desktop's own.

### Step 3's gate

"Continue to Seeds and keys" is enabled when none of the following applies. Otherwise
the bar's reason is the first that applies, in this order:
1. "Add a refuge first." (no refuge)
2. "<the refuge's field refusal>" for the first refuge, in plane order, whose name field
   refuses (S4-4)
3. "<refuge name> has no spending path: add one, or remove the refuge."
4. "Spending path <j> of <refuge name>: <the field's refusal>" for the first path, in
   plane then path order, with a refusing field (a Secondary heir path's Not before is always on, so its field is checked on every such path); when several fields of one path refuse, the first in the editor's order (keys, decay wait, wait after each deposit, Not before)
5. "Spending path <j> of <refuge name>: <row title> is no longer an heir. Remove this
   path, or make them an heir again at step 2." (a Primary or Secondary heir path whose
   person no longer has the Heir role). When that person is now the Creator, the text is
   "Spending path <j> of <refuge name>: <row title> is now the Creator, who cannot also be
   an heir. Remove this path."
6. "Spending path <j> of <refuge name>: emergency keys are yours alone. Remove this
   path, or make <row title> the Creator again at step 2." (an Emergency key path whose
   person is not the Creator)
7. "Spending path <j> of <refuge name>: <row title> is an heir, and this path lets them
   spend alone any time. Give it a wait or a Not before." (a path with no lock that lets
   an Heir spend alone, as Warning B reads "lets an Heir spend alone"; "<row title>" is the first such heir in step 2's order; this matches mr's
   "kit spends today" refusal, row S4-M11)
8. "Spending path <j> of <refuge name>: an emergency key needs a wait or a Not before;
   without one it is a second key that spends any time." (an Emergency key path with no
   lock; PROVISIONAL, Q15)
9. "<row title> is on no spending path: add them to one, or remove them at step 2." (the
   first person, in row order, with a role other than Executor who is on no path). For the Creator's row the text is "<row title> is on no spending path: add them to one."
10. "This card needs <n> seeds, and one card tells at most 16 seeds apart by letter:
    remove people who hold a key at step 2 until it needs 16 or fewer." with, when the Creator has an emergency key and n is 17, ", or remove
    every emergency key path" before the full stop (n is S4-7's count of seeds, over 16)
11. "<later refuge name> is the same as <earlier refuge name>: a card cannot hold two refuges with the same spending paths. Change one of them, or remove one." (the first refuge, in plane order, whose shapes-file block (S4-8) equals an earlier refuge's block in every line but `name`; <earlier refuge name> is the lowest such refuge; mr's "shapes a and b are equal", row S4-M20)
12. "<refuge name> has more ways to sign than mr can check (over 4,096 spending paths). Give its Decaying multisig fewer people or fewer keys at first, or use a Multisig instead." (the first refuge, in plane order, whose S4-8 template mr-codec's own work-limit test refuses: `mr_codec::cost::path_limit` (at crates/mr-codec/src/cost.rs@34e5a635:69 "pub fn path_limit") on the root of `mr_codec::walk::unit_walk` (at crates/mr-codec/src/walk.rs@34e5a635:256 "pub fn unit_walk") of the descriptor of `mr_codec::template::parse_template(<template>, Keys::Synthetic, <the session's network>)` (at crates/mr-codec/src/template.rs@34e5a635:261 "pub fn parse_template") returns `Error::TooManyPaths`; any other result leaves the refuge to Mint; no key is needed, so the holder sees it before step 4; row S4-M21). Items 11 and 12 build blocks and templates at height 0, so a Blocks after Mint o is `after(o)`; neither the equality nor the path count depends on the height (architect s4-build-choices-4 Q3).
13. "This card needs <n> seats, and one card holds at most 32: put fewer people on one refuge's spending paths, or remove a person who holds a key at step 2." (n is S4-8's seat count, over 32; mr refuses a 33rd seat with "@32 is out of range: a card holds at most 32 keys", rows S4-M22 and S4-M22b; erratum S4-E1, the architect's plan-r1 ruling on plan review r1 I-5. Why: without it a request that passes every other item asks for every key at step 4 and is then refused at Mint with a text whose remedy is at step 3)
14. "Read the warning of <refuge name> and tick "<the tick's label>"" (the first refuge, in plane order, whose Warning F
    tick is not set; not while a card is Minted). It shows only as the bar's reason: the warning and the tick stand on
    the refuge's card.

Items 2 to 8 and 12 also show in amber under the item they name. Items 9, 10, 11 and 13 show at the top
of the plane. Item 1 shows only as the bar's reason (architect s4-build-choices-6 Q1). Each is its own selectable block.

## S4-7 Step 4: Seeds and keys (Build my own)

### The derived seeds

The seeds, in order:
- For each person in step 2's row order who is on at least one path other than an
  Emergency key path: "<row title>'s seed".
- Then, for each person with an Emergency key path, in row order: "<row title>'s
  emergency key".

One person's emergency seed serves every refuge they put one in (PROVISIONAL, Q15).

### Step 4's page

After the intro, step 4 shows these parts in order.
1. **One block per seed.** Each holds:
   - its title (body role, weight 600);
   - "Letter" and the pills A to P;
   - the help "Pick the letter of this seed phrase: the block of the word list its first
     word falls in, B for a seed whose first word is between avoid and cable. Refugium
     cannot see your seed, so it cannot check the letter. A wrong letter mints a card
     that names the wrong seed: the check each holder runs with their own seed before
     the first deposit refuses it, and the card must be minted again. Two seeds on one card cannot share a letter. If this seed's letter is already another seed's, one of the two, preferably one that serves no other card, needs a new seed whose first word falls in a free letter: make it, then pick that letter here." (Its second sentence group, from "A wrong letter", is today's letter help.)

   Today's "Show the letter table" disclosure stands once, under the first seed block.

   **Letter defaults.** A seed that has no letter yet starts on the first letter, from A, that no other seed on the card has; a seed that has a letter keeps it when other seeds appear or go. A letter another seed has is disabled, its reason spoken as its description (no line under the pills; architect s4-build-choices-9 Q1): "<L> is <other seed's
   title>'s letter." Two seeds never share a letter: to mr a letter shared by two seats
   is one seed (§3), and U2's tell-apart-by-fingerprint warning belongs to S5
   (PROVISIONAL, Q8).
2. **The seat blocks.** Today's seat blocks follow
   (at design/SPEC_ui_refugium_wallet.md:4797 "The path for each seat"), one per derived
   seat, in seat order.
   - Each block's first line is "<seat name> · seed <L> · <holder's row title>".
   - A seat's name is its seed's title when that seed has one seat. When it has several,
     the name is "<seed title>, key <m>", m counting that seed's seats in seat order
     from 1.
   - Each seat's Spends line (hint role) is "Signs: <refuge name> path <j>, …" for every
     (refuge, path) it signs, in plane then path order.
3. **The key-record text, the path line, Show details, the other-cards tick and its
   rules** are today's, unchanged
   (at design/SPEC_ui_refugium_wallet.md:4847 "Other Refugium cards").

**The keyless path call** is today's call with S4-8's request (shapes file, roles, seat
map, heir cards, no keys). It returns code 1 with
"mr: create needs a key for every seat: …", which names every seat's path. With a shapes
file this holds too (row S4-M12).

**Key fields after a change** (today's rule
at design/SPEC_ui_refugium_wallet.md:5143 "Key fields after a change", reread for this
entry).
- A seat's key field is kept while the seat's index has the same seed (same person and
  kind, main or emergency) and the same letter.
- Otherwise it is cleared with today's Cleared text.
- Adding or removing a person clears every key field.
- A change that keeps every seat's index, seed and letter keeps every field. Such
  changes include a name, an heir card mode, a refuge name, a lock value, keys needed,
  and adding or removing a path that adds or removes no seat.

**Inherited texts for this entry.** Each step number below reads one more than today's text: the cleared-keys notice (at design/SPEC_ui_refugium_wallet.md:4776 "Cleared keys notice") says "at step 4" in both its texts, shows at steps 1, 2 and 3 (any change that clears a key field that held text, as S4-7 lists them) until step 4 is next opened, and names the seats by their S4-7 seat names; Mint's gate reason reads "Mint waits for your answer about other cards (step 4)."; a change at steps 1 to 4 clears a Minted card (a key field edit included), a change at steps 1 to 3 also clears a code 1 or 2 result, and a change at step 4 (a key field or a seed's letter) keeps that result as today's step 3 does (architect s4-build-choices-7 Q1). A seat a later change removes leaves the cleared-keys notice, and the notice goes when it names no seat (architect s4-build-choices-6 Q2).

## S4-8 The derivation: seats, templates, shapes file and request

**Seats** (U17, W75). Seats are numbered in order of first use. For each refuge in plane
order, for each path in path order, for each of the path's people in step 2 row order:
- The seed is the person's main seed, or their emergency seed on an Emergency key path.
- Its seat is the lowest seat of that seed that no earlier path of this refuge uses.
  When every seat of that seed is used in this refuge, it is a new seat.

So a seed fills one seat across refuges (seed A may serve both refuges, W75). It fills a
second seat only when two paths of one refuge both need it. The seat map is each seat's
seed letter, in seat order.

**A path's fragment** uses each person's seat `@s`, in the path's people order, and its
lock L.
- L is `older(w)` for a wait only, `after(a)` for a Not before only, and
  `and_v(v:after(a),older(w))` for both.
- With no lock, the fragment is the key part alone.

| Path | Key part | Fragment with a lock |
|---|---|---|
| one person (k = 1, n = 1) or Primary heir, Secondary heir, Emergency key | `pk(@s)` | `and_v(v:pkh(@s),L)` |
| Multisig, n ≥ 2 | `multi(k,@s1,…,@sn)` | `and_v(v:multi(k,@s1,…,@sn),L)` |
| Decaying multisig | `thresh(k0,pk(@s1),s:pk(@s2),…,s:pk(@sn),sln:older(v)…)` | `and_v(v:thresh(…),L)` |

In the Decaying multisig, `sln:older(v)` is written (k0 − k1) times, with v the decay
wait's value. Equal timers make one step down to k1 (PROVISIONAL, Q4; rows S4-M04, S4-M05).

**A refuge's template.** `wsh(P1)` for one path. For m paths it is
`wsh(or_i(P1,or_i(P2,…or_i(P(m−1),Pm)…)))`. Taproot is not offered (PROVISIONAL, Q7).

**The shapes file.** It holds one block per refuge, in plane order, separated by an
empty line:
- `template <the template>`.
- `slots none`. In Advanced, each refuge card adds "Slot table" with the pills none and
  classic, and that block writes `slots classic`. On a refuge none of whose spending paths is a Decaying multisig or has its "Wait after each deposit" or "Not before" box ticked (whatever its field holds: an empty or refusing field is refused by step 3's gate, S4-6 item 4), classic is disabled with the reason "Classic needs a lock: give one of this refuge's spending paths a wait or a Not before.", as a disabled type pill is (S4-5); when classic is chosen and the refuge's last such box is unticked or its last such path is removed, the pill becomes none, a step 3 change. Why: mr refuses classic on a refuge with no lock (§PM-13 A2). Advanced to Guided sets every refuge's Slot table to none, a step 3 change when one was classic, as step 1's slot table becomes none (architect s4-build-choices-4 Q3). The switch is not made at step 3, so step 2's notices on the plane stay; the Slot table pill is made at step 3 and clears them (architect s4-build-choices-5 Q3).
- `delta-blocks 52560` when any path of the refuge has a Blocks after Mint Not before.
- `delta-seconds 31536000` when any path has a Date Not before (PROVISIONAL, Q5). A
  refuge with both writes both.
- No delta line when the refuge has no Not before: mr then says the refuge has one epoch
  and never ends (PROVISIONAL, Q14).
- `name <refuge name>`.

Each delta goes with the lock kind it moves. A time after() with only `--delta-blocks`
is refused by mr; the gate runs this as row S4-M13.

**The request** (`CreateRequest`, one `api::create` call per Mint or path call; Q1):
- `shapes` = the path of the file, written fresh for each call into a new file under the
  OS temporary directory and removed after the call returns. It holds templates and
  names, no key. When the file cannot be written, the call is not made: Mint ends as S4-9's refusal does, and the path line shows in place of its waiting text, the text "Refugium could not write its working file in this computer's temporary folder, so mr was not asked and nothing was minted. Free some space there, or make it writable, then try again."
- `template`, `template_preset` and `preset` are `None`.
- `role` = one value per role of each person, in row order and, within a row, in the
  order Creator, Co-signer, Heir, Executor: `<token>=<role>:<letters>`, or
  `<token>=helper` for an Executor. All of a person's values use one token: today's
  token (at crates/refugium-view/src/create/mod.rs:3058 "fn token") of their first role
  in that order, with the number the row took with that role. A row holds one number for each role it has ticked: ticking a role gives the row that role's lowest number from 1 that no other row holds for that role, whether or not it is the row's first role, and unticking the role frees the number. The token and the title fallback use the first role's number. Two tokens on one seed
  mint as two people's kits (row S4-M15c). The letters are the
  person's main seed's letter (when they have a main seed) followed by their emergency seed's, whatever their order; e.g.
  `creator=creator:B,F`; each value of one person lists the same letters. A person with no main seed seat lists only their emergency seed's letter.
- `seat_map` = the letters, comma-separated, in seat order.
- `heir_card` = today's values, one per person with the Heir role, under their token.
- `keys.keys` = one `@<j>=<record>` per seat, as today.
- `no_other_cards_on_these_paths` = true, as today.
- `height` and `time` = the tip, as today.
- The consents: today's four (`same_seed`, `reorder_slot`, `lockup_slot`,
  `lockup_no_window`), plus `hot_cold_seed`. A seed is refused without it when, for a deposit at Mint's tip, it both signs alone soon and is a key of a quorum, by mr's rule (at crates/mr-codec/src/hot.rs@34e5a635:716 "pub fn hot_cold_guard") (rows S4-M03, S4-M03c to S4-M03h; F5, Q12). The rule names exactly the seeds for which both hold:
  - Signs alone soon: the seed is on a path it can sign alone (a one-person path, a Multisig with k = 1, or a Decaying multisig with k1 = 1) that has no Not before and whose wait is at most 2,016 blocks or at most 15 days. No wait counts as 0. For the Decaying multisig the wait is the larger of the path's wait and the decay wait.
  - A key of a quorum: the seed is on a Multisig with k ≥ 2, on a Decaying multisig with k1 ≥ 2, or on a Decaying multisig with k1 = 1 whose decay wait is longer than the path's opening. The opening is the larger of the path's wait and its Not before's distance after the tip at mr's first receivable epoch, 0 with neither. All are compared in seconds, a block as 660 s and d days as 512 × ceil(d × 86400 / 512) s.
  - Both may be one path (row S4-M03h).
  - A Not before is never soon. mr's first receivable epoch (at crates/mr-codec/src/eval.rs@34e5a635:968 "pub fn try_first_receivable_epoch") is the smallest e at which every Not before of the refuge, moved by e deltas, is at least 30 days after the tip: 4,320 blocks or 2,592,000 s (at crates/mr-codec/src/guard.rs@34e5a635:104 "pub fn from_days"). So there each Not before is at least 30 days out (rows S4-M03e to S4-M03g).
  - `hot_cold_seed` is asked as today's consents are
    (at design/SPEC_ui_refugium_wallet.md:4965 "Consents at step 4"), in Advanced and,
    for this one, in Guided too, since Guided's own offers reach it.
  - Its tick label, for the one seed that the rule above names, is "I accept: <seed title> can spend alone at once or within about 15 days, and is also one key of a multisig."; for two or more seeds it is "I accept: <seed titles, joined by ', ' with ' and ' before the last> can each spend alone at once or within about 15 days, and each is also one key of a multisig." The seeds are those the rule above names, computed by the wallet from the paths (step 4's seed titles). (PROVISIONAL, Q12)

**The example's Vault.** One refuge, "Vault", added with "Add a refuge here" in the
Vault band, holds:
1. Multisig, Alice;
2. Emergency key, Alice;
3. Primary heir, Bob;
4. Secondary heir, Carol.

It derives seats B, F, G, P and, at tip 324,700, the template
`wsh(or_i(pk(@0),or_i(and_v(v:pkh(@1),older(61215)),or_i(and_v(v:pkh(@2),older(26280)),and_v(v:pkh(@3),and_v(v:after(429820),older(65535)))))))`
(row S4-M01).

## S4-9 Step 5: Check and mint (Build my own)

Mint, its job, its gate and its consents are today's step 4
(at design/SPEC_ui_refugium_wallet.md:5245 "Gating this round"), with S4-8's request. **Step 3's gate at steps 4 and 5.** The clock moves while steps 4 and 5 are open, so a Not before date that step 3 let through can come to refuse. While step 3's gate (S4-6) is off, Mint's gate reason is that gate's reason, before every reason but a running job's line, and step 4's path line shows the same reason; neither Mint nor the path line call is made (architect s4-build-choices-15 Q1, Q2).

**Mint's leads.** Today's leads (at design/SPEC_ui_refugium_wallet.md:5113 "The failure line, after `mr: `") apply, with S4-7's seat names, except:
- Row 1 (a record not at its seat's path): "at the path step 3 shows for its seat" reads "at the path step 4 shows for its seat", and its n is 4.
- Row 2 (equal master fingerprints, two letters): the lead reads "The key records for <seat a> and <seat b> come from one seed (they have the same master fingerprint), but they are seats of two different seeds, <L1> and <L2>. Paste each seat's key record from the hardware wallet that holds that seat's own seed. If one seed is meant to serve both, make a second seed and pick its letter at step 4." and its n is 4.
- Row 3 (two different seeds, one letter): the lead reads "<seat a> and <seat b> are both seed <L>, but their key records come from two different seeds. Paste each seat's key record from the hardware wallet that holds seed <L>." and its n is 4.
- Rows 4 and 5 match no line here, so such a line gets §4.1.1's reason "mr refused: correct what its text names, then try again." S4-8 puts each person on a path once and lists in each role only that person's seeds, so neither should be reachable.

**Before the call**, Mint refuses when a Secondary heir path's Date is under
39,321,000 s past the tip's time (U9). The text is "Spending path <j> of <refuge name>:
its date must be at least 456 days after the current block's time. Pick a later date at
step 3." It shows as a Mint job's reply text does, in place of a result; a Minted card stays (architect s4-build-choices-7 Q1).

**Before Mint, "What Mint makes"** (at design/SPEC_ui_refugium_wallet.md:4877 "The summary before Mint") is today's card, shown at step 5, with these changes:
1. Item 1 is, for each refuge in plane order, its name (body role, weight 600), then its rows "Spending path <j>: <the path's summary>" (S4-5) as step 3's refuge card shows them (body role, 14 px, no dot).
2. In item 2, "Seat" is S4-7's seat name and "Held by" is the seat's one holder, the row title its seat block names. Every seed has a holder and a letter (S4-7), so "not chosen" and "nobody yet" do not show.
3. Item 3's Heir rows are the rows with Heir ticked, in row order.
4. Item 4 reads "Mint makes one card (mr1) and the kit notes of each person at step 2, one kit per role: <k> kits." <k> is the number of `role` values in S4-8's request, since mr makes one kit per role, an Executor's included (rows S4-M15, S4-M15b, S4-M15d); "1 kit" when it is one.
5. Item 5's Copy text follows items 1 to 4 as changed: each refuge name followed by its rows where the preset's title and its spending lines stand.
6. The first-word checks (at design/SPEC_ui_refugium_wallet.md:4922 "First-word checks") read "Seed <L> (<its holder's row title>): its first word is between <first> and <last>", for each seed made elsewhere.

**Minted, item 3 "Who can spend, and when"**
(at design/SPEC_ui_refugium_wallet.md:4994 "Who can spend, and when") is built for this
entry from mr's lines, not from step 1's preset lines. For each refuge, in mr's order:
1. The refuge's kit-notes line, verbatim, e.g. `refuge 0 "Vault" (shape 0, id …): 4
   spending paths`.
2. Its `spending path <n>:` lines, verbatim.
3. Its `epoch move:` line, verbatim, if mr prints one. Each is the first block of its
   kind in mr's output (row S4-M01, S4-M02).
   For a Decaying multisig that drops more than one key, mr also lists the key counts in between as spending paths at the same wait (row S4-M05). They are true, and they are shown as mr prints them.
4. For each path of the refuge that lets an Heir spend alone (S4-6 Warning B) and has a Not before, W84's sentence once for each such Heir, in step 2's order, however many such paths name them (PROVISIONAL, Q19; architect s4-build-choices-7 Q1):
   ""<row title> can spend from <refuge name> alone once their spending path opens, even while you live. To keep that from happening, move this refuge's coins to its next epoch in time: mr's epoch move line above says when.""
   When the refuge has no epoch move line, the sentence ends "…to its next epoch before that path opens."

**The reminder** is the wallet's (S3), not this entry's. Item 3 shows mr's epoch move line, which S2b does not change (row S4-M01: from block 368,605, which is 429,820 − 61,215, for this Vault).

**Who is who.** mr's lines name each seat by its role token (`@0 (creator)`, `@2 (heir1)`),
never by a name. Under the refuges, once, item 3 shows the line (body role; PROVISIONAL, Q23)
"In mr's lines: <token> is <row title>, …", one pair per person on a spending path of the card, in step 2's row order, joined by ", ", then for each emergency seat, in seat order, "; @<i> is <row title>'s emergency key". For the example's Vault: "In mr's lines: creator is Alice, heir1 is Bob, heir2 is Carol; @1 is Alice's emergency key." A seat of an emergency seed shows its holder's token, as mr prints it
(`@1 (creator)` in row S4-M01).

**Under item 3**, once: W22's warning (U11), "Dates are estimates: a block height can be
reached earlier or later than the date shown."

mr's warnings (S2's order warning, its time-lock note, U9's warning, "slot 0 ends at
epoch …", "one epoch (no delta) …", "refuge <k> … can never spend it or take it back"
for Warning D) show above the fold as today's rule says.

**Step 6's kit cards** are today's step 5 kit cards
(at design/SPEC_ui_refugium_wallet.md:5160 "Reading a kit"), with one change for a person of
two or more roles (rows S4-M15, S4-M15d). mr names each of their kits "<token> (<role>)" in its
later plate lines (at crates/mr-codec/src/kits.rs@93643997:235-241 "pub fn label"), e.g.
`kit cosigner1 (heir), ms1 plate of seed M: …` and `(kits cosigner1 (co-signer), cosigner1 (heir):
one plate each)`. Wherever today's rule reads `<token>`, a later plate line also belongs to a kit
when it names the kit as `<token> (<role>)`, `<role>` the one of the kit's own `kit <token>
(<role>):` line; such a line belongs to that kit and to no other kit of the same token.

## S4-10 §5.4 and §10.2

- **§5.4** (dates come from the library). It stands. This entry shows a block count, and
  `wait_text` beside it, in the editor; a date only as the holder typed it for a Date
  lock, or as mr prints it after Mint.
- **§10.2** (guardrails as shown). This entry adds no guardrail of its own beyond S4-6
  and S4-9. mr's refusals show verbatim as today.

## S4-11 mr rows (run by the gate)

Each row is a fenced block with info string `mr-row`, read by `scripts/s4-spec-gate.sh`:
- `seats` lists `<word>` per seat in seat order; `@j`'s record is
  `m15_offline::record(word, j)`.
- `role`, `heir-card` and `arg` lines are passed as given.
- Each `shape` starts a block. Its next lines (`template`, `slots`, `delta-…`, `name`)
  are written verbatim.
- `keyless` drops `--keys`.
- `exit` is the expected status.
- Each `out` or `err` line must be a whole line of stdout or stderr, outer spaces
  ignored; `err~` and `out~` match a substring.

The gate runs `mr create --shapes <file> --network signet --height 324700 --time
1790985704 --seat-map <letters> --no-other-cards-on-these-paths …`.

```mr-row S4-M01 the example's Vault: menu defaults, primary heir before emergency key
seats bacon flag gas zebra
role creator=creator:B,F
role heir1=heir:G
role heir2=heir:P
heir-card heir1=sealed
heir-card heir2=sealed
shape
template wsh(or_i(pk(@0),or_i(and_v(v:pkh(@1),older(61215)),or_i(and_v(v:pkh(@2),older(26280)),and_v(v:pkh(@3),and_v(v:after(429820),older(65535)))))))
slots none
delta-blocks 52560
name Vault
exit 0
out~ refuge 0 "Vault" (shape 0, id
out spending path 1: @0 (creator) alone, any time
out spending path 2: @1 (creator) alone, 61,215 blocks (382 to 468 days) after each deposit
out spending path 3: @2 (heir1) alone, 26,280 blocks (164 to 201 days) after each deposit
out~ spending path 4: @3 (heir2) alone, estimated to open between
out~ epoch move: from block 368,605 (estimated between
```

```mr-row S4-M02 two refuges on one card: Everyday and Vault, one call (Q1)
seats bacon flag gas zebra
role creator=creator:B,F
role heir1=heir:G
role heir2=heir:P
heir-card heir1=sealed
heir-card heir2=sealed
shape
template wsh(pk(@0))
slots none
name Everyday
shape
template wsh(or_i(pk(@0),or_i(and_v(v:pkh(@1),older(61215)),or_i(and_v(v:pkh(@2),older(26280)),and_v(v:pkh(@3),and_v(v:after(429820),older(65535)))))))
slots none
delta-blocks 52560
name Vault
exit 0
out~ refuge 0 "Everyday" (shape 0, id
out~ refuge 1 "Vault" (shape 1, id
err warning: one epoch (no delta): this set never ends, and funds sent to it are found by scanning its 1 slot
```

```mr-row S4-M03 Everyday plus M2 without the consent: hot-cold refusal (F5, Q12)
seats bacon slice
role creator=creator:B
role cosigner1=cosigner:M
shape
template wsh(pk(@0))
slots none
name Everyday
shape
template wsh(multi(2,@0,@1))
slots none
name Middle
exit 1
err mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept
```

```mr-row S4-M03b the same with hot_cold_seed: mints, with mr's warning
seats bacon slice
role creator=creator:B
role cosigner1=cosigner:M
arg --hot-cold-seed
shape
template wsh(pk(@0))
slots none
name Everyday
shape
template wsh(multi(2,@0,@1))
slots none
name Middle
exit 0
err warning: `--hot-cold-seed`: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too
out spending path 1: @0 (creator) and @1 (cosigner1) together, any time
```

```mr-row S4-M03c Everyday plus a Decaying multisig with the Creator: the same hot-cold refusal (Q12)
seats bacon gas slice
role creator=creator:B
role heir1=heir:G
role cosigner1=cosigner:M
heir-card heir1=sealed
shape
template wsh(pk(@0))
slots none
name Everyday
shape
template wsh(thresh(2,pk(@0),s:pk(@1),s:pk(@2),sln:older(52560)))
slots none
name Middle
exit 1
err mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept
```

```mr-row S4-M03d a Creator alone after 2,016 blocks with the Creator in a multisig of the same refuge: refused without the consent (S4-8 the consents)
seats bacon bacon slice
role creator=creator:B
role cosigner1=cosigner:M
shape
template wsh(or_i(and_v(v:pkh(@0),older(2016)),multi(2,@1,@2)))
slots none
name Middle
exit 1
err~ mr: seat @0's seed alone spends after 2,016 blocks (12 to 16 days), and the same seed sits in a multi-key quorum at seat @1
```

```mr-row S4-M03e a Creator alone with only a Not before 1 block after Mint, plus a multisig: mints without the consent (mr's first receivable epoch is 1)
seats bacon slice
role creator=creator:B
role cosigner1=cosigner:M
shape
template wsh(and_v(v:pkh(@0),after(324701)))
slots none
delta-blocks 52560
name Middle
shape
template wsh(multi(2,@0,@1))
slots none
name Middle 2
exit 0
out~ earliest epoch the tool will hand out (≥ 30 days): 1
```

```mr-row S4-M03f Everyday plus a Decaying multisig to 1 key with a Not before later than its decay wait: mints without the consent
seats bacon slice
role creator=creator:B
role cosigner1=cosigner:M
shape
template wsh(pk(@0))
slots none
name Everyday
shape
template wsh(and_v(v:thresh(2,pk(@0),s:pk(@1),sln:older(52560)),after(429820)))
slots none
delta-blocks 52560
name Vault
exit 0
```

```mr-row S4-M03g the same with a Not before 10,000 blocks after Mint, earlier than the decay wait: refused without the consent
seats bacon slice
role creator=creator:B
role cosigner1=cosigner:M
shape
template wsh(pk(@0))
slots none
name Everyday
shape
template wsh(and_v(v:thresh(2,pk(@0),s:pk(@1),sln:older(52560)),after(334700)))
slots none
delta-blocks 52560
name Vault
exit 1
err~ mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0
```

```mr-row S4-M03h a Decaying multisig alone, to 1 key after 2,016 blocks: refused without the consent
seats bacon slice
role creator=creator:B
role cosigner1=cosigner:M
shape
template wsh(thresh(2,pk(@0),s:pk(@1),sln:older(2016)))
slots none
name Middle
exit 1
err~ mr: seat @0's seed alone spends after 2,016 blocks (12 to 16 days), and the same seed sits in a multi-key quorum at seat @0
```

```mr-row S4-M04 decaying multisig default, 2-of-3 then 1-of-3
seats bacon gas slice
role creator=creator:B
role heir1=heir:G
role cosigner1=cosigner:M
heir-card heir1=sealed
shape
template wsh(thresh(2,pk(@0),s:pk(@1),s:pk(@2),sln:older(52560)))
slots none
name Middle
exit 0
out spending path 1: 2 of @0 (creator), @1 (heir1) and @2 (cosigner1), any time
out spending path 2: 1 of @0 (creator), @1 (heir1) and @2 (cosigner1), 52,560 blocks (328 to 402 days) after each deposit
```

```mr-row S4-M05 decaying multisig n = 5: 3-of-5 then 1-of-5 with two equal timers (Q4)
seats bacon gas slice summer they
role creator=creator:B
role heir1=heir:G
role cosigner1=cosigner:M
role cosigner2=cosigner:N
role cosigner3=cosigner:O
heir-card heir1=sealed
shape
template wsh(thresh(3,pk(@0),s:pk(@1),s:pk(@2),s:pk(@3),s:pk(@4),sln:older(52560),sln:older(52560)))
slots none
name Middle
exit 0
out~ 3 of @0 (creator), @1 (heir1), @2 (cosigner1), @3 (cosigner2) and @4 (cosigner3), any time
out spending path 3: 1 of @0 (creator), @1 (heir1), @2 (cosigner1), @3 (cosigner2) and @4 (cosigner3), 52,560 blocks (328 to 402 days) after each deposit
out spending path 4: 2 of @0 (creator), @1 (heir1), @2 (cosigner1), @3 (cosigner2) and @4 (cosigner3), 52,560 blocks (328 to 402 days) after each deposit
```

```mr-row S4-M06 a multisig with both a height Not before and a wait
seats bacon slice
role creator=creator:B
role cosigner1=cosigner:M
shape
template wsh(and_v(v:multi(2,@0,@1),and_v(v:after(340000),older(4320))))
slots none
delta-blocks 52560
name Middle
exit 0
out~ spending path 1: @0 (creator) and @1 (cosigner1) together
```

```mr-row S4-M07 a Date Not before at the 2038-01-19 limit, with the time delta
seats bacon gas
role creator=creator:B
role heir1=heir:G
heir-card heir1=sealed
shape
template wsh(or_i(pk(@0),and_v(v:pkh(@1),and_v(v:after(2147472000),older(65535)))))
slots none
delta-seconds 31536000
name Vault
exit 0
err~ slot 0 ends at epoch 0
```

```mr-row S4-M07b one past the limit: md1 refuses the template
seats bacon gas
role creator=creator:B
role heir1=heir:G
heir-card heir1=sealed
shape
template wsh(or_i(pk(@0),and_v(v:pkh(@1),after(2147483648))))
slots none
delta-seconds 31536000
name Vault
exit 1
err mr: template: md1 cannot carry this template: the descriptor does not parse (the parser's text would quote the template, so it is not shown)
```

```mr-row S4-M08 a wait of 180 days is older(4224679), printed as 180 days
seats bacon gas
role creator=creator:B
role heir1=heir:G
heir-card heir1=sealed
shape
template wsh(or_i(pk(@0),and_v(v:pkh(@1),older(4224679))))
slots none
name Vault
exit 0
out spending path 2: @1 (heir1) alone, 180 days after each deposit
```

```mr-row S4-M09 a block wait and a time wait in one path: BIP 379 mixing refused
seats bacon gas slice
role creator=creator:B
role heir1=heir:G
role cosigner1=cosigner:M
heir-card heir1=sealed
shape
template wsh(and_v(v:thresh(2,pk(@0),s:pk(@1),s:pk(@2),sln:older(52560)),older(4224679)))
slots none
name Middle
exit 1
err mr: a template spending path has both a height and a time after(), or both a block and a time older() (BIP 379 timelock mixing)
```

```mr-row S4-M10 one person with two seeds of one multisig: mr's alone line (U19)
seats bacon flag gas
role creator=creator:B,F
role heir1=heir:G
heir-card heir1=sealed
shape
template wsh(or_i(multi(2,@0,@1),and_v(v:pkh(@2),older(26280))))
slots none
name Vault
exit 0
out spending path 1 of refuge 0 "Vault" needs 2 keys, yet creator alone can spend it: creator holds seeds B and F
```

```mr-row S4-M11 an heir alone with no lock: mr's spends-today refusal
seats bacon gas
role creator=creator:B
role heir1=heir:G
heir-card heir1=sealed
shape
template wsh(or_i(pk(@0),pk(@1)))
slots none
name Vault
exit 1
err~ heir1
err~ spends today
```

```mr-row S4-M12 the keyless path call with a shapes file names every seat's path
seats bacon flag gas zebra
role creator=creator:B,F
role heir1=heir:G
role heir2=heir:P
heir-card heir1=sealed
heir-card heir2=sealed
keyless
shape
template wsh(or_i(pk(@0),or_i(and_v(v:pkh(@1),older(61215)),or_i(and_v(v:pkh(@2),older(26280)),and_v(v:pkh(@3),and_v(v:after(429820),older(65535)))))))
slots none
delta-blocks 52560
name Vault
exit 1
err~ mr: create needs a key for every seat:
err~ typed @3 at m/270028'/1'/3'
```

```mr-row S4-M13 a Date Not before with only the block delta: refused, so each delta follows its lock kind
seats bacon gas
role creator=creator:B
role heir1=heir:G
heir-card heir1=sealed
shape
template wsh(or_i(pk(@0),and_v(v:pkh(@1),after(1900000000))))
slots none
delta-blocks 52560
name Vault
exit 1
err~ `--delta-blocks` needs `--anchor-height`
```

```mr-row S4-M14 the Creator cannot hold a second role (Q18)
seats bacon gas
role alice=creator:B
role alice=heir:G
heir-card alice=sealed
shape
template wsh(or_i(pk(@0),and_v(v:pkh(@1),older(26280))))
slots none
name Vault
exit 1
err~ the creator holds no other role
```

```mr-row S4-M15 one person is Co-signer and Heir: one token, one seed listed under both roles, a kit per role (B1)
seats bacon slice slice
role creator=creator:B
role cosigner1=cosigner:M
role cosigner1=heir:M
heir-card cosigner1=sealed
shape
template wsh(or_i(multi(2,@0,@1),and_v(v:pkh(@2),older(26280))))
slots none
name Vault
exit 0
out spending path 2: @2 (cosigner1) alone, 26,280 blocks (164 to 201 days) after each deposit
out kit cosigner1 (co-signer):
out kit cosigner1 (heir):
out kit cosigner1 (co-signer), ms1 plate of seed M: engrave letter M as a plain label next to this ms1 plate
out kit cosigner1 (heir), ms1 plate of seed M: engrave letter M as a plain label next to this ms1 plate
out~ (kits cosigner1 (co-signer), cosigner1 (heir): one plate each)
```

```mr-row S4-M15b one person is Heir and Executor: one token, the Executor role lists no seed (B1)
seats bacon gas
role creator=creator:B
role heir1=heir:G
role heir1=helper
heir-card heir1=sealed
shape
template wsh(or_i(pk(@0),and_v(v:pkh(@1),older(26280))))
slots none
name Vault
exit 0
out spending path 2: @1 (heir1) alone, 26,280 blocks (164 to 201 days) after each deposit
```

```mr-row S4-M15c two tokens on one seed mint as two people's kits: why a person's roles share one token (B1)
seats bacon slice slice
role creator=creator:B
role cosigner1=cosigner:M
role heir1=heir:M
heir-card heir1=sealed
shape
template wsh(or_i(multi(2,@0,@1),and_v(v:pkh(@2),older(26280))))
slots none
name Vault
exit 0
out kit cosigner1 (co-signer):
out kit heir1 (heir):
```

```mr-row S4-M15d What Mint makes' example: three people, four roles, four kits, an Executor's among them (S4-9)
seats bacon slice flag slice
role creator=creator:B,F
role cosigner1=cosigner:M
role cosigner1=heir:M
role helper1=helper
heir-card cosigner1=executor:helper1
shape
template wsh(or_i(multi(2,@0,@1),or_i(and_v(v:pkh(@2),older(61215)),and_v(v:pkh(@3),older(26280)))))
slots none
name Vault
exit 0
out spending path 1: @0 (creator) and @1 (cosigner1) together, any time
out kit creator (creator):
out kit cosigner1 (co-signer):
out kit cosigner1 (heir):
out kit helper1 (helper):
```

```mr-row S4-M16 a refuge with no Creator seat: warned, not refused (Warning D; needs mr's creator-warning FIX)
seats bacon slice
role creator=creator:B
role cosigner1=cosigner:M
shape
template wsh(pk(@0))
slots none
name Everyday
shape
template wsh(and_v(v:pkh(@1),older(13140)))
slots none
name Dave
exit 0
err warning: refuge 1 "Dave" has no seat of creator creator's, and no spending path of it has only seeds creator can regrow from a plate in creator's kit: once it is funded, creator can never spend it or take it back
out~ refuge 1 "Dave" has no seat of creator creator's, and no spending path
```

```mr-row S4-M17 Not before at the 525,600-block cap mints (Q14)
seats bacon slice
role creator=creator:B
role cosigner1=cosigner:M
shape
template wsh(and_v(v:multi(2,@0,@1),after(850300)))
slots none
delta-blocks 52560
name Middle
exit 0
out~ (block 850,300)
```

```mr-row S4-M18 Not before 9,999,999 blocks after Mint: refused, no override (Q14)
seats bacon gas
role creator=creator:B
role heir1=heir:G
heir-card heir1=sealed
shape
template wsh(or_i(pk(@0),and_v(v:pkh(@1),after(10324699))))
slots none
delta-blocks 52560
name Vault
exit 1
err mr: paths that open after the year 2140, by the earliest estimate (no flag accepts these):
```

```mr-row S4-M19 Not before 1,100,000 blocks after Mint: refused unless --accept-late-unlock, which this entry does not pass (Q14)
seats bacon slice
role creator=creator:B
role cosigner1=cosigner:M
shape
template wsh(and_v(v:multi(2,@0,@1),after(1424700)))
slots none
delta-blocks 52560
name Middle
exit 1
err mr: paths that open in 2046 or later, by the earliest estimate:
err override: --accept-late-unlock
```

```mr-row S4-M20 two refuges equal but for the name: mr refuses (S4-6 item 11)
seats bacon
role creator=creator:B
shape
template wsh(pk(@0))
slots none
name Everyday
shape
template wsh(pk(@0))
slots none
name Everyday 2
exit 1
err mr: malformed: shapes 0 and 1 are equal
```

```mr-row S4-M21 a Decaying multisig of 8 seats needing 8 keys at first, then 1: over mr's 4,096-path work limit (S4-6 item 12; bacon on two seats stands in for an eighth seed, as the gate has seven words, so the row passes `--same-seed`)
seats bacon flag gas slice summer they zebra bacon
role creator=creator:B
role cosigner1=cosigner:F
role cosigner2=cosigner:G
role cosigner3=cosigner:M
role cosigner4=cosigner:N
role cosigner5=cosigner:O
role cosigner6=cosigner:P
arg --same-seed
shape
template wsh(thresh(8,pk(@0),s:pk(@1),s:pk(@2),s:pk(@3),s:pk(@4),s:pk(@5),s:pk(@6),s:pk(@7),sln:older(52560),sln:older(52560),sln:older(52560),sln:older(52560),sln:older(52560),sln:older(52560),sln:older(52560)))
slots none
name Vault
exit 1
err~ mr: the member has more than 4,096 spending paths
```

```mr-row S4-M22 33 seats in one refuge (seven people on Multisig paths of 7, 7, 7, 7 and 5): refused by mr's 32-key limit, which S4-6 item 13 pre-empts at step 3
seats bacon flag gas slice summer they zebra bacon flag gas slice summer they zebra bacon flag gas slice summer they zebra bacon flag gas slice summer they zebra bacon flag gas slice summer
role creator=creator:B
role cosigner1=cosigner:F
role cosigner2=cosigner:G
role cosigner3=cosigner:M
role cosigner4=cosigner:N
role cosigner5=cosigner:O
role cosigner6=cosigner:P
keyless
shape
template wsh(or_i(multi(7,@0,@1,@2,@3,@4,@5,@6),or_i(and_v(v:multi(6,@7,@8,@9,@10,@11,@12,@13),older(4320)),or_i(and_v(v:multi(5,@14,@15,@16,@17,@18,@19,@20),older(13140)),or_i(and_v(v:multi(4,@21,@22,@23,@24,@25,@26,@27),older(26280)),and_v(v:multi(1,@28,@29,@30,@31,@32),older(52560)))))))
slots none
name Vault
exit 1
err~ mr: template: @32 is out of range: a card holds at most 32 keys
```

```mr-row S4-M22b the same with a last path of 4 people: 32 seats, which mint (S4-6 item 13 does not apply)
seats bacon flag gas slice summer they zebra bacon flag gas slice summer they zebra bacon flag gas slice summer they zebra bacon flag gas slice summer they zebra bacon flag gas slice
role creator=creator:B
role cosigner1=cosigner:F
role cosigner2=cosigner:G
role cosigner3=cosigner:M
role cosigner4=cosigner:N
role cosigner5=cosigner:O
role cosigner6=cosigner:P
shape
template wsh(or_i(multi(7,@0,@1,@2,@3,@4,@5,@6),or_i(and_v(v:multi(6,@7,@8,@9,@10,@11,@12,@13),older(4320)),or_i(and_v(v:multi(5,@14,@15,@16,@17,@18,@19,@20),older(13140)),or_i(and_v(v:multi(4,@21,@22,@23,@24,@25,@26,@27),older(26280)),and_v(v:multi(1,@28,@29,@30,@31),older(52560)))))))
slots none
name Vault
exit 0
```

## S4-12 Tests

**Existing tests that change** (the preset entry's text is unchanged but for step 1's
shared intro (S4-1), so only step 1's card count, its intro and the rail's entry switch
move them; the gate checks each name exists). The stand-in wizard (`WizardBridge`,
`Route::CreateWizard`) is not the Create round and gets no fourth card, so its tests do not
change, and neither do the screenshot goldens, which draw no Create round screen:

| Test | Why |
|---|---|
| refugium-view create_round::create_step1_guided_presets | four cards in Guided |
| refugium-view create_round::create_step1_advanced_choices | the fourth card after the `-tr` forms |
| refugium-view create_round::step1_preset_cards | the Build my own card's lines |
| refugium-view create_round::create_step1_change_clears_shown | an entry switch clears keys |
| refugium-view create_round::create_keys_cleared_on_step1_change | an entry switch clears keys |
| refugium-view create_round::create_page_heads | step 1's shared intro |
| mr-gui create_round_behaviour::create_step1_cards_on_screen | four cards drawn |
| mr-gui create_round_behaviour::create_step1_cards_per_row | four cards wrap by the same rule |

**New tests** (TRACE row names; refugium-view `tests/create_menu.rs` unless marked
mr-gui `tests/create_menu_behaviour.rs`). Each is RED before its build step, failing
because the item it names does not exist:

| Test | Asserts |
|---|---|
| s4_build_my_own_card | S4-1: the card, its lines, the entry switch clears key fields |
| s4_rail_ten_steps | S4-2: titles, "STEP III OF X", disabled 7 to 10 with today's reason |
| s4_action_bar_texts | S4-2: each Back and Continue text |
| s4_people_gate_order | S4-3: gate items 1 to 6 in order, item 5's text, both duplicate-name texts ("Alice" twice; "Alice" and "alice") |
| s4_role_ticks | S4-3: the four role checkboxes; Co-signer, Heir and Executor together on one row; no "Executor: <row title>" pill on the row's own heir card; the title fallback of the first role |
| s4_remove_person_removes_paths | S4-3: the notice text, singular and plural; leaving Executor as a row's only role removes its paths |
| s4_plane_bands_and_offers | S4-4: band captions, axis lines, offers and what each adds; M2 and M3 open the picker with the Creator ticked and Multisig chosen; M3's Multisig gets 13,140 blocks, another pill its defaults; Cancel on that picker removes the offer's refuge |
| s4_eight_refuges_cap | S4-4: the ninth refused with its reason |
| s4_refuge_name_refusals | S4-4: the five name texts, in order |
| s4_picker_type_gating | S4-5: each pill's enable rule and reason; a chosen pill that becomes disabled is unchosen and "Add this path" is disabled (M2, the Creator unticked) |
| s4_type_defaults | S4-5: each type's defaults; majority for n = 1 to 6 |
| s4_editor_field_refusals | S4-5: each field's range, refusal and hint; Blocks after Mint: 525,600 accepted, 525,601 refused; on a Secondary heir path 65,534 refused with its text, and an empty field refused; on a Secondary heir path the Not before box is ticked and unticking it changes nothing, on every other type it unticks |
| s4_days_encoding | S4-5: d = 1, 91, 180, 388 to 4194473, 4209661, 4224679, 4259779 |
| s4_unit_switch_empties_waits | S4-5: the switch empties both waits |
| s4_path_summaries | S4-5: the four Vault examples verbatim, plus decaying and k-of-n forms |
| s4_dominated_path_warning | S4-6 Warning A: the primary/secondary same-heir case, the creator-multisig case, the emergency-seed non-case; the Secondary heir added before the Primary heir (path 1 warned, naming path 2); two equal paths (only the later warned) |
| s4_short_heir_wait_warning | S4-6 Warning B: 13,139 blocks warns, 13,140 does not; 90 days warns |
| s4_creator_never_spends_warning | S4-6 Warning D: shown for a refuge whose paths all lack the Creator, not when an Emergency key path has them; Continue stays enabled |
| needs_warning.rs (the file's rows) | S4-6 Warning F: both texts and the one-name form; none for one person with every key, for 2 of 3 people, or beside a later path of somebody else; the tick opens Continue, is taken back by a change and is kept in the draft; 500 random wallets against a second calculation made from the warning's own sentence |
| a_ticked_wallet_goes_through_its_sitting | S4-6 Warning F: no plan before the tick; the approval does not carry it; the return is accepted and keeps it |
| the_tick_of_people_who_are_always_needed_on_screen | S4-6 Warning F on the page: warning and tick whole, the tick opens step 4, both go when the path becomes Decaying |
| s4_refuges_gate_order | S4-6: items 1 to 13 in order; item 10 at 17 seeds, with and without an emergency key; item 11 for the Everyday offer pressed twice ("Everyday 2 is the same as Everyday: …"), and not for those two refuges with slot tables none and classic; item 12 for a Decaying multisig of 10 people at the default keys (6, then 1) and of 8 people needing 8, then 1, and not for 9 people at the default; item 12 fires exactly where `mr create` prints "more than 4,096 spending paths", over one Decaying multisig of n = 2 to 12 people at every k0 and k1 and over two Decaying multisigs in one refuge; item 13 for row S4-M22's refuge (33 seats) and not for row S4-M22b's (32 seats) |
| s4_seed_letters | S4-7: seed order, default letters, a taken letter disabled with its reason, the help's shared-letter sentences |
| s4_seat_derivation | S4-8: the Vault's seats B,F,G,P; a shared seat across refuges; a second seat within one refuge |
| s4_templates | S4-8: the Vault template at tip 324,700; decaying with two timers; each lock form |
| s4_shapes_file | S4-8: block text, delta lines per lock kind, Advanced's classic |
| s4_request_fields | S4-8: role values (creator=creator:B,F; Co-signer and Heir as cosigner1=cosigner:M, cosigner1=heir:M; Heir and Executor as heir1=heir:G, heir1=helper), heir cards by token, seat map, preset None; Bob Heir, then Dave Co-signer, then Bob Co-signer gives Bob cosigner2=cosigner:<L> and cosigner2=heir:<L>, Dave cosigner1 |
| s4_hot_cold_consent | S4-8: mr's refusal maps to the tick; Guided shows it; the tick names exactly the seeds whose seats mr's `--hot-cold-seed` warning lines name (run with the consent), over rows S4-M03, S4-M03c to S4-M03h and a grid: a one-person path, a Multisig with k = 1 and a Decaying multisig with k1 = 1, each with no lock, a wait of 2,016 and 2,017 blocks, of 15 and 16 days, and a Not before 1 and 10,000 blocks after Mint, each with and without a Multisig with k = 2 holding the same seed; the one-seed and two-seed labels read "at once or within about 15 days" |
| s4_secondary_date_mint_refusal | S4-9: under 39,321,000 s refused with its text |
| s4_mint_leads_step_four | S4-9: rows 1 to 3's leads as this entry reads them, each with "Correct it at step 4, then press Mint again."; a row 4 or row 5 line gets §4.1.1's reason |
| s4_what_mint_makes | S4-9: before Mint, with row S4-M15d's setup (Alice Creator, Bob Co-signer and Heir, Carol Executor keeping Bob's card; one refuge "Vault": Multisig of Alice and Bob, Emergency key of Alice at 61,215 blocks, Primary heir Bob at 26,280 blocks; letters B, M, F): item 1 "Vault", then "Spending path 1: Multisig: Alice and Bob together, any time", "Spending path 2: Emergency key: Alice's emergency key alone, 61,215 blocks (about 382 days) after each deposit", "Spending path 3: Primary heir: Bob alone, 26,280 blocks (about 164 days) after each deposit"; item 2's seats "Alice's seed" (B, Alice), "Bob's seed, key 1" (M, Bob), "Alice's emergency key" (F, Alice), "Bob's seed, key 2" (M, Bob), never "Bob, Bob"; item 3 "Bob's card: kept by Carol"; item 4 "…, one kit per role: 4 kits." (3 rows, 4 roles, mr's 4 kits); the ticks "Seed B (Alice)", "Seed M (Bob)", "Seed F (Alice)", in that order; Copy's text; with only the Creator row and one path, "1 kit." |
| s4_minted_who_can_spend | S4-9: mr's refuge, path and epoch move lines verbatim, the W84 sentence (for a Secondary heir; for a Multisig needing 1 key of the Creator and an heir with only a Not before; none for a Primary heir without a Not before), W22's line (mr fixture output from row S4-M01's command) |
| mr-gui s4_plane_on_screen | S4-4: bands, refuge card, path rows drawn; "1" then "2" typed in the focused "Refuge name" field both land (architect s4-build-choices-11 Q1) |
| mr-gui s4_editor_on_screen | S4-5: the editor's parts in order; a Secondary heir's Not before box drawn ticked and disabled, still ticked after a press, and its hint (the not-allowed cursor is not read by Slint's testing backend, so no row checks it; architect s4-build-choices-8 Q1); "1" then "2" typed in the focused wait field both land; the picker's five "About <type>" buttons, each showing its type's info text alone; the Not before field labelled "Not before (date)" under Date (UTC) (architect s4-build-choices-11 Q1, Q2) |

## S4-13 Build impact (each gets a FOLLOWUPS `owed-to-build` line)

1. SPEC_ui §8.3 gets, under its title, "The Build my own entry (step 1's fourth card) is
   specified in design/SPEC_w14s2_s4_create.md.", and its step 1 intro (table row 1) is
   replaced by S4-1's.
2. "Bump rw's mr-codec pin to mr master at or after S2's merge (S2b changes no behaviour) and after mr's creator-warning FIX (W-LOUD warns, row S4-M16). Re-run this file's gate against the bumped mr."
3. The toolkit manual is unchanged by this build: no `mr` or `md-cli` flag or printed text changes here; mr's FIX changes W-LOUD's text with its own manual lockstep.

## S4-14 Questions (each recommendation is what this draft specifies, PROVISIONAL)

- **Q1. One card or one call per refuge?** Staging S4 says "mr-gui calls `mr create`
  once per refuge". Recommendation: one `create --shapes` call, one card with K refuges.
  K calls make K cards over the same seeds, which needs `--sibling` (F1).
- **Q2. "<creator> alone".** It is not one of the five types. Recommendation: a
  one-person Multisig, summarised "<name> alone" (F2), until more types are added.
- **Q3. Where the menu enters.** Recommendation: a fourth step 1 card, "Build my own",
  with its own ten-step rail; the preset entry is untouched (W71; multi-role rows: design/SPEC_preset_multi_role.md). W40's people-first
  order then holds for the menu entry only. The alternative is people first for both
  entries, which changes the frozen preset flow's order.
- **Q4. Decaying multisig for n ≠ 3.** Recommendation: the majority at first, then 1 of
  n after one 52,560-block wait, with (k0 − k1) equal timers. mr lists the intermediate
  combinations as extra spending paths: for 3 of 5, four paths (3 of 5 any time; 2 of 5,
  1 of 5 and 2 of 5 again, each 328 days after each deposit; row S4-M05). The alternative is one step per key, at spaced
  waits.
- **Q5. The time Δ.** Recommendation: `delta-seconds 31536000` (365 days) for a refuge
  with a Date lock.
- **Q6. Days.** Recommendation: `ceil(d × 86400 / 512)` units, 1 to 388 days, and a unit
  switch empties the path's waits.
- **Q7. Taproot.** Recommendation: not offered in this entry.
- **Q8. Letters.** Recommendation: picked at step 4, one per seed, distinct. U2's warning
  waits for S5.
- **Q9. Names.** Recommendation: optional (titles fall back as today), but no two rows
  may share a title.
- **Q10. Labels and info texts** (W41's early-heir label): "Primary heir" and "Secondary
  heir", with the info texts of S4-5.
- **Q11. Bands.** Recommendation: the captions, axis lines and offers of S4-4, M1 and M3
  at 13,140 blocks (U12).
- **Q12. `hot_cold_seed`.** Everyday plus M2 needs mr's consent (F5). Recommendation: a
  fifth consent, offered in Guided too, with S4-8's label. The alternative is a separate
  seed for the Everyday key.
- **Q13. U14 in days.** Recommendation: warn under 91 days, with S4-6's text.
- **Q14. A refuge with no Not before** gets no delta (one epoch, never ends). Its refresh
  is a sweep inside the refuge. The Not before cap is 525,600 blocks, ten Δ (S4-5).
- **Q15. The emergency key.** Recommendation: Creator only (U16, W92), one emergency
  seed per person across refuges, and it must have a lock.
- **Q16.** The heir-alone-any-time refusal text (S4-6 item 7).
- **Q17. The shapes file.** Recommendation: a fresh file in the OS temp directory per
  call, removed after.
- **Q18. Roles.** Brian 2026-11-05: "One person may have more than one role." (W2).
  Recommendation: the Creator holds no other role, as mr requires (row S4-M14).
- **Q19. W84's sentence** (S4-9).
- **Q20. Editing people.** Recommendation: removing a person removes their paths, with
  the notice; a path's people are not editable (remove and add again).
- **Q21. Date limits.** Recommendation: a Not before Date must be after today on every
  path; a Secondary heir's at least today + 457 days.
- **Q22.** Default refuge names: "<band>", then "<band> 2", "<band> 3", …
- **Q23. Tokens in mr's lines.** Item 3 shows mr's lines verbatim, so it names seats by
  token. Recommendation: the "Who is who" line under them (S4-9), not a rewrite of mr's lines.

## S4-15 What the gate checks and does not

`scripts/s4-spec-gate.sh` checks:
- every `(at <path>:<line> "<anchor>")` cite, where the line holds the anchor (an
  `@<sha>` path is read from mr at that SHA);
- every W and U number, against the walk handoff and the staging file;
- every test name in S4-12's "Existing tests that change" table, against rw's tests;
- every `mr-row` block, run against the installed `mr`.

It does **not** check:
- the screen texts' wording, layout, spoken text or styling;
- whether a rule is wise;
- the domination and U14 logic;
- the seat derivation's code, beyond the rows' templates;
- §-references without an `at` cite;
- the new tests (they do not exist yet);
- S2b's future lines.
