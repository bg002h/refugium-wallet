r1-create: 0C/2I/5M/1N

# UI spec draft 23, review r1, slice create (§4.1.1, §8.3, §8.4, MD23-1..5)

Reviewer: Opus, medium. Branch `spec/ui-create-restore` at 31cda34; mr at
origin/master 94757414 (`mr` built from that tree's crates,
`mr 0.1.0-dev`, own CARGO_TARGET_DIR, removed afterwards).

## Machine checks run

- `CreateRequest` field partition: `CreateArgs` at 94757414 has 71 `pub`
  fields. §8.3's step table + "Fields left at their default" + the four
  consents name all 71 (`keys` as `keys.keys`); no name outside the struct;
  `slots` appears in both the step-1 row ("not offered") and the default
  list, consistently.
- The §8.3 example reproduces: `mr --network signet create --template-preset
  owner-heir --preset none --height 324700 --time 1790985704 --keys REC0 REC1
  --role creator=creator:B --role heir1=heir:P --seat-map B,P
  --no-other-cards-on-these-paths` exits 0 with set id `c28a084c0fcb06a1`,
  digest `7cd98b1f15bf0b1b` and the card string §8.3 prints. stderr is one
  `warning: slot 0 ends at epoch 7,610 …` line.
- Step 5's slice: in that run's stdout the first `kit ` line is line 60, and
  `closing checklist:` is line 157, followed only by `  - ` lines to the end
  (168). The `kit mk1 plate for seat @j: \`mk encode …\`` lines are inside
  the slice, as §8.3 says.
- Journey table rows at step 3, run: a swapped record is refused (code 1,
  "record 1 is at m/270028'/1'/1', not at this seat's path …"), a record
  at the wrong child is refused ("export the key at m/270028'/1'/1'"), an
  unbound record is refused ("create takes every key as `@j=KEY` …").
- The no-key refusal begins exactly as §8.3 quotes (`create.rs:1330`).
- Every §8.4 and §8.3 line cite resolves to the text named at 94757414
  (create.rs 458-489, 1663, 1669, 188-190, 1330, 5017; current.rs 536-538;
  seedrun.rs:22; kits.rs 225, 3598, 3806, 4519/4521/4524, 4548; guard.rs:1068;
  kitrun.rs:441; plates.rs:1073; common.rs:954; seat.rs:77-80; export.rs:1181).
- Every flag in §8.4's flag row exists in a `CreateArgs`/`VerifyArgs`/
  `GuardArgs` field at 94757414.
- `parse_role` (`kits.rs:225`) accepts `creator`, `heir`, `cosigner`,
  `helper`; tokens `creator`, `cosigner1`, `heir1`, `helper1` pass its name
  rule (no whitespace, `,`, `:`, `#`, `=`).
- No RNG, salt or nonce anywhere in the slice's text; no request field
  carries a seed; `ScriptedIo::new("")` and `STACK_BYTES` match API spec
  §2.5 and §3.3.

## Important

### I-1 [pre-existing] Manual mode cannot be filled as written, and its seat map can bind letters to the wrong seats

Location: §8.3 step table row 1 and row 2, and "Fields left at their
default".

Step 1 offers Manual (`template` = the typed template), but:

1. `preset` is set only for Guided (`"none"`) and Advanced ("the Advanced
   choice"). Manual is undecided. mr has no default: with neither
   `--preset` nor `--slots`, run at 94757414 it refuses "create needs a
   slot table: --slots FILE (…) or --preset none|classic; there is no
   default (§5b)".
2. `delta_blocks`, `delta_seconds`, `anchor_height`, `anchor_time` are
   listed as left at default. A typed template with a height `after()`
   (every heir template) is refused: run
   `create 'wsh(or_d(pk(@1),and_v(v:pkh(@0),after(1260000))))' --preset none …`
   gives "a height after() needs its delta, and the header carries none:
   give `--delta-blocks N`". (Presets carry Δ; typed templates do not.) So
   Manual can mint no template with a timelock, and the holder has no field
   that fixes it.
3. `seat_map` is "the seats' letters in seat order", while `keys` is in
   "the template's typed numbering". mr's `--seat-map` is "one letter per
   **stored** seat" (`create.rs:754-757`), and for a Manual template whose
   placeholders are not in first-appearance order the two differ (mr prints
   "numbering: stored @0 = typed @1, stored @1 = typed @0"; the seat path
   follows the stored index: "typed @0 at m/270028'/1'/1', typed @1 at
   m/270028'/1'/0'"). An implementer who writes the letters in typed order
   binds each letter to another seat. In the 2-seat case mr happens to
   refuse (the heir-spends-today rule), but between two quorum seats
   nothing checks letters against seeds this round ("seat map unverified"),
   so mr mints a card whose seat map and kits are wrong: a wrong card and a
   wrong seat binding, with no closing sitting this round to catch it.
   For all six presets stored = typed (checked: each prints its stored
   template identical to its typed one), so Guided and Advanced are safe.

Fix text (replace the step-1 cell and add one rule under the table):
"`preset` = `\"none\"` (Guided and Manual) or the Advanced choice. **Manual
this round** takes a template only if (a) its `@j` placeholders first appear
in the order `@0`, `@1`, `@2`, … (else the field refuses: \"Number the keys
@0, @1, @2 … in the order they first appear in the template.\"), and (b) it
has no `after()` or `older()` (else: \"This version mints a typed template
only without a timelock; use a preset for an heir.\"). `seat_map` lists the
letters of `@0`, `@1`, … in that order, which for every preset and every
admitted Manual template is mr's stored order." (Or: remove Manual from
this round, and say so in step 1.)

### I-2 [pre-existing] Step 3 never tells the holder the path to export each seat's key at

Location: §8.3 step table row 3 ("typed or pasted from its holder's export
at the seat's path") and "Gating this round".

Journey: at step 3 the holder has a seed on their own signer and nothing
else. To bring a `[fingerprint/path]xpub` record they must export at the
seat's path (on signet `m/270028'/1'/<stored i>'`). Nothing in §8.3 says
where the screen shows that path, and no API call computes it this round
except `api::create` itself, whose code-1 line names each path ("… each the
xpub its seat's signer exports at the seat's path: typed @0 at
m/270028'/1'/0', typed @1 at m/270028'/1'/1'; `mr` never generates a
seed"). But the gating disables Mint until every seat has a key record, so
that line is never shown, and §8.3's own code-1 example ("with no key for a
seat …") cannot occur. A Sonnet implementer must either invent the path
(re-implementing mr1's layout, against §4.1) or leave the holder with no
instruction. Likewise MD23-1's "or `mr` on the offline computer" names no
command. Fails closed (no record, no card), but every holder hits it, so the
likelihood test does not lower it.

Fix text (add to step 3's row and to "Gating this round"): "When step 3
opens, and again after any change to steps 1 or 2, Refugium calls
`api::create` with `keys.keys` empty (the node Synced). The expected result
is code 1 with the line beginning `mr: create needs a key for every seat:`;
step 3 shows that line under the heading \"Export each seat's key at this
path\" (verbatim, with the `--keys` legend line), and shows no Mint error
for it. Any other result is shown as step 4's code 1 or 2. Step 3 names no
`mr` command for making a record." (and delete "or `mr` on the offline
computer" from MD23-1's cost text, or name the command and its stdin-from-file
form per the 2026-10-19 entropy ruling).

## Minor

- M-1 [pre-existing] §8.4's "unchanged" means "byte-identical to the one the GUI's fixtures hold", but `fixtures/wizard.rs` holds no preset templates (only names and descriptions), no `TWELVE_WORD_RULE` (it holds `error.rs:1098`'s refusal with `--accept-12-word E`, a letter, where mr's value is a number N), no kit consent lines and no "checked to epoch" text; those rows are "cited", not "unchanged". None is used by this round's screens except through the panel.
- M-2 [pre-existing] §8.3 "In Guided, a refusal naming one of them": the detection rule is not fixed; say "the `mr: ` line contains `--same-seed`, `--reorder-slot`, `--lockup-slot` or `--lockup-no-window`" (mr names the flags this way, `guard.rs:206-208`).
- M-3 [pre-existing] The sibling form's input for `sibling_keys` (one value per plate or record; a chunked plate's strings joined by one space; `@j=` or not) is not fixed on the step-2 screen; only the request mapping is.
- M-4 [pre-existing] Mint waits for "Synced", which includes states 8 (wallets disabled) and 9 (pruned); create needs only the tip, so a pruned or wallet-less node blocks minting for no reason. Fails closed.
- M-5 [fold] 31cda34's entropy ruling ("from a FILE … stdin redirected") is in the Must-decide header only; §8.3 and MD23-1 (a) still say "from words or dice they type" on the signer, so a reader cannot tell whether a signer's own dice entry is still the route.

## Nit

- N-1 [pre-existing] §8.3's example omits the template preset; it reproduces only with `--template-preset owner-heir` (and "minted with preset `none`" reads as the template preset). Name `owner-heir`.

## Design concern (ungraded)

None. (Checked: re-minting the example at another tip, 330000 / 1794000000, gives the same set id and digest, so MD23-5's "type the inputs again" re-mints the same card.)
