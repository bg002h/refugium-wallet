# SPEC W-14 Stage 2 S6: backup kits (Create step 6, Build my own)

Status: draft 1 for review (spec round 1). Branch `spec/w14s2-s6`, base origin/main
8b0d8d16. The walk (K1 to K6) is complete and binds. The four points the walk, the prep
pack and the existing specs left open were STOPs; the architect has ruled them (§S6-13),
and the text below is the ruled text.

## S6-0 Form, scope and sources

**Form: a delta file**, as S4's and S5's. It changes Build my own's step 6 (S4-9's
"Step 6's kit cards", at rw:design/SPEC_w14s2_s4_create.md@8b0d8d16:L725 "**Step 6's kit cards** are today's step 5 kit cards")
and the parts of SPEC_ui §8.3 that step 6 reuses, for that entry only. It replaces the
staging plan's plate-plan step (at rw:design/W14S2_STAGING.md@53776c35:L148-L149 "It replaces the plate-plan").
The gate is `scripts/s6-spec-gate.sh` (§S6-14).

**What this delta does.** Step 6 opens with a title and an intro that say what the kits
are for (K1, W56). A person with two kits sees each kit titled with its role (K2). The
Creator's kit card says to keep the emergency key's seed plate apart from the main seed's
plate (K3, W92). Heir kits stay Sealed by default, per Heir row; sealing follows the Heir
role only (K4, W67). Each kit card gets "Save this kit's notes" beside "Show this kit's
notes", and every Save on Build my own shows a saved state once it has saved (K5). One
closing line after the cards says what comes next (K6).

