# SPEC: add a refuge after mint (addendum), in mr-gui, Restore and `mr`

Status: draft 1, 2026-11-22. Author: Claude Opus 5.5 (claude-opus-5-5). Branch
`spec/addendum-after-mint` from refugium-wallet origin/main 4656cd30; mnemonic-refugium
master d19c61c09; mnemonic-toolkit master 133461fe. Sonnet-proof: every holder text is in
§AA-12 by id, every refusal has its state or exit code, every TRACE row (§AA-13) has its
expected output. Machine gate: `scripts/addendum-spec-gate.sh` (what it checks and does not:
§AA-17).

## AA-0 Why, where, and the sources

**Ruling.** Brian, walk D14 (at coord:coordinator/agent-reports/walk-mrgui-fh-1122.md@28d51ec88:L45 "The ability to add more refuges later is a big deal"):
adding a refuge to a minted Refugium is required, and the 16 spare slots stay. This
overrides recommendation (a) of the refuge-paths ruling (at coord:coordinator/agent-reports/architect-refuge-paths-1122.md@28d51ec88:L125 "Recommendation for v1: (a) refuse adding a refuge after mint").
D15: the minted file's text says what to do instead (§AA-10 item 1).

**What exists.** `mr` already mints an addendum card: `create --addendum-to`, its σ_base
computed from the cards given (at mr:design/SPEC_refugium_mr1.md@d19c61c09:L21076-L21081 "σ_base is the chain's next free slot"),
the contiguity check AT74 and the chain-wide checks, the kit sheets of a later card, the
`--kits-updated` gate and the page "Adding a person (addendum)". mr-codec's `api::create`
takes every field an addendum run needs (`addendum_to`, `card`, `no_other_addenda`,
`root_letters`, `grown`: at mr:crates/mr-codec/src/app/request.rs@d19c61c09:L28 "pub addendum_to: Option<String>,"),
and every read call takes the chain (`VerifyRequest.chain`, `ExportRequest.more`,
`AddressRequest.chain`, `MemberRequest.chain` with `kits_updated`,
`FirstReceivableEpochRequest.chain`). refugium-wallet has no addendum support.

**The one gap** (refuge-paths ruling §3, at coord:coordinator/agent-reports/architect-refuge-paths-1122.md@28d51ec88:L98-L99 "σ_base counts only the addenda **given to the run**"):
an addendum made without an earlier one takes the same slots, so an existing seat's key is
the same in two refuges. This spec closes it by the **full-chain guard** (§AA-2).

**Where this spec lives, and why.** refugium-wallet owns most of it: the file ledger, the
minted overview's button, the journey, the kit day, Restore and the wallet (§AA-3 to §AA-8).
`mr`'s part is one rule, its texts and the sentences they change (§AA-9); the mr build
applies §AA-9 to `design/SPEC_refugium_mr1.md` in its own PR, as an erratum. mr-sitting
gains nothing (§AA-7).

**What this spec does not change.** No wire bit, no path, no derivation: an addendum's
slots and seats are §5d's. No save-file format version: the new records are new kinds,
which every build keeps byte for byte (at rw:design/SPEC_gui_save_load_v0.md@4656cd30:L112 "A record of a kind this build does not know is kept byte for byte"). No successor, no
room successor, no `mr lost-or-stolen` in mr-gui. Steps 7 to 10 of the addendum's rail are
exactly as the base's are in the build (disabled while they are disabled for a first mint).

## AA-1 Terms

- **Plate** (holder word) = card (`mr` word). The holder sees "Refugium plate"; `mr`
  texts keep "card".
- **Base card**: the minted file's first card (the finished setup's kind 0x0004 record).
- **Addendum**: a later card made by `create --addendum-to <base>`. In mr-gui, plate 2,
  3, … of a Refugium, in the order minted.
- **The chain** (of a minted file): the base card, then every addendum its ledger
  (§AA-3) holds, in ledger order.
- **Ledger**: the item's kind 0x0004/0x0005/0x0009 records (the base card) plus its kind
  0x000E records (§AA-3), one per addendum.
- **Addendum mode**: Create working on a new refuge of a minted file (§AA-5).
- **Chain seats**: the base card's seats (the base draft's `seats(people, plane)`,
  at rw:crates/refugium-view/src/create/menu/derive.rs@4656cd30:L34-L63 "pub fn seats(people: &People, plane: &Plane) -> Seats {"),
  then each addendum record's `new_seats`, in ledger order.

## AA-2 The full-chain guard

An addendum is minted only against the whole chain. Four parts; each closes one way two
addenda could take the same slots.

**G1 (`mr`, every chain run attests the whole chain).** `create --addendum-to` and
`create --supersedes` require `--no-other-addenda` on every run, with or without addenda
given; it now says "every addendum of the live base card is given with `--card`". Today it
is required only when no addendum is given and refused when one is (at mr:design/SPEC_refugium_mr1.md@d19c61c09:L22797-L22804 "4. The addenda answer"),
so a run given plate 2 but not plate 3 attests nothing and mints over plate 3's slots
(the contiguity check sees a gap in the middle of the chain, never a missing last card).
Texts, sentences and tests: §AA-9.