**What it does not do.** It adds no `mr` call and no `mr` argument: every kit still comes
from the one `mr create` that Mint makes (S4-8), and S6 reads its lines as today
(§S6-9 answers which `mr` refusals a kit request can reach). It does not change the
preset entry (§S6-13 STOP-1): presets are frozen (W71, walk Q15 of S5). It builds no
engraving, closing sitting, signer registration or first address (steps 7 to 10 stay
disabled). It adds no labelling: Brian deferred it (W65, "labeling will be a big discussion
to be deferred to later"). It changes no kit content: mr's §5c kit rule decides which
plates each kit holds (at mr:design/SPEC_refugium_mr1.md@e329ab29:L15741 "Kits by role"),
and S6 only draws and saves what mr prints. It adds no separate emergency-key kit (K3's
FOLLOWUP, §S6-12 item 1).

**Sources (binding).**
- The walk rulings: coordinator `agent-reports/s6-walk-notes.md` (K1 to K6, live with
  Brian 2026-11-07), cited here as "walk Kn". Their texts are quoted verbatim and the gate
  compares them (§S6-14).
- The prep pack: coordinator `agent-reports/w14s2-s6-prep.md` (scope, W rows, mr §5c
  facts). Its section 5 Importants are resolved: W92 by K3; the shared letter stays the
  S5 spec's refusal (S5-E2), and S6 changes nothing there.
- W items: coordinator `handoffs/w14s2-gui-walk.md` (W56, W63, W65, W66, W67, W92).
- The S4 and S5 specs (design/SPEC_w14s2_s4_create.md, design/SPEC_w14s2_s5_seeds.md) and
  SPEC_ui §8.3 (design/SPEC_ui_refugium_wallet.md), at rw 8b0d8d16.
- mr facts: mnemonic-refugium origin/master e329ab29.

**Citations block.** Commits read, with their dates: rw origin/main 8b0d8d16 (2026-11-07,
S5 spec merged, #75); rw origin/design/w14s2-staging 53776c35; mr origin/master e329ab29
(2026-11-07); coordinator a1331dca (2026-11-07, the walk notes). A cite here is
`(at <repo>:<path>@<commit>:L<n> "<anchor>")`, `<repo>` one of rw, mr, coord; the gate
reads it with `git show <commit>:<path>`.

**Pins.** (Superseded by the re-baselined pin below.) The gate ran the installed `mr 0.1.0-alpha.1 (93643997)`. 93643997 is an
ancestor of mr master e329ab29 and `git diff --stat 93643997 e329ab29 -- crates/` is
empty, so its `create`, `verify` and `procedure` are master's. rw pins mr-codec by rev in
`Cargo.lock`; this delta needs no mr change.

**Re-baselined pin (2026-11-23).** The `mr-row` outputs below were re-run on the installed `mr 0.1.0-alpha.2 (34300ff2)` (errata E88 block waits, E92 `--seeds -`); `scripts/spec-gates.sh` refuses to run on any other `mr`.

**The example.** Signet test wallets only. S4's people with S5's one seed per role
(S5-3): Alice, Creator (bacon, B) with her emergency key (flag, F); Bob, Co-signer (slice,
M) and Heir (gas, G); Carol, Executor, who keeps Bob's Heir card. One refuge "Vault":
Multisig of Alice and Bob, any time; Emergency key of Alice after 61,215 blocks; Primary
heir Bob after 26,280 blocks. Seats: @0 Alice's seed (B), @1 Bob's Co-signer seed (M),
@2 Alice's emergency key (F), @3 Bob's Heir seed (G). mr names them `creator`,
`cosigner1` (two kits) and `helper1` (rows S6-M01, S6-M02).

## S6-1 Step 6's page, in order

Step 6 shows, top to bottom (the parts not named here are SPEC_ui §8.3 "What step 5
shows" items 1 to 6 as they are, at rw:design/SPEC_ui_refugium_wallet.md@8b0d8d16:L5018 "**What step 5 shows**"):
1. The kicker "CREATE A REFUGIUM · STEP 6 OF 10", then the title and intro of §S6-2.
2. "Plates to engrave: <total>" (item 1, unchanged).
3. The kit cards (item 2), with §S6-3's titles, §S6-4's line on the Creator's kit card,
   §S6-6's per-kit Save and its saved state.
4. The mk1 note, the closing checklist sentence and its disclosure, and "Show mr's other
   plate lines" (items 3 to 5, unchanged but for §S6-6's extra-plate lines, which move to the
   Creator's kit card).
5. Item 6's note, "Create ends here in this version: engraving, the closing sitting, signer
   registration and the first address are not part of it." (unchanged).
6. §S6-7's closing line.
7. After a whole-file save, "Saved to <path>." (item 6, unchanged).

The action bar's primary is the whole-file Save (S4-2; SPEC_ui "The action bar"), with
§S6-6's saved state.

## S6-2 Title and intro (walk K1, W56)

Ruling (walk K1): Brian "Use proposed text.", with "and nothing more" dropped.

Step 6's page title (page title role), in place of "What each kit gets":

```text S6-T1 K1 title
Backup kits
```

Its intro (body role), in place of "Each person gets a kit. These are the plates to
engrave for each kit, and its notes. Refugium does not engrave in this version.":

```text S6-T2 K1 intro
Each person gets a kit made for them. A person's kit lets them recover what their own spending paths reach. Engrave these plates, then give each person their kit. Refugium does not engrave in this version.
```

The rail's sixth title is "Backup kits" too, in place of "Plate plan", so step 5's primary
once Minted reads "Continue to Backup kits" (it is built from the rail title, as today). No
"Back to" button names it: step 7 is disabled. The preset entry's rail keeps "Plate plan"
(§S6-13 STOP-1, STOP-2).

## S6-3 Kit card titles (walk K2)

Ruling (walk K2): Brian "A". A kit card's title is "<row title>'s kit" (today's), except
when that person has more than one kit: then each of their kit cards is titled

    <row title>'s kit (<role>)

`<role>` the role line's word for the kit's role (Creator, Co-signer, Heir or Executor;
mr's `creator`, `co-signer`, `heir`, `helper`, at rw:design/SPEC_ui_refugium_wallet.md@8b0d8d16:L5047 "the role line (hint role): \"<role> · <token> in mr's text\""). "Has more than one kit" is read from mr's lines: two or more
kit header lines `kit <token> (<role>):` name the kit's token, plain or not (one token is
one person, S4-8). With the example (row S6-M01), the four cards read:

```text S6-T3 K2 titles
Alice's kit
Bob's kit (Co-signer)
Bob's kit (Heir)
Carol's kit
```

A person with one kit keeps "<row title>'s kit" ("Alice's kit", "Carol's kit"). The role
line under the title stays as it is ("Heir · cosigner1 in mr's text"). A plain card (a kit
that does not read so) keeps the title "Kit". The card is spoken as its title, so a
two-kit person's cards are spoken "Bob's kit (Co-signer)" and "Bob's kit (Heir)". The
Creator never has two kits: mr refuses a second role for the Creator (row S4-M14), and
S4-3 offers none.

The no-card line (SPEC_ui §8.3) names the Executor's kit card by its title. When the
person whose token mr's `card: none (the card and the mk1 plates are with executor <token>)`
line names has more than one kit, the line reads "The card and this heir's key plates are
in <the Executor row's title>'s kit (Executor)."; otherwise it is today's line. The
two-kit form is PROVISIONAL (new wording, S6-W5 in FOLLOWUPS `s6-wording-review`). With row
S6-M09 (Carol is Heir and Executor and keeps Bob's heir card), Bob's card reads "The card
and this heir's key plates are in Carol's kit (Executor)."

A kit whose `card: none (…)` line names a token with no `kit <token> (helper):` kit that
reads so is a plain "Kit" card too (FOLLOWUPS `s6-spec-r2-m1`): no line then names a card
the page does not show. Nothing is refused; mr's lines on both plain cards name the token,
and either card's Save writes its block (§S6-6).

## S6-4 The emergency plate line (walk K3, W92, W65)

Ruling (walk K3): Brian "A". On the Creator's kit card, a GUI-only line (mr prints no such
line; prep pack section 1):

    Keep seed plate <E> in a different place from seed plate <M>; an emergency key kept with your main seed adds no safety.

`<E>` is the letter of the Creator's emergency key seed and `<M>` the letter of the
Creator's seed (S5-3), both as minted: the letters of the kept card's request (its seat
map), which are the letters mr's lines print ("letters from the card"). With the example:

```text S6-T4 K3 line
Keep seed plate F in a different place from seed plate B; an emergency key kept with your main seed adds no safety.
```

**When it shows.** On the kit card whose header is `kit <the Creator's token> (creator):`
when, and only when, that kit's `ms1 plates:` line lists both `seed <E>` and `seed <M>`
(row S6-M01: `  ms1 plates: seed B, seed F`). So it does not show when the Creator has no
emergency key, nor when the Creator's only seed is the emergency key (row S6-M08:
`  ms1 plates: seed F`; there is no second plate to keep it apart from). A plain card shows
no such line (it shows only mr's lines). It shows on no other kit.

**Where.** Under the count line, above the notes buttons, hint role, not a selectable
block (a summary drawn from the card, as the count line is), and it is added to the card's
spoken description after the count line, joined by a line break (D24-E34 (4)'s rule).
PROVISIONAL (layout; FOLLOWUPS `s6-wording-review`).

W65 ("a key with no holder yet (the emergency key) goes in the creator's kit"): mr already
puts the emergency key's seed plate in the Creator's kit (`--role creator=creator:B,F`,
row S6-M01). In Build my own every seed has a holder (S4-7), so no holderless key arises
and S6 shows nothing more for W65. Its labelling half is deferred (Brian).

## S6-5 Sealed kits (walk K4, W67)

Ruling (walk K4): Brian "I agree with your recommendation for a". Each Heir row keeps its
three modes, as built: **Sealed (default)**, Open and Executor (at rw:crates/refugium-view/src/create/texts.rs@8b0d8d16:L64 "pub const SEALED_LINE"), S4-3). An Heir
row whose mode the holder never touched is Sealed, and mr seals it (row S6-M02:
`  sealed in a tamper-evident bag: the card, the mk1 plates above and a sheet of the
re-mint lines`); Open and Executor are the holder's choice (rows S6-M03, S6-M01).

**Sealing follows the Heir role only.** A kit is sealed when, and only when, it is an Heir
kit in Sealed mode. A kit of any other role is never sealed, even when every spending path
its holder signs opens only after a wait: a Co-signer on a Decaying multisig gets an
unsealed kit (row S6-M04). mr refuses a heir card mode for a token with no Heir role (row
S6-M05), and S4-3 offers the mode pills only on an Heir row, so no holder can reach that
refusal. No text is added for this: the kit cards show the bag and the "SEALED" tag only
where mr prints its sealed line, as today.

## S6-6 Saving: each kit's notes, and the saved state (walk K5)

Ruling (walk K5): Brian "A) and after successful save, the button should say something to
indicate save already completed." Each kit card gets "Save this kit's notes" beside "Show
this kit's notes"; the whole-file Save stays; after a successful save each of them shows a
saved state.

**The whole-file Save** is today's "Save as text file…": on step 5 under "Keep a copy",
and as step 6's action bar primary (one save, one file, one gate, at rw:design/SPEC_ui_refugium_wallet.md@8b0d8d16:L4361 "\"Keep a copy\" (its dialog, replace question and gate)").
While the kept card is saved (the state that removes the to-do "Save the card and its kit
notes…" and the close question), both buttons read:

```text S6-T5 whole-file saved state
Saved. Save again…
```

and are spoken so. They stay enabled: a later save writes again and replaces the "Saved
to <path>." line's path (today's rule). Their gate is today's: while a consent the card
was minted under is unticked, they are disabled with today's reason and keep the saved
label. The saved state goes when the card's saved state goes (the kept card leaves the
screen, or a Mint gives another card); a Mint that gives the same card keeps it. Before
the first save they read "Save as text file…", as today. A save that fails leaves the
label as it was. No reason was found for the whole-file Save not to get the saved state
(the brief's STOP condition does not arise).

**The per-kit Save.** Each kit card's notes row holds two buttons, left to right: "Show
this kit's notes" (or "Hide this kit's notes", today's) and

```text S6-T6 per-kit button
Save this kit's notes
```

Pressed, it opens today's save dialog (its path field "Save to", its "Save" and "Go back",
its replace question and its failure text "Refugium could not write <path>: <error>."),
starting at `<home>/kit-notes-<set id>-<token>.txt`, or
`<home>/kit-notes-<set id>-<token>-<role>.txt` for a person with more than one kit,
`<token>` and `<role>` as the kit's header line `kit <token> (<role>):` prints them
(`<role>` one of `creator`, `co-signer`, `heir`, `helper`). No name goes in a file name.
It writes
exactly what "Show this kit's notes" shows: the kit's lines, then the later plate lines that
belong to it, in mr's order, each ended by a line break, as UTF-8 (whole-file Save's
form). A plain "Kit" card gets the button too, under its block (it has no "Show this kit's
notes"); its file name comes from its header line the same way, and it writes its block.

**Extra plates go with the Creator's kit (S6-E11).** When mr mints extra plates (the
Creator's kit lists every seed; row S6-M10), it stores each with the creator's copy of
another seed. On Build my own, a plate line that belongs to no kit by §8.3's "Reading a
kit" and begins `extra plate` (the label `extra plate, set …` and the engrave command
`extra plate for seat @<j>: …`), `extra mk1 plate for seat ` (where to store it) or
`for seed ` (its `mr verify` check) belongs to the kit whose header is `kit <token>
(creator):`, in mr's order among that kit's later lines. So the Creator's kit card shows
these lines, its Save writes them, and "Show mr's other plate lines" does not hold them.
The card's "<n> plates" and count line are unchanged (mr's kit line is `mk1 plates: none`;
"Plates to engrave" counts the extra plates, as today).

After a successful per-kit save, that card's button reads

```text S6-T7 per-kit saved state
Saved. Save again
```

and the card shows "Saved to <path>." directly under its buttons row, above the kit's notes
when they are open, and on a plain "Kit" card directly under its button (a done notice with the check mark
in `ice`, a selectable block, as the whole-file line). The button stays enabled; a later
save replaces the path. Its gate is the whole-file Save's: while a consent the card was
minted under is unticked, it is disabled and keeps its label; its reason is the button's
accessible description, and the card shows no reason line (step 6's action bar shows the same
reason beside the disabled whole-file Save); and as
every disabled action it shows the not-allowed cursor and ignores clicks. Its saved state
goes when the card's saved state would go (the kept card leaves the screen or a Mint gives
another card); a Mint that gives the same card keeps it (a change that alters a kit's
lines, such as an Heir row's card mode, clears the card first; the same card minted again
at a later tip differs only in the re-mint line's `--height`, `--time` and consent flags, and the saved
line still re-makes that card). Each kit's state is its own.

**A per-kit save does not save the card.** A kit's notes do not hold the card string (row
S6-M01: no `mr1` chunk in any kit's lines), so a per-kit save leaves the to-do "Save the
card and its kit notes…", the close question, the whole-file Save's label and the whole-file
"Saved to <path>." lines (step 5's under "Keep a copy" and step 6's last line) as they were;
a kit's "Saved to <path>." shows only on its own card.