**G2 (mr-gui, the ledger is the only source).** mr-gui mints an addendum only from an open
file whose item holds the base card, and only with every card of the item's ledger: the
request's `addendum_to` is the base card, its `card` every 0x000E record's card in ledger
order, and `no_other_addenda` true. mr-gui never mints an addendum from memory, from typed
card strings or from a Restore draft. Every addendum it mints is written into the ledger at
once (§AA-3 "Writing"); until that write succeeds, Mint of a further addendum is disabled
(AA-T15).

**G3 (mr-gui, the kit count).** On step 5, before Mint, mr-gui lists the chain's plates
(AA-T10) and asks how many Refugium plates one kit holds (AA-T11). Mint is enabled only
when the typed number equals the ledger's plate count. Fewer: AA-T12 (a plate of this file
has not reached the kits). More: AA-T13 (a kit holds a plate this file did not make: a
copy of this file, or `mr`, made an addendum this ledger lacks, and minting here would
take its slots).

**G4 (mr-gui, kits before the next addendum).** An addendum's record carries
`kits_updated`, false at Mint and set by the tick AA-T20 on its Backup kits step. While any
record has it false, "Add a refuge (addendum)" is disabled (AA-T03), and that addendum's
refuges hand out no address (`kits_updated` is passed to `mr` only when the tick is set;
§AA-8). So when G3 asks, every plate the ledger holds is in every kit, and a plate a kit
holds beyond them is one this file did not make.

**What is refused, in one place.** `mr`: an addendum or successor run without
`--no-other-addenda` (usage, exit 2, AA-M1). mr-gui: the button's disabled states
(§AA-4), Mint while the count does not match (AA-T12, AA-T13), a further addendum while a
record is unsaved (AA-T15) or its kits are not ticked (AA-T03), and a new refuge that uses
an existing key more times than the chain has it (AA-T43).

**Soundness, and what remains.** With G1 to G4, two addenda share slots only if a holder
(a) mints from two copies of one file whose ledgers have diverged, (b) the first addendum's
plate has not reached the kit counted, and (c) the holder answers G3 with a count that
matches the stale copy. (b) is refused by G4 in the copy that made it, so it holds only in
the window between one copy's Mint and its kit day, and only for a holder working from a
second copy in that window. No format change closes this without a registry: whoever mints
must still know which slots are taken (refuge-paths ruling §3). The result of the residual
is key reuse across two refuges, not lost coins: AT74 warns when both plates are read, and
`export` reads every card (at mr:design/SPEC_refugium_mr1.md@d19c61c09:L21804-L21806 "its slots overlap card <d'>'s: two addenda were each made without the other; keep both cards"). Must-decide MD-3 asks Brian to accept it.

## AA-3 The file: the ledger records

**Kind 0x000E, addendum record** (home tier 2; 0x000B to 0x000D are taken or held: 0x000D is the step record, and (at rw:crates/refugium-view/src/saveload/format.rs@4656cd30:L73 "0x000B is the saved-PSBT note's and 0x000C is held for the Restore")).
One per addendum, in a finished setup's item only, after the item's other records, in mint
order. Its bytes are UTF-8 JSON, one object, keys in this order:

| key | value |
|---|---|
| `schema` | 1 |
| `card` | the addendum's strings, an array, as the Minted card holds them |
| `digest` | its card digest, 16 lowercase hex |
| `kit_notes` | exactly the text its kit-notes "Save as text file…" writes (as kind 0x0009 for the base) |
| `draft` | the addendum-mode Create draft at Mint (`to_draft()`'s JSON, as a value, not a string) |
| `refuges` | the ids (`RefugeId`, numbers) of the refuges this card adds, plane order |
| `new_seats` | one object per seat this card adds, ascending: `{"seat": <card seat>, "seed": <seed_value>, "letter": "<L>"}` |
| `replay` | `{"height": <u64>, "time": <u64>, "now": <u64>, "consents": <u8>}`, as the base's kind 0x000A holds them |
| `kits_updated` | `false` at Mint; the tick AA-T20 writes `true`, its untick `false` |

**Kind 0x000F, pending addendum** (home tier 2): the addendum-mode draft before Mint
(`to_draft()`'s UTF-8 JSON). At most one per item. Written by addendum mode's autosave
(as the file-handling note's autosave writes an edited refuge); removed in the same save
that writes the 0x000E record of its Mint, or by Discard (AA-T08).

**Kind 0x0010, Restore later card** (home tier 2): one per "Later plate" field of a Restore
draft (§AA-8), in field order, the field's text as typed (UTF-8). Written with the Restore
draft's other records, replaced as they are (it joins `KNOWN_KINDS`, as 0x000E and 0x000F
do).

**Writing.** A Mint in addendum mode that gives a card (code 0) writes, in one save, with no
question: the 0x000E record, and the removal of the 0x000F record. On success the save line
reads AA-T16. On failure the save line shows today's failure text, AA-T15 shows under the
Minted card, the close question counts the work as unsaved, and every save retries the
write. The item keeps kind 3; its name record is unchanged.

**Reading.** A finished setup's ledger is its base records plus every 0x000E record whose
JSON parses with `schema` 1 and whose `digest` is 16 lowercase hex; a 0x000E record that
does not is kept byte for byte (the open item holds every 0x000E record's bytes, and a
save writes each back in its place: a readable one re-serialized only when its
`kits_updated` changed, an unreadable one unchanged; a save never drops one) and makes the
item **unreadable for addenda**: the overview
shows AA-T02 on the button, and Restore opens the item with AA-T54. A build before this
spec keeps the new records and shows the base card alone; it has no addendum path, so it
cannot make a blind addendum.

## AA-4 The minted overview: "Add a refuge (addendum)"

The walk fold puts a placeholder button "Add a refuge (addendum)" on a minted file's
overview (D14). This spec makes it live. It is enabled when none of the reasons below
applies; otherwise disabled, its tooltip and the line under it the first reason that
applies, in this order:

1. The item cannot be continued: its 0x0002 and 0x000A records do not rebuild its card
   (the T30/T31 check of SL-11, at rw:design/SPEC_gui_save_load_v0.md@4656cd30:L439 "A finished setup can continue when it holds exactly one Create draft record"), or a 0x000E record is unreadable: AA-T02.
2. The base draft is a preset's: AA-T01 (MD-1).
3. A 0x000F record exists: AA-T09.
4. A minted plate's 0x000E record is not yet written to the file (§AA-3 "Writing"):
   AA-T15.
5. A 0x000E record has `kits_updated` false: AA-T03, naming the first such record's
   refuges.
6. The chain has 8 refuges: AA-T04.

The rebuild check of item 1 runs when the overview opens (off the event loop, as
Continue's call does); until it answers, the button is disabled with AA-T17.

**Refuge lines.** Each refuge of the chain has one overview line, base refuges first, then
each addendum's in ledger order. A refuge of an addendum ends with AA-T05. A pending
refuge (0x000F) has the line AA-T07 with [Continue] and [Discard]. Edit, Rename and Delete
stay disabled on every minted refuge (D13).

**Press.** Opens Create in addendum mode at step 1 (§AA-5), its first line AA-T06.

## AA-5 The journey (addendum mode)

Addendum mode is Build my own's ten-step rail on a model loaded from the newest draft of
the chain (the last 0x000E record's `draft`, else the base 0x0002). Every minted refuge,
every existing person and every existing seed is locked. The model's step-4 state (its
`keys`, `sitting` and makes) starts empty: it holds only the new seeds'; a chain seat's key
is read from the ledger's drafts (step 5, `keys`). Autosave writes the 0x000F record
on every change (the file is open by construction). "Done" returns to the overview at any
step; the work stays in 0x000F.

**Step 1, Start.** The name prompt, then "Start from" (a preset, Build my own, or a copy of
an existing refuge), exactly as the file-handling note's "+ Add a refuge" (D10, D11, D12);
the name is refused when any refuge of the chain has it (that note's duplicate text). The
copy list holds every refuge of the chain.

**Step 2, People and roles.** Existing people's rows are shown, locked, under AA-T40.
"Add a person" adds a new person as step 2 does today (name, role). An existing person's
role cannot change. A new person's row can be removed until Mint.

**Step 3, Refuges.** The new refuge is the editing target. Every minted refuge is locked,
with AA-T42. "Add a refuge here" stays enabled, so one addendum may add more than one
refuge (each new refuge editable until Mint); the chain's 8-refuge cap applies (AA-T04
as the button's disabled text). A path may use any person; the seed it uses is
`seed_of(people, path, person)` as today.

**Seats** (§AA-1's chain seats, then the new refuges). The seat algorithm of
`derive::seats` runs over the new refuges in plane order with `out.seats` preloaded with
the chain seats. Where it would push a seat whose seed already has a chain seat, step 3's
gate refuses with AA-T43 on that path (at mr:design/SPEC_refugium_mr1.md@d19c61c09:L21096-L21097 "so an existing seed never fills a new seat"). Every other pushed seat is a **new seat** (seed
new to the chain), numbered on from the chain's highest seat. The shapes file is
`refuge_blocks` over the new refuges only, templates in card seats, each with its `name`
line.

**Step 4, Seeds and keys.** Only new seeds. With none: AA-T30, and the step is complete.
Otherwise step 4 as today for those seeds, with these limits: a new seed's make is `draws`
or `existing` (a brought seed; MD-5), never `grown root <n>` (an addendum takes no root,
AT21) and never the phone wallet (the chain's hot seat is in one base shape, chain-wide
check 4). Letters: each new seed takes the lowest letter B to P that no chain seat has and
no earlier new seed took; a brought seed whose letter a chain seat has is refused on step
4 with AA-T45 (a letter names one seed within a chain). The sitting plan (§AA-7) holds only
the new seeds.

**Step 5, Check and mint.** Check (D8, D9) runs the request below and writes nothing. Above
Mint: AA-T10, AA-T11 and the count field (digits only, at most 2; empty or 0 shows no line
and keeps Mint disabled), then AA-T12, AA-T13 or AA-T14 as the count compares. Mint runs
Check first, then mints. The request (every other field `CreateRequest::default()`'s):

- `addendum_to`: the base card's strings joined by one space; `card`: each 0x000E record's
  strings joined by one space, ledger order; `no_other_addenda`: true;
- `shapes`: the file above; `seat_map`: one letter per card seat 0 … m_a − 1 (chain seats'
  letters, then the new seats'); `role`: today's role values over every person of the
  chain (existing and new); `heir_card`: the base draft's;
- `keys`: for each seat a new shape uses, ascending: a chain seat's key as the draft that
  added it carries it (the draft's `keys` text for that seat, else the `record @<j>=` line of
  that draft's `sitting.handback`); a new seat's from this step's hand-back `record` line;
- `root_letters` and `grown`: when the newest card's kit notes hold a line starting "later
  cards are addenda or successors", the flags between its "these flags, as printed: `" and
  the next "`", each value parsed by `mr_codec::chain_text::parse_root_letters` and
  `parse_grown`; else none;
- `no_other_cards_on_these_paths`: true (as the base, at rw:crates/refugium-view/src/create/run.rs@4656cd30:L224-L226 "every call attests");
- `height`, `time`: the tip; the consents as ticked; no `root_record`, no hot field, no
  `room`, no `horizon`.

A chain seat with no key source refuses Check and Mint with AA-T44. `mr`'s refusals show as
today's refusal panel (AT74, the chain-wide checks, AT18 for no room, AT17 for no letter).

**Step 6, Backup kits.** The addendum's kit cards, from its `create` output, as step 6
shows a base mint's, under AA-T21. After the cards: the tick AA-T20 (§AA-6).

**Steps 7 to 10.** As the base's in this build.

## AA-6 Kits: what a kit day does with an addendum

Every kit keeps every later card (AT1, AT2; `--room`'s help AT19). For mr-gui: the
addendum's plate goes into every kit of the Refugium, existing and new; a new person's new
kit holds every plate of the chain (mr's sheet part "if this kit is new to this set").
A sealed heir kit gets the new plate in a second sealed bag beside the first; the first
seal is not broken (AA-T21; MD-4). The holder ticks AA-T20 when every kit holds it. The
tick sets the record's `kits_updated`; until then G4 holds. Kits are made from `mr`'s kit
sheets unchanged: §5d *Kit sheets of a later card* decides their plates and copies.

## AA-7 The sitting day for an addendum

A sitting is needed only when step 4 has a new seed. The plan (I1) holds one `key <L>`
block per new seed (`make draws`, or `make existing` with `key ?` for a brought seed), its `seat @<j> m/270028h/1h/<j>h` lines
at the new seats, no `root` block and no `hot` block. mr-gui reads the hand-back's `record`
lines as keys (the `--root-record` route is not used: it is refused with `--addendum-to`).
mr-sitting is unchanged: its plan grammar already takes this plan. The closing sitting
(step 8) is as the base's in this build.

## AA-8 Watching and spending: Restore and the wallet

**Every mr call on a chain takes the chain.** For a refuge on card c of a chain: the
positional `card` is card c; the chain (`VerifyRequest.chain.card`, `ExportRequest.more`,
`AddressRequest.chain.card`, `MemberRequest.chain.card`,
`FirstReceivableEpochRequest.chain.card`) is every other card of the chain, base first,
then ledger order. A refuge is named by (card, shape). `export` runs once with the base
positional and every addendum in `more`.

**Hand-out on an addendum.** `address` and `member` (hand-out forms) on card c ≥ 2 pass
`kits_updated` = card c's digest only when its record's `kits_updated` is true. When false,
the refuge shows AA-T50 in place of any address, and no call is made.

**A finished setup opened in Restore** takes its chain from the ledger, with no typing.

**Restore from plates (no file).** The card step gains "Add a later plate" (AA-T51) under
the card field, with AA-T52; each press adds a field "Later plate <i>" (i from 2), at most
7. A later plate that is not a later card of this Refugium is refused by `mr` (AT12's
not-linked text, shown as today's refusal). Restore watches and spends every refuge of
every plate given. A refuge on a typed later plate shows AA-T53 in place of Receive: Restore
hands out no address on an addendum (it cannot know every kit holds it).

## AA-9 `mr`: the G1 rule (the mr build's spec delta)

**The rule.** §5d *What `create` checks, in order*, step 4, is replaced by: "4. The addenda
answer: without `--no-other-addenda`, usage, exit 2: \"`<flag>` needs every addendum of card
<d> with `--card`, then `--no-other-addenda`, which says none is left out: the run counts
only the cards it is given\", <flag> `--addendum-to` or `--supersedes`." The second text
(\"`--no-other-addenda`: card <d'> given with `--card` is an addendum of card <d>: drop
`--no-other-addenda`\") is deleted; a run given addenda and `--no-other-addenda` goes on.

**Sentences that change** (each old text is quoted exactly; the new text replaces it):

| # | where | old | new |
|---|---|---|---|
| S1 | (at mr:design/SPEC_refugium_mr1.md@d19c61c09:L21078-L21079 "parent and of every addendum of the parent given to the run with `--card` (none under `--no-other-addenda`).") | "given to the run with `--card` (none under `--no-other-addenda`)." | "given to the run with `--card`, which `--no-other-addenda` attests is every addendum of the parent." |
| S2 | (at mr:design/SPEC_refugium_mr1.md@d19c61c09:L22313-L22315 "then `--no-other-addenda` when none of them is an addendum of the live base card (review r1 I-3: step 4 of *What `create` checks* requires it then), then") | that text | "then `--no-other-addenda` (step 4 of *What `create` checks* requires it on every run), then" |
| S3 | (at mr:design/SPEC_refugium_mr1.md@d19c61c09:L22797-L22804 "4. The addenda answer: unless a card given with `--card` is an addendum") | step 4 whole | the rule above |
| S4 | (at mr:design/SPEC_refugium_mr1.md@d19c61c09:L23765-L23766 "set as `--card`, and `--no-other-addenda` when none of them is an addendum of the live card,") | that text | "set as `--card`, then `--no-other-addenda`," |
| S5 | (at mr:design/SPEC_refugium_mr1.md@d19c61c09:L24693-L24694 "then `--no-other-addenda` when none of them is an addendum of the live base card;") | that text | "then `--no-other-addenda`;" |
| S6 | (at mr:design/SPEC_refugium_mr1.md@d19c61c09:L27843-L27844 "`--no-other-addenda` attests that the live base card has no addendum (required when no `--card` is an addendum of it);") | that text | "`--no-other-addenda` attests that every addendum of the live base card is given with `--card` (required with `--addendum-to` and `--supersedes`);" |

**Code points** (the build's map, not exhaustive of tests):
`chainrun.rs` step 4 (at mr:crates/mr-codec/src/app/create/chainrun.rs@d19c61c09:L543-L553 "if addenda.is_empty() && !a.no_other_addenda {");
the two composed heads that compute `no_other_addenda` from the cards given become `true`
(at mr:crates/mr-codec/src/app/create/chainrun.rs@d19c61c09:L1979 "no_other_addenda: !cards[1..].iter().any(|c| {") and
(at mr:crates/mr-cli/src/lost_or_stolen/succ.rs@d19c61c09:L219 "no_other_addenda: !others.iter().any(|&c| {");
`chain_text::addenda_answer_needed` takes AA-M1, `no_other_addenda_with_addendum` is
deleted; the page body (at mr:crates/mr-codec/src/fold_j_pages.in@d19c61c09:L95-L96 "set as `--card`, and `--no-other-addenda` when none of them is an addendum of the live card,") takes S4's new text;
the flag's help (at mr:crates/mr-cli/src/create.rs@d19c61c09:L84 "Attest that the live base card has no addendum (required when no")
becomes AA-M2. `kits.rs`'s have-list prints the flag when given, unchanged.

**Toolkit manual, in lockstep** (mnemonic-toolkit `docs/manual/src/40-cli-reference/45-mr.md`):
(at tk:docs/manual/src/40-cli-reference/45-mr.md@133461fe:L2806 "| `--no-other-addenda` | Attest that the live base card has no addendum (required when no `--card` is an addendum of it) |") its second cell becomes AA-M2 without the final period;
(at tk:docs/manual/src/40-cli-reference/45-mr.md@133461fe:L6043 "`--no-other-addenda` when none is an addendum of the live base card, then") becomes "`--no-other-addenda`, then";
(at tk:docs/manual/src/40-cli-reference/45-mr.md@133461fe:L6375-L6376 "set as `--card`, and `--no-other-addenda` when none of them is an addendum of the live card,") becomes S4's new text.

**Erratum.** The mr build adds the next free errata entry (E101 at d19c61c09) citing this
section.

**Tests that change** (from a scratch run of the rule on d19c61c09, §AA-16): every test
listed in §AA-14's mr table.

## AA-10 refugium-wallet sentences that change

1. The file-handling note's FH-13 and the walk fold's placeholder text: on a minted Build
   my own file the button is live (§AA-4); FH-13's minted reason is replaced by §AA-4's
   reasons. Pre-mint "Add a refuge" (FH-10) is unchanged.
2. SL-2's kinds table gains 0x000E, 0x000F and 0x0010 (§AA-3); `KNOWN_KINDS` gains them.
3. SL-11's "After a Mint" paragraph gains: "A Mint in addendum mode writes a 0x000E record
   (SPEC_addendum_after_mint §AA-3) and changes no other record of the item."
4. SPEC_ui §12.1's Restore requests (at rw:crates/refugium-view/src/restore/check.rs@4656cd30:L103-L110 "pub(crate) fn export_request(&self, tip: Tip) -> ExportRequest {")
   gain the chain (§AA-8).

## AA-11 Must-decides (product; each with the recommendation this draft is written to)

- **MD-1 Presets.** Offer "Add a refuge (addendum)" on a preset's minted file? Draft: no in
  v1 (AA-T01), since a preset's people are rows, not Build my own people, and step 3's
  editor needs the latter; a follow-up spec maps a preset's seats into Build my own.
- **MD-2 The kit count (G3).** Is a typed count acceptable friction on every addendum?
  Draft: yes; a tick would be an attestation from memory, the count makes the holder look
  at a kit.
- **MD-3 The residual (§AA-2).** Accept, for v1, key reuse after two copies of one file each
  mint before the first's kit day? Draft: accept; the alternative is a wire change (a
  per-addendum index), which this spec does not specify.
- **MD-4 Sealed kits.** The new plate goes in a second sealed bag beside the first; the
  first seal stays intact. Draft: yes (AA-T21).
- **MD-5 New seeds.** A new person's seed may be made by draws or brought, as on a first
  mint. Draft: both.
- **MD-6 A plate this file did not make.** No import in v1 (AA-T13 says to use the copy that
  made it). Draft: no import.
- **MD-7 Wording.** The button label "Add a refuge (addendum)" and "plate <i>" in holder
  texts. Draft: as written; every AA-T text is PROVISIONAL until the walk (§AA-15).

## AA-12 Texts (holder; PROVISIONAL until the walk)

| id | where | text |
|---|---|---|
| AA-T01 | button disabled, preset | "<preset title> was minted from a preset, so this version cannot add a refuge to it. A Refugium made with Build my own can add refuges after minting." |
| AA-T02 | button disabled, cannot rebuild | "This version of Refugium Wallet cannot rebuild this Refugium from this file, so it cannot add a refuge to it. Nothing in the file has changed." |
| AA-T03 | button disabled, kits | "Finish the backup kits of <refuge list> first: every kit of this Refugium must hold its new plate before another refuge is added." |
| AA-T04 | button disabled, cap | "This Refugium has 8 refuges, the most one Refugium holds." |
| AA-T05 | overview line suffix | " · added later, on plate <i>" |
| AA-T06 | addendum mode, first line | "Adding a refuge to <file name>. The refuges already minted stay as they are. The new refuge goes on a new Refugium plate, and every kit gets a copy." |
| AA-T07 | overview, pending | "<name> · not minted yet" |
| AA-T08 | Discard confirm | "Discard <name>? Nothing was minted for it, so no kit changes." Buttons "Discard" (amber), "Go back" (default). |
| AA-T09 | button disabled, pending | "Finish or discard <name> first." |
| AA-T10 | step 5, list head, then one line per plate | "This Refugium has <n> Refugium <plate\|plates>:" then "<i>. Plate <digest>: <refuge list>" |
| AA-T11 | step 5, question | "Open one kit of this Refugium, such as your own. How many Refugium plates does it hold?" |
| AA-T12 | count < n | "Your kit holds fewer Refugium plates than this file lists. Put every plate above in every kit first: a kit without them cannot find the coins they hold." |
| AA-T13 | count > n | "Your kit holds a Refugium plate this file did not make. A refuge added from another copy of this file, or with the mr command, may already use the keys this one would take. Add the refuge from the copy of this file that made that plate." |
| AA-T14 | count = n | "Matches this file. The new plate takes keys no other refuge has." |
| AA-T15 | Minted, record unsaved | "Plate <digest> is minted but not saved in <file name>. Save before you close: this file must list every plate, or a later refuge may reuse its keys." |
| AA-T16 | save line after the write | "Saved: <file name> now lists <n> Refugium plates." |
| AA-T17 | button, checking | "Checking this file…" |
| AA-T20 | step 6 tick | "Every kit of this Refugium now holds plate <digest>, and each new kit is made." |
| AA-T21 | step 6 head | "Every kit of this Refugium gets this new plate: each kit you already have, and a new kit for each new person. An heir's sealed kit gets it in a second sealed bag beside the first; do not open the first." |
| AA-T30 | step 4, no new seed | "No new seeds: <refuge list> uses only keys this Refugium already has." |
| AA-T40 | step 2 | "People already in this Refugium are fixed: their seeds and roles are on its first plate. Add a person for someone new." |
| AA-T42 | step 3, minted refuge | "Minted on plate <i>: its keys and addresses are fixed." |
| AA-T43 | step 3 gate | "<seed title> is used <k> times in <refuge name>, but this Refugium has <m> of its <key\|keys>. A refuge added after minting uses each existing key at most once: use it fewer times here." |
| AA-T44 | Check/Mint refused | "This file has no key for seat @<j> (<seed title>), so the new plate cannot be made here." |
| AA-T45 | step 4, brought seed letter taken | "<seed title>'s first word gives letter <L>, which this Refugium already uses for seat @<j>. Make this seed by draws, or bring a seed whose letter is free: <free letters>." |
| AA-T50 | wallet, kits not ticked | "<refuge name> is waiting for its plate to reach every kit. Tick it at Backup kits; its addresses then show here." |
| AA-T51 | Restore button | "Add a later plate" |
| AA-T52 | Restore line | "If a kit holds more than one Refugium plate, type each: a refuge added later is on its own plate." |
| AA-T53 | Restore, later plate refuge | "Restore watches and spends <refuge name>. Its new addresses come from the Refugium's own file, once every kit holds its plate." |
| AA-T54 | Restore, unreadable record | "This file lists a later plate this version cannot read. Restore shows the first plate's refuges only." |

`<free letters>`: the letters B to P no chain seat and no other new seed has, ascending, joined by ", ".
`<refuge list>` joins names with ", " and the last two with " and ". `<plate|plates>`:
"plate" when n is 1. `<digest>`: 16 hex. `<i>`: the plate's place in the chain, the base 1.

**`mr` texts.** AA-M1 (stderr, after "mr: "): "`<flag>` needs every addendum of card <d> with
`--card`, then `--no-other-addenda`, which says none is left out: the run counts only the
cards it is given". AA-M2 (help): "Attest that every addendum of the live base card is
given with `--card` (required with `--addendum-to` and `--supersedes`)."

## AA-13 TRACE rows

mr rows (mr-cli `fj1_add.rs` unless named; fixtures N, A and the a2 run of `fj1_common`):

| row | setup | expected |
|---|---|---|
| `aam_mr_addenda_given_needs_attestation` | the a2 run (N, `--card` A) without `--no-other-addenda` | exit 2; stderr line "mr: " + AA-M1 with <flag> `--addendum-to`, <d> N's digest |
| `aam_mr_addenda_given_with_attestation_mints` | the a2 run with `--no-other-addenda` | exit 0; `mr decode` of the new card prints "addendum of set <N set id>: chain slots <x> …" with x = Σ S_k of N and A |
| `aam_mr_no_addenda_still_needs_attestation` | `--addendum-to` N alone, no `--no-other-addenda` | exit 2; AA-M1 |
| `aam_mr_supersedes_with_addenda_needs_attestation` | `--supersedes` N `--card` A `--replace @1`, no `--no-other-addenda` | exit 2; AA-M1 with <flag> `--supersedes` |
| `aam_mr_help_attests_every_addendum` | `mr create --help` | holds AA-M2 |

rw rows (refugium-view `create_addendum.rs` and mr-gui `addendum_round.rs`, new files):

| row | setup | expected |
|---|---|---|
| `aam_button_states` | minted BMO file: kits ticked; a preset file; 0x000F present; a record not yet written; a record kits false; 8 refuges; unrebuildable; while the rebuild check runs | enabled; AA-T01; AA-T09; AA-T15; AA-T03; AA-T04; AA-T02; AA-T17 (each case has that reason alone) |
| `aam_button_reason_order` | preset + 0x000F + 8 refuges | AA-T01 (item 2 before 3 and 6) |
| `aam_seats_preloaded` | base Everyday (Alice, Bob) and Vault; new refuge Alice + new person Carol | Alice keeps her base seat; Carol's seat = highest chain seat + 1; shapes file has one block, `name` line the new name |
| `aam_seat_reuse_refused` | new refuge uses Alice's main seed twice, Alice has one chain seat | step 3 gate AA-T43 with k 2, m 1, "key" |
| `aam_request_fields` | the seats_preloaded case, one earlier addendum | `addendum_to` base strings joined by " "; `card` == [plate 2 joined]; `no_other_addenda`; no root_record, no hot, no room, no horizon; keys only for used seats |
| `aam_root_letters_from_kit_notes` | base kit notes hold the later-cards line with `--root-letters B,D --grown none` | request root_letters [(None,{B,D})], grown [None] |
| `aam_count_gate` | ledger n = 2; typed 1, 2, 3, empty | AA-T12 Mint off; AA-T14 Mint on; AA-T13 Mint off; no line, Mint off |
| `aam_ledger_write` | Mint in addendum mode | one 0x000E record, schema 1, digest = Minted digest, kits_updated false; 0x000F gone; save line AA-T16 |
| `aam_ledger_write_failure` | Mint, the save fails | AA-T15; Add disabled (record unsaved) |
| `aam_kits_tick_gate` | after Mint, AA-T20 unticked then ticked | button AA-T03 then enabled; record kits_updated false then true |
| `aam_handout_gated` | wallet refuge on plate 2, kits false then true | AA-T50, no address call; then address call with kits_updated = plate 2 digest |
| `aam_chain_in_calls` | export, verify, address on a 2-plate chain | export `more` == [plate 2]; address on plate 2: positional plate 2, chain [base] |
| `aam_restore_later_plate` | Restore, typed base + "Later plate 2" | export `more` [plate 2]; plate 2 refuge shows AA-T53; 0x0010 record round-trips |
| `aam_unknown_record_kept` | a 0x000E record with schema 2 | kept byte for byte; button AA-T02 |
| `aam_pending_autosave_discard` | addendum mode change, Done, Discard | 0x000F written; AA-T08; 0x000F removed |

## AA-14 Existing tests that change

**mnemonic-refugium** (each changes only by adding `--no-other-addenda` to a chain run that
gives an addendum, or by AA-M1's new text; the list is §AA-16's scratch run's failures):

- mr-cli current_chain_address::current_chain_create_addendum_line_carries_the_set_peers
- mr-cli fi10_pointer::fi_help_prints_the_thirteen_procedures_word_for_word
- mr-cli fj1_add::fj1_add_at4_text
- mr-cli fj1_add::fj1_add_at5_text
- mr-cli fj1_add::fj1_add_eight_shapes_refused
- mr-cli fj1_add::fj1_add_makes_addendum
- mr-cli fj1_add::fj1_add_no_free_letter_refused
- mr-cli fj1_add::fj1_add_no_other_addenda_with_addendum_refused
- mr-cli fj1_add::fj1_add_parent_is_addendum_then_runs
- mr-cli fj1_add::fj1_add_sibling_exemption
- mr-cli fj1_hot::fj1_hot_at17_new_child_seated_parent
- mr-cli fj1_hot::fj1_hot_at80_seatless_no_free_letter
- mr-cli fj1_hot::fj1_hot_no_free_letter_for_new_parent
- mr-cli fj1_kits::fj1_kit_addendum_check_line_names_parent
- mr-cli fj1_read::fj1_at12_replaced_names_a_card_that_uses_the_seat
- mr-cli fj1_read::fj1_at12_replaced_none_when_no_card_uses_the_seat
- mr-cli fj1_read::fj1_chain_contiguity_gap_refused_then_runs
- mr-cli fj1_read::fj1_chain_contiguity_warned_in_recovery_verbs
- mr-cli fj1_read::fj1_chain_room_is_the_chains
- mr-cli fj1_read::fj1_child_check_chain_checks_first
- mr-cli fj1_read::fj1_child_flag_card
- mr-cli fj1_read::fj1_decode_link_line_addendum
- mr-cli fj1_read::fj1_decode_report_carried_and_swept
- mr-cli fj1_read::fj1_verify_at12_link_line_addendum
- mr-cli fj1_succ::fj1_create_flag_card
- mr-cli fj1_succ::fj1_succ_carry_over_makes_successor
- mr-cli fj1_succ::fj1_succ_contiguity_by_kind
- mr-cli fj1_succ::fj1_succ_overlap_with_new_seats_refused
- mr-cli fj1_succ::fj1_succ_retired_or_addendum_then_runs
- mr-cli fj2_pages::fj2_proc_list_and_help
- mr-cli fj2_pages::fj2_proc_page_adding_a_person
- mr-cli fj2_pages::fj2_proc_page_new_set_command_runs
- mr-cli fj2_room::fj2_at17_text
- mr-cli fj2_root::fj2_at21_no_fresh_letter
- mr-cli fj2_root::fj2_t10_old_root_on_chain_card
- mr-cli fj3_at47::fj3_at47_chain_flags
- mr-cli fj3_at47::fj3_at47_letters_short
- mr-cli fj3_at47::fj3_at47_letters_short_hot_child
- mr-cli fj3_at47::fj3_at47_letters_short_new_parent
- mr-cli fj3_at47::fj3_at47_root_line_conditions
- mr-cli fj3_at47::fj3_at48_chain_cards_order
- mr-cli fj3_los::fj3_retired_seat_warning
- mr-cli fj3_pages::fj3_proc_page_heir_chain
- mr-cli m12_fold_e45::m12_fold_usage_error_closed_list
- mr-cli sw1122b_items::sw1122b_card_addendum_heir_spends_today
- mr-cli sw1122c_items::sw1122c_live_cards_read_before_retired
- mr-cli sw1122c_items::sw1122c_older_retired_card_read
- mr-cli sw1122c_items::sw1122c_retired_addendum_heir_spends_today
- mr-cli w14s1_cli::w14s1_later_card_line_later_card
- mr-cli w14s1_cli::w14s1_page_adding_a_person_step_3

How each changes: its setup's `create --addendum-to` or `--supersedes` runs gain
`--no-other-addenda` where they give an addendum (G1); and, where it pins a text, it takes
the new one: AA-M1 (step 4), S2's and S5's composed commands (the flag printed after the
cards; `fj3_at47_*`, `fj3_at48_chain_cards_order`), S4's page text
(`fj2_proc_page_adding_a_person`, `fj2_proc_list_and_help`,
`fi_help_prints_the_thirteen_procedures_word_for_word`,
`w14s1_page_adding_a_person_step_3`), and the usage closed list without the deleted text
(`m12_fold_usage_error_closed_list`). `fj1_add_no_other_addenda_with_addendum_refused` is
deleted and its TRACE row retired, superseded by `aam_mr_addenda_given_with_attestation_mints`.
No mr-codec or mr-sitting test changes (the `api` examples give `--no-other-addenda`
already).

**refugium-wallet:** none today (no addendum code exists); the walk fold's placeholder test
(the minted overview's greyed button) changes to `aam_button_states` when it lands.

## AA-15 Journey-walk script (Brian, 5 steps)

Setup: walk.dat, a Build my own Refugium with Everyday (Alice) and Vault (Alice, Bob),
minted on signet, its kits ticked; closed and reopened.

1. Open walk.dat. Expect the overview: Everyday, Vault, and "Add a refuge (addendum)"
   enabled. Ask: is the label clear (MD-7)? Is anything missing on this screen?
2. Press it. Expect AA-T06, step 1: name "Baby", start from Build my own. Step 2: AA-T40,
   add person "Baby", role Heir. Ask: is "fixed" clear for the existing people?
3. Step 3: add a Primary heir path, Baby after Alice's wait; Everyday and Vault locked with
   AA-T42. Then try Alice twice in one path: AA-T43. Ask: right refusal, right words?
4. Step 4: Baby's seed (sitting). Step 5: AA-T10 lists 1 plate; type 2: AA-T13; type 1:
   AA-T14, Mint. Ask MD-2 (is the count worth it?) and MD-3 (the residual).
5. Step 6: AA-T21, the kits, tick AA-T20; Done. Expect the overview with "Baby · added
   later, on plate 2" and the button enabled again. Ask MD-4 (sealed bag) and MD-1
   (presets).

## AA-16 What was run

- Scratch run of G1 on mnemonic-refugium d19c61c09 in a worktree (step 4 requires the flag on
  every chain run; the two composed heads print it always; AA-M1, S4's page text and AA-M2's
  help in place): `cargo nextest run --locked --workspace --no-fail-fast`, captured once:
  5257 run, 5207 passed, 50 failed, 35 skipped. The 50 are §AA-14's mr list. (A first run
  without the page and help changes failed 46, a subset.)
- `scripts/addendum-spec-gate.sh` (§AA-17).

## AA-17 What the gate checks and does not

`scripts/addendum-spec-gate.sh` checks: every `(at <repo>:<path>@<commit>:L<n>[-L<m>]
"<anchor>")` cite (repos rw, mr, coord, tk) against `git show`; every test name in §AA-14's
mr list exists as `fn <name>(` in mnemonic-refugium's `crates/*/tests`; every AA-T id used in
§AA-2 to §AA-15 is defined in §AA-12 and every defined id is used. It does not check: that
a build follows the spec, the new rows (not yet written), layout, the PROVISIONAL wording,
or the must-decides.