The words "Saved. Save again…" and "Saved. Save again" are PROVISIONAL (WORDING_REVIEW
S6-W1, S6-W2).

## S6-7 The closing line (walk K6)

Ruling (walk K6): Brian "(A)". After the cards, one closing line (body role, not a
selectable block):

```text S6-T8 K6 closing line
Next, on the offline computer: engrave each plate, check each kit with `mr verify`, then hand each person their kit. The kit notes name the exact commands. `mr procedure` lists the procedure pages.
```

Placement (§S6-13 STOP-3): last, directly under item 6's note ("Create ends here in this version: …"),
and above "Saved to <path>.". Both commands exist on mr master (`Verify`, `Procedure` in mr:crates/mr-cli/src/main.rs
(at mr:crates/mr-cli/src/main.rs@e329ab29:L121 "Verify(Box<verify::VerifyArgs>)") and
(at mr:crates/mr-cli/src/main.rs@e329ab29:L146 "Procedure(procedure::ProcedureArgs)"); `mr procedure` prints the list of pages (row S6-P01); every kit's notes name a `mr verify` command,
and the creator kit's digest check passes on the example's card (row S6-V01).

## S6-8 Kits from paths, seats and roles (W63, W66)

- **W63.** Step 6 draws only from mr's lines for this card (its roles, seats and plates)
  and from step 2's rows (names, by token). No preset name appears on step 6. Build my own
  sends no preset (S4-8: preset None), and mr's kits are by role (mr §5c), so the "menu"
  entry makes kits the same way any future entry would. No change: S6 keeps it so.
- **W66** ("every grown seed gets its own plate in its holder's kit; the parent is a
  secondary backup only"). Build my own makes independent seeds only (S5-E7; grown seeds
  wait for mr's stage 5a `mr child --parent`, absent on master, and W-14 stage 3's root
  mode). No grown seed can reach step 6, so S6 shows nothing for W66. The rule binds the
  stage that ships grown seeds (§S6-12 item 3).

## S6-9 mr rows (run by the gate)

**Which `mr` refusals can the wallet's kit request reach that no gate item pre-empts?**
None. S6 adds no `mr` call or argument: the kits come from Mint's `mr create`, whose
kit-shaping arguments are `--role` and `--heir-card` (S4-8). Their refusals and what
pre-empts each:

| Refusal | Row | Pre-empted by |
|---|---|---|
| the Creator holds a second role | S4-M14 | S4-3: the Creator row offers no other role |
| a heir card mode names no heir role | S6-M05 | S4-3: mode pills only on an Heir row |
| an executor names no helper role | S6-M06 | S4-3: the Executor pill names only an Executor row, never the heir's own row |
| two different seeds with one letter | S5-M03 | S5-4: the letter refusal |

A per-kit save is a file write, never an `mr` call; its failure is the save dialog's
failure text (§S6-6).

`mr-row` blocks are S5-10's form, run by `scripts/s6-spec-gate.sh` (records
`m15_offline::record(word, j)`; `mr create --shapes <file> --network signet --height
324700 --time 1790985704 --seat-map <letters> --no-other-cards-on-these-paths …`). Added
here: `out!` is a substring no stdout line may hold, and `nocard` checks that no kit line
holds an `mr1` card chunk.

```mr-row S6-M01 the example, Bob's Heir card kept by Carol: four kits, the Creator's holds B and F
seats bacon slice flag gas
role creator=creator:B,F
role cosigner1=cosigner:M
role cosigner1=heir:G
role helper1=helper
heir-card cosigner1=executor:helper1
shape
template wsh(or_i(multi(2,@0,@1),or_i(and_v(v:pkh(@2),older(61215)),and_v(v:pkh(@3),older(26280)))))
slots none
name Vault
exit 0
out kit creator (creator):
out ms1 plates: seed B, seed F
out kit cosigner1 (co-signer):
out kit cosigner1 (heir):
out card: none (the card and the mk1 plates are with executor helper1)
out kit helper1 (helper):
out! sealed in a tamper-evident bag
nocard
```

```mr-row S6-M02 the same with Bob's Heir card Sealed (the default) and no Executor
seats bacon slice flag gas
role creator=creator:B,F
role cosigner1=cosigner:M
role cosigner1=heir:G
heir-card cosigner1=sealed
shape
template wsh(or_i(multi(2,@0,@1),or_i(and_v(v:pkh(@2),older(61215)),and_v(v:pkh(@3),older(26280)))))
slots none
name Vault
exit 0
out kit cosigner1 (heir):
out sealed in a tamper-evident bag: the card, the mk1 plates above and a sheet of the re-mint lines
```

```mr-row S6-M03 the same with Bob's Heir card Open: no bag
seats bacon slice flag gas
role creator=creator:B,F
role cosigner1=cosigner:M
role cosigner1=heir:G
heir-card cosigner1=open
shape
template wsh(or_i(multi(2,@0,@1),or_i(and_v(v:pkh(@2),older(61215)),and_v(v:pkh(@3),older(26280)))))
slots none
name Vault
exit 0
out kit cosigner1 (heir):
out! sealed in a tamper-evident bag
```

```mr-row S6-M04 a Co-signer who can spend alone only after a wait gets an unsealed kit (sealing follows the Heir role)
seats bacon slice gas
role creator=creator:B
role cosigner1=cosigner:M
role cosigner2=cosigner:G
shape
template wsh(thresh(2,pk(@0),s:pk(@1),s:pk(@2),sln:older(52560)))
slots none
name Vault
exit 0
out spending path 2: 1 of @0 (creator), @1 (cosigner1) and @2 (cosigner2), 52,560 blocks (328 to 402 days) after each deposit
out kit cosigner1 (co-signer):
out kit cosigner2 (co-signer):
out! sealed in a tamper-evident bag
```

```mr-row S6-M05 a heir card mode for a Co-signer is refused (why only Heir rows have the pills)
seats bacon slice gas
role creator=creator:B
role cosigner1=cosigner:M
role cosigner2=cosigner:G
heir-card cosigner1=sealed
shape
template wsh(thresh(2,pk(@0),s:pk(@1),s:pk(@2),sln:older(52560)))
slots none
name Vault
exit 1
err mr: `--heir-card` value 1: names no heir role (the run declares no heir role)
```

```mr-row S6-M06 an executor that is no Executor row is refused (why the pill names only Executor rows)
seats bacon slice gas
role creator=creator:B
role cosigner1=cosigner:M
role heir1=heir:G
heir-card heir1=executor:cosigner1
shape
template wsh(or_i(multi(2,@0,@1),and_v(v:pkh(@2),older(26280))))
slots none
name Vault
exit 1
err mr: `--heir-card` value 1: the executor names no helper role and no executor role without letters (the run declares no helper role and no executor role without letters)
```

```mr-row S6-M07 an Executor who keeps no heir's card still gets a kit (helper1, no card: none line); the Sealed heir's kit (heir1) holds the bag
seats bacon gas
role creator=creator:B
role heir1=heir:G
role helper1=helper
heir-card heir1=sealed
shape
template wsh(or_i(pk(@0),and_v(v:pkh(@1),older(26280))))
slots none
name Vault
exit 0
out kit helper1 (helper):
out sealed in a tamper-evident bag: the card, the mk1 plates above and a sheet of the re-mint lines
```

```mr-row S6-M08 a Creator whose only seed is the emergency key: one seed plate, so no K3 line
seats flag gas
role creator=creator:F
role heir1=heir:G
heir-card heir1=sealed
shape
template wsh(or_i(and_v(v:pkh(@0),older(61215)),and_v(v:pkh(@1),older(26280))))
slots none
name Vault
exit 0
out kit creator (creator):
out ms1 plates: seed F
```

```mr-row S6-M09 Carol, Heir and Executor, keeps Bob's heir card: two kits, the card with her Executor kit
seats bacon slice gas
role creator=creator:B
role heir1=heir:M
role heir2=heir:G
role heir2=helper
heir-card heir1=executor:heir2
heir-card heir2=sealed
shape
template wsh(or_i(pk(@0),or_i(and_v(v:pkh(@1),older(26280)),and_v(v:pkh(@2),older(26280)))))
slots none
name Vault
exit 0
out kit heir1 (heir):
out card: none (the card and the mk1 plates are with executor heir2)
out kit heir2 (heir):
out kit heir2 (helper):
out mk1 plates: seats @0, @1, @2
```

```mr-row S6-M10 a Creator who holds every seed: mr mints extra plates, each stored with the creator's copy of another seed (§S6-6)
seats bacon flag
role creator=creator:B,F
shape
template wsh(or_i(pk(@0),and_v(v:pkh(@1),older(61215))))
slots none
name Vault
exit 0
out kit creator (creator):
out ms1 plates: seed B, seed F
out 0 kit mk1 plates + 2 extra plates
out~ extra plate, set 
out~ extra mk1 plate for seat @0 (seed B): store it with the creator's copy of seed F's ms1 plate
out~ extra mk1 plate for seat @1 (seed F): store it with the creator's copy of seed B's ms1 plate
out~ for seed B: run `mr verify MR1_CARD --network signet --seeds - --keys "EXTRA_PLATE_1" "EXTRA_PLATE_2"` (at its seeds prompt, SEED_F)
out~ for seed F: run `mr verify MR1_CARD --network signet --seeds - --keys "EXTRA_PLATE_1" "EXTRA_PLATE_2"` (at its seeds prompt, SEED_B)
out~ extra plate for seat @0: `mk encode
out~ extra plate for seat @1: `mk encode
```

`verify-row` blocks take the card and the creator kit's digest from an `mr-row`'s stdout
(the indented `mr1` chunk lines after `card (<n> chunks):`, and the digest of the creator
kit's `` `mr verify MR1_CARD --network signet --digest <d>` ``), run that command with the
card put in, and check each kit's lines name `` `mr verify ``.

```verify-row S6-V01 the creator kit's own digest check passes on the example's card; every kit names `mr verify`
from S6-M01
exit 0
out card digest: matches
out verify: passed
```

`mr-cmd` blocks run a printed `mr` command as written; `lines <n>` is the stdout's line
count.

```mr-cmd S6-P01 `mr procedure` lists the procedure pages
run mr procedure
exit 0
out if-a-seat-s-key-is-in-doubt: If a seat's key is in doubt
out the-offline-computer: The offline computer
out where-each-item-is-stored: Where each item is stored
lines 27
```

## S6-10 Errata (walk rulings against spec text)

One line each: the text, the ruling, why (Brian's words).

- **S6-E1 (walk K1).** S4-2's step 6 page title "What each kit gets" (at rw:design/SPEC_w14s2_s4_create.md@8b0d8d16:L93 "| VI | Plate plan | What each kit gets |") and "Steps 4 to 6 keep today's step 3 to 5 intros" for step 6 (at rw:design/SPEC_w14s2_s4_create.md@8b0d8d16:L111 "Steps 4 to 6 keep today's step 3 to 5 intros"): step 6's page title and its rail title are "Backup kits" (so "Continue to Backup kits") and its intro §S6-2's. Why: "Use proposed text." (the rail title: §S6-13 STOP-2, W56).
- **S6-E2 (walk K2).** SPEC_ui's kit card title "the title \"<row title>'s kit\"" (at rw:design/SPEC_ui_refugium_wallet.md@8b0d8d16:L5044 "the title \"<row title>'s kit\" (card title role)"), and S4-9's one change for a person of two or more roles (at rw:design/SPEC_w14s2_s4_create.md@8b0d8d16:L726 "with one change for a person of"): on Build my own, a person with more than one kit has "<row title>'s kit (<role>)" on each (§S6-3). Why: Brian "A".
- **S6-E3 (walk K4).** Staging S6's goal "kits whose paths open only after a wait are sealed" (at rw:design/W14S2_STAGING.md@53776c35:L142 "creator's kit; kits whose paths open only after a wait are sealed.") and W67's class line ("kits of holders whose paths open only after a wait or deadline are sealed"): sealing follows the Heir role only, each Heir row Sealed by default with Open and Executor kept (§S6-5). Why: Brian "I agree with your recommendation for a".
- **S6-E4 (walk K5).** SPEC_ui's "Keep a copy" Save keeps its label after a save (at rw:design/SPEC_ui_refugium_wallet.md@8b0d8d16:L4905 "done notice (body role, `text`) and a selectable block; a later save replaces its"): on Build my own both whole-file Save buttons read "Saved. Save again…" while the kept card is saved, and each kit card gains "Save this kit's notes" with its own saved state (§S6-6). Why: Brian "A) and after successful save, the button should say something to indicate save already completed."
- **S6-E5 (walk K6).** SPEC_ui step 5 item 6 "Last, the note" (at rw:design/SPEC_ui_refugium_wallet.md@8b0d8d16:L5107 "6. Last, the note (hint role; not a selectable block)"): on Build my own, §S6-7's closing line follows that note (§S6-13 STOP-3). Why: Brian "(A)".
- **S6-E6 (walk K3, W92).** No spec text contradicted: S4's Emergency key text "kept apart from your main seed" (at rw:design/SPEC_w14s2_s4_create.md@8b0d8d16:L308 "kept apart from your main seed") now has the kit card's line behind it (§S6-4). The new kit card part is an addition to SPEC_ui's card list, not a change of one.
- **S6-E7 (walk K2).** SPEC_ui §8.3's no-card line "The card and this heir's key plates are in <the Executor row's title>'s kit.": on Build my own, when the person mr names as executor has more than one kit, it reads "The card and this heir's key plates are in <the Executor row's title>'s kit (Executor)." (§S6-3). Why: K2 titles a two-kit person's cards with the role, so the pointer must name one of them.
- **S6-E8 (W65, W66).** Staging S6's "a holderless key goes in the creator's kit" and "Every grown seed gets its own plate in its holder's kit" (at rw:design/W14S2_STAGING.md@53776c35:L140-L141 "gets its own plate in its holder's kit; a holderless key goes in the"): no spec text affected; mr already does the first (§S6-4) and the second waits for grown seeds (§S6-8).
- **S6-E9 (walk K5).** SPEC_ui §10.3's list of the files Refugium writes, "It writes exactly four kinds of file: two only to a path the holder picks in a save dialog" (at rw:design/SPEC_ui_refugium_wallet.md@8b0d8d16:L5377-L5378 "It writes exactly four kinds of file: two only to a path the holder"): on Build my own, a kit card's "Save this kit's notes" (§S6-6) is a fifth kind, written only to a path the holder picks in the save dialog; it holds one kit's notes, with role tokens and no names. Why: Brian "A) and after successful save, the button should say something to indicate save already completed." (K5 adds the button).
- **S6-E10 (s6-spec-r2-m1).** SPEC_ui §8.3's "A kit whose lines do not read so (the header's token is no row's, or it lacks an `ms1 plates:` or `mk1 plates:` line of these forms)": a kit whose `card: none (…)` line names a token with no `kit <token> (helper):` kit that reads so does not read so either (§S6-3). Why: its no-card line would name "<title>'s kit" while that card is titled "Kit".

The staging file and the walk ledger (W67's class line) are on another branch; their fold
is a FOLLOWUPS line (§S6-12 item 4).

- **S6-E11 (whole-diff s1 I-1).** SPEC_ui §8.3's item 5, "While some plate line belongs to no kit card, "Show mr's other plate lines"" (at rw:design/SPEC_ui_refugium_wallet.md@8b0d8d16:L5102 "While some plate line belongs to no kit card"): on Build my own, mr's extra-plate lines belong to the Creator's kit card (§S6-6), so that disclosure no longer holds them. Why: S6-T8 says "The kit notes name the exact commands", and on a set where mr mints extra plates the Creator's saved kit notes held no command to engrave or check them (architect-s6-wholediff-i1.md).

## S6-11 Tests

**Existing tests that change** (the gate checks each name exists):

| Test | Why |
|---|---|
| refugium-view create_menu::s4_rail_ten_steps | §S6-2: page title 6 is "Backup kits" (it asserts "What each kit gets"), and so is the rail's sixth title (it asserts "Plate plan") |
| refugium-view create_menu::s2_bmo_rail_gates_pages_and_bar | §S6-2: it asserts `m.page_intro(6) == preset.page_intro(5)`; step 6's intro is now §S6-2's, the preset's stays; and it asserts "Continue to Plate plan", now "Continue to Backup kits" |
| mr-gui create_menu_behaviour::s4c_bmo_step5_mint_button_mints | §S6-2: it presses "Continue to Plate plan", now "Continue to Backup kits" |

Unchanged, and kept as regressions: create_menu::s4_two_role_kit_lines and
s4_two_role_kit_lone_owner (they assert kit lines, not titles), create_menu::s4_minted_who_can_spend
(one kit a person: "Alice's kit", "Bob's kit", "Carol's kit"), mr-gui
create_menu_behaviour::s4c_bmo_step6_save_opens_save (it presses Save before any save),
and every preset-entry test (§S6-13 STOP-1).

**New tests** (TRACE row names; refugium-view `tests/create_menu.rs` unless marked mr-gui
`tests/create_menu_behaviour.rs`). Each is RED before its build step, except
s6_sealing_follows_heir: it pins K4's no-change ruling and passes on base, so it is written
GREEN as a regression row (its TRACE row says so), and each half is seen to fail once under
a scratch plant that is then reverted: the Heir half with a new Heir row's default set to
`HeirCard::Open` (menu/people.rs), the Co-signer half with kits.rs's `sealed` set true for
every kit:

| Test | Asserts |
|---|---|
| s6_page_title_intro | §S6-2: Build my own's `page_title(6)` is "Backup kits" and `page_intro(6)` is S6-T2; the preset entry's `page_title(5)` and `page_intro(5)` are today's |
| s6_two_kit_titles | §S6-3: row S6-M01's setup gives the four titles of S6-T3, in mr's order; with Bob only Heir (one kit), "Bob's kit"; a plain card stays "Kit"; each card's spoken label is its title; with row S6-M09's setup, Carol's cards are "Carol's kit (Heir)" and "Carol's kit (Executor)" and Bob's no-card line reads "The card and this heir's key plates are in Carol's kit (Executor)."; with row S6-M01's setup (the Executor has one kit) Bob's no-card line reads "The card and this heir's key plates are in Carol's kit." |
| s6_executor_kit_plain | §S6-3: with `kit helper1 (helper):` reading (`mk1 plates: seats @0, @1`) Bob's Heir card reads, no-card line "The card and this heir's key plates are in Carol's kit."; with it naming seat @7 (no such seat), Carol's Executor card and Bob's Heir card are plain "Kit" cards, Bob's with no tiles, no no-card line and notes starting `kit cosigner1 (heir):` then its `card: none (…)` line; Alice's card and Carol's Heir card (when she has one) still read; no total; with no `(helper)` kit at all Bob's card is plain |
| s6_emergency_plate_line | §S6-4: S6-T4 on Alice's card only, after the count line, in its spoken description; with letters C and K picked at step 4 it reads "Keep seed plate K in a different place from seed plate C; …"; none with no emergency key; none when Alice's only seed is the emergency key (row S6-M08's setup) |
| s6_sealing_follows_heir | §S6-5: an Heir row untouched sends `heir-card <token>=sealed` and its card has the bag; a Co-signer on a Decaying multisig (row S6-M04's setup) gets no bag |
| s6_kit_save_writes_notes | §S6-6: a per-kit save writes the card's notes lines, each ended by `\n`, to the path given; the dialog starts at `kit-notes-<set id>-cosigner1-heir.txt` for Bob's Heir kit and `kit-notes-<set id>-creator.txt` for Alice's; after it the button reads S6-T7 and the card shows "Saved to <path>."; the to-do save line, the close question, the whole-file label and `saved_to()` (step 5's and step 6's whole-file "Saved to" line) are unchanged; disabled with the whole-file reason, keeping its label, while a consent waits; a Mint giving another card restores "Save this kit's notes" and drops the card's "Saved to" line, a Mint giving the same card keeps both; a plain "Kit" card's button starts at its header's token and writes its block |
| s6_creator_only_kit_save_holds_extra_plates | §S6-6 (S6-E11): a Creator-only set (Alice alone, a Multisig path and an Emergency key path at 61215 blocks, letters B and F): Alice's `kit_save_text(0)` holds, in mr's order, the two `extra plate, set ` labels, `extra mk1 plate for seat @0 (seed B): store it with the creator's copy of seed F's ms1 plate`, the same for @1 with B, ``for seed B: run `mr verify``, ``for seed F: run `mr verify``, ``extra plate for seat @0: `mk encode`` and the same for @1; it equals her card's notes; no line of `other_lines` begins `extra plate`, `extra mk1 plate for seat ` or `for seed `, and `other_lines` still holds `0 kit mk1 plates + 2 extra plates`; `kits::read` (the preset entry's) keeps them in `other_lines` |
| s6_whole_save_saved_state | §S6-6: before a save "Save as text file…"; after a whole-file save, step 5's and step 6's buttons read S6-T5, still enabled; a failed save leaves the label; a Mint giving another card restores "Save as text file…"; a Mint giving the same card keeps S6-T5; the preset entry's label after a save stays "Save as text file…" |
| s6_closing_line | §S6-7: S6-T8 once on step 6, after item 6's note and before "Saved to <path>." |
| mr-gui s6_kit_page_on_screen | §S6-1 to §S6-7 drawn: the title, both buttons in each card's notes row, the K3 line; pressing a card's "Save this kit's notes" opens the save dialog at that kit's name; after a save the button is found by the accessible label "Saved. Save again"; with that card's notes open, its "Saved to" line lies below its buttons row and above the notes block; while a consent waits, no card shows a reason line and each per-kit button's accessible description is the bar's reason |

## S6-12 Build impact (FOLLOWUPS lines)

1. (`deferred`, Preset multi-role phase) `s6-emergency-key-own-kit`: walk K3's FOLLOWUP,
   filed in design/FOLLOWUPS.md by this PR (Brian: "Let us not forget").
2. (`owed-to-build`) SPEC_ui §8.3 gets a pointer under S5's: "Step 6 of the Build my own
   entry is specified in design/SPEC_w14s2_s6_kits.md."
3. (`deferred-minor`, the grown-seed stage) W66 binds the stage that ships grown seeds:
   each grown seed's own plate in its holder's kit; the parent a secondary backup only.
4. (`deferred-minor`, S6) Fold S6-E3 into the staging file's S6 goal (L142) and the walk
   ledger's W67 class line.
5. (`deferred-minor`, S6) WORDING_REVIEW: the master list is mnemonic-refugium
   `design/WORDING_REVIEW.md`, outside this PR; add S6-W1 to S6-W5 there (the
   coordinator, at landing; precedent `s4-close-c11-wording-review`).
6. (`deferred`, Preset multi-role phase) `s6-preset-kit-save`: whether the preset entry's
   step 5 takes K5's per-kit Save and saved states and K6's closing line (§S6-13 STOP-1).
7. (`owed-to-build`) SPEC_ui §8.3 gets the two-kit form of the no-card line (§S6-3,
   S6-E7) directly under the existing one, and crates/refugium-view/src/create/texts.rs
   gets a second constant `NO_CARD_LINE_EXECUTOR_KIT` holding it, added to the list of
   constants pinned against SPEC_ui §8.3 (texts.rs:702).
8. (`owed-to-build`) SPEC_ui §10.3's "This round" paragraph (S6-E9) reads "It writes exactly five kinds of file: three only to a path the holder picks in a save dialog, a minted card's "Save as text file…" (§8.3), a Build my own kit card's "Save this kit's notes" (design/SPEC_w14s2_s6_kits.md §S6-6) and "Save unsigned PSBT…" (§12.3); and the scan record," in place of "It writes exactly four kinds of file: two only to a path the holder picks in a save dialog, a minted card's "Save as text file…" (§8.3) and "Save unsigned PSBT…" (§12.3); and the scan record,", and "and the text file holds role tokens, never names" reads "and the text files hold role tokens, never names".

No `mr` or `md-cli` flag or printed text changes here, so the toolkit manual has no
lockstep change.

## S6-13 STOPs (ruled)

The architect ruled each (design/agent-reports/architect-s6-spec-stops.md); the sections
above carry the ruled text. Rulings: STOP-1 (a), with §S6-12 item 6 for the preset entry;
STOP-2 (b), §S6-2; STOP-3 (b), §S6-7; STOP-4 (a) to (f) as recommended, §S6-6. The
questions as the draft put them:

- **STOP-1 (scope: Build my own only?).** Question: do K5's per-kit Save and saved states
  and K6's line also go on the preset entry's step 5? Options: (a) Build my own only; the
  preset entry keeps today's step 5 whole; (b) both entries. Recommendation: (a). Presets
  are frozen (W71; S5 STOP-3 confirmed the same scope for S5), the K walk was of Build my
  own's step 6, and K1 and K2 already reach Build my own only (its own title array; a
  preset person has one role).
- **STOP-2 (rail title).** Question: K1 rules the page title; does the rail title "Plate
  plan" (and "Continue to Plate plan") become "Backup kits" too? Options: (a) keep "Plate
  plan"; (b) "Backup kits" in the rail and in "Continue to Backup kits". Recommendation:
  (b): W56 asks that the step declare it is about backup kits, and a rail and button naming
  another thing than the page they open is a mismatch the holder sees on every visit.
  Ruled (b).
- **STOP-3 (K6's place).** Question: "one closing line after the cards": where among
  item 3 to item 6 (the mk1 note, the checklist, "Show mr's other plate lines", the "Create
  ends here" note)? Options: (a) directly under the cards; (b) last, under the "Create ends
  here" note; (c) in place of that note. Recommendation: (b): "closing" reads as last; the
  "Create ends here" note says what this version does not do and K6 says what to do next,
  so both stand.
- **STOP-4 (per-kit Save's behaviour).** K5 rules the button and a saved state; it does not
  rule: (a) the dialog's starting file name; (b) the gate while a consent waits; (c)
  whether the button stays enabled after a save, and the dialog's replace and failure
  texts; (d) when its saved state goes; (e) whether the card shows "Saved to <path>.";
  (f) whether a plain "Kit" card gets the button. Recommendations, as the draft writes them:
  (a) `kit-notes-<set id>-<token>.txt`, `-<token>-<role>` for a person with two kits (no
  name: names never leave this computer in files the holder hands on, and mr's tokens are
  what the notes use); (b) the whole-file Save's gate and reason; (c) stays enabled, today's
  dialog texts (minimize-user-work: a re-save to a second stick costs one press); (d) as
  the card's own saved state; (e) yes, under the card's buttons (the holder sees which file
  holds that kit); (f) yes, it writes its block (the person still needs their kit).

## S6-14 What the gate checks and does not

`scripts/s6-spec-gate.sh` checks:
- every `(at <repo>:<path>@<commit>:L<n>[-L<m>] "<anchor>")` cite: `git show
  <commit>:<path>` in that repo, and the anchor occurs in that line range;
- each `text S6-T1` to `S6-T4` and `S6-T8` block equals the walk notes' text (K1 title and
  intro, the K2 example titles, K3's line, K6's line), read at coord a1331dca;
- every W number, against the walk handoff;
- every test name in §S6-11's "Existing tests that change";
- every `mr-row` against the installed `mr` (exit, `out`/`err` whole lines, `out~`/`err~`
  substrings, `out!` absent, `nocard`);
- every `verify-row` (the kit's own `mr verify` command run on the row's card) and every
  `mr-cmd`;
- every `` `mr <subcommand>`` the spec prints is a subcommand on mr master e329ab29
  (`crates/mr-cli/src/main.rs`'s `Command` enum).

It does **not** check: layout, roles, colours or the spoken form; the PROVISIONAL words
(S6-T5 to S6-T7: WORDING_REVIEW); that the build follows the spec; the new tests (they do
not exist yet); the STOP rulings; the save dialog's behaviour (it is today's, not re-run);
mr's kit rule beyond the rows (mr's own tests); cites written without `(at …)`; flags
of an mr subcommand (only its name); the FOLLOWUPS entries (the author's report checks
them by hand, so the gate reads no file CI skips beyond this spec).
