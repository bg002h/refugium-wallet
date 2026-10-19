r4-create: 0C/1I/3M/0N

# UI spec draft 23, review r4, slice create (§4.1.1, §8.3, §8.4, MD23-1..5, MD23-18)

Reviewer: Opus, medium per the brief (the session cannot read its own effort
label; Brian, please check it was not low). Branch `spec/ui-create-restore` at
62bc3ae (fold d1e7457). mr at 94757414 (`origin/master` is now 030b2747; `git
diff 94757414 030b2747 -- crates design/SPEC_mr_codec_api.md` is empty, so the
pin still holds). `mr` built from `git archive 94757414` with
`CARGO_TARGET_DIR=/scratch/code/shibboleth/review-ui23-r4-create-target`
(source copy and target removed afterwards). Signet test wallets only. No seed
went on any command line: the extra seat records were derived by a stdlib
BIP-32 script from the public word-x24 test seeds, checked byte-for-byte
against the API spec's REC0 (bacon @0) and REC1 (zebra @1) first.

## Machine checks run

- `CreateArgs` at 94757414: 71 top-level `pub` fields; each is named in
  backticks in §8.3 (`keys` as `keys.keys`). `KeyArgs`'s second field
  `keys_file` is named nowhere, and its default is the only sensible value.
- §8.3's example mints again: exit 0, set id `c28a084c0fcb06a1`, digest
  `7cd98b1f15bf0b1b`, the card string as printed.
- Create-input table (GUI-settable fields only: `template_preset`, `preset`,
  `role`, `seat_map`, `heir_card`, `no_other_cards_on_these_paths`, `keys.keys`,
  `height`, `time`, plus the four consents). Every preset x {`none`,
  `classic`}: 10 of 12 mint (exit 0). `3of5-2heirs` and `3of5-2heirs-tr` with
  `classic` refuse with "mr: slot 1: the order of paths changes … override:
  --reorder-slot", and with `--reorder-slot` they mint. So no required input is
  missing. The consent `same_seed` flow (seat map `B,B,G,P`, bacon at @0 and @1)
  refuses "… pass `--same-seed` to accept", then mints with it.
- Step 3's path-line call (`keys.keys` empty): code 1 with
  `create.rs:1330`'s line for owner-heir with `none` and `classic`, and also
  for `3of5-2heirs`/`-tr` with `classic`. The key check comes before the
  reorder refusal, so the paths show before any consent is needed. Same-seed
  also comes after the key check.
- Key forms at a signet seat path: `[…]Vpub`, `[…]vpub` and `[…]Zpub` give
  `plates.rs:773`'s checksum text, as the fold says. Bare SLIP-132 keys and a
  bare `tpub` give "this value is an xpub without its `[fingerprint/path]`
  origin". A mainnet-version `[…]xpub` mints, with the same key bytes. The fold's
  pre-check catches every SLIP-132 case it lists.
- Step 5's slice: in every minted stdout, the first line beginning `kit `
  comes before `closing checklist:`. The `kit mk1 plate for seat @j:` lines
  hold `mk encode`. Each `seat N: letter X typed, not checked against a seed`
  line is on stdout and begins `seat `.
- The cite check at 62bc3ae: `rpc misses: 0`, no mr misses. Spot re-reads at
  94757414: `plates.rs:773`, `:529-530`, `seating.rs:5909`, `create.rs:1567`,
  and the §8.4 flag rows (`--seat-lines`, `--digest`, `--bundle-card`,
  `--sibling-keys`, `--check-all-epochs`, `--open-slot`, `--min-lead`,
  `--accept-12-word`) each present. `par::STACK_BYTES`, `ScriptedIo::new`,
  `terminal_out`, `Outcome::{code, stdout, stderr}` are in the stub as §4.1.1
  uses them.
- No RNG, salt or nonce in the slice. No request field carries a seed.

## r3 C/I check

- r3 create I-1 (SLIP-132 key): fixed as the record says. §8.3 "A key in
  another wallet's form" has the reviewer's text plus "(Mint waits)", the
  citations resolve, and there is a journey row.
- r3 create I-2 (Minted `--seeds`): fixed as the record says. The §4.1.1
  override paragraph and "(except on create's Minted state, below)" are in
  place, with a journey row.

## Re-grade of deferred minors whose text the fold changed

- r2 create N-1 (step 3's `--keys` legend names Restore's field): now **M**,
  not C/I. The fold overrode Restore's `--keys` legend to "the field Plates."
  (§12.1, L3327). So §4.1.1's general line, "`--keys` is the field Plates and
  key records.", is now shown only on create, and no create screen has a field
  of that name (step 3's per-seat key field is unnamed). The advice points
  nowhere, but mr refuses (it fails closed) and no printed command fails. See
  M-1.
- r1/r2/r3 create M items: the fold did not change their text. None
  re-graded.

## Important

### I-1 [pre-existing] A step 1 or 2 change leaves step 3's typed records in place, undecided; a stale record mints into another holder's seat

Location: §8.3 "The path for each seat" ("When step 3 opens, and again after
any change to steps 1 or 2, Refugium calls `api::create` with `keys.keys`
empty …") and "Gating this round" ("Any change after Minted returns the
wizard to step 4 and clears the card …"). Neither says what happens to step
3's key fields after a change to step 1 or step 2. §8.2's answer (the
`plates_to_destroy` call names "which seeds need a new export") is not this
round's: it is not an API call (§4.1.1 table).

Why it matters: every seat's path is `m/270028'/1'/<j>'` by seat index,
whatever the preset or seat map. So a record left in field @j is still "at
this seat's path" for the new setup, and mr cannot tell it belongs to another
seed.

Scenario (run): the holder sets up `2of3-heir`, with seat map `B,F,G,P`, and
pastes four records, flag's at @1 (`m/270028'/1'/1'`). They switch step 1 to
`owner-heir` and step 2 to `B,P`. A Sonnet build that keeps fields by seat
index (the natural way to keep user input) sends `@0=<bacon/0'>`,
`@1=<flag/1'>`. mr exits 0: set id `dc09b6c44203eaa8`, digest
`560ac6bda4190c24`, and its only signal is the usual "seat 1: letter P typed,
not checked against a seed …". The card's heir seat is the creator's flag key.
The heir's seed cannot sign the heir path, and the creator controls both paths.

This is a wrong card from a plausible action (trying another preset). It is
caught only if the heir later runs the offline seed check. The tool mints, so
it does not fail closed, and the likelihood test does not lower it. A cell an
implementer must decide.

Fix text (add to §8.3 "Gating this round", after "step 5 opens when step 4 is
Minted."):

"**Key fields after a change.** A change to step 1 (preset or slot table)
clears every key field of step 3. A change to step 2 that changes a seat's
letter clears that seat's key field. A change to step 2 that adds or removes
a participant clears every key field. Any other step 2 change (a name, an
heir's card mode, the sibling answer) keeps them. Each cleared field shows
"Cleared: the setup changed. Paste this seat's key record again, exported at
the path shown." Mint then waits, as for any seat without a record."

And a journey row:

"| 3 | changes the preset or a seat's letter after pasting records | default | the affected key fields clear with the text above; mr cannot tell a stale record at the same path |"

## Minor

- M-1 [fold] (re-graded r2 N-1): on create, the `--keys` legend line names a
  field "Plates and key records" that no screen now has. Give create its own
  line, for example "`--keys` is the key field of each seat in step 3." It
  fails closed.
- M-2 [fold] The Minted `--seeds` legend sends each holder to run mr's printed
  `mr verify … --seeds "THEIR_OWN_SEED"`. At 94757414 `--seeds` is argv-only,
  against Brian's ruling that seeds come from a file, never the command line.
  This is secret handling, so never C/I. It waits on the follow-up
  `mr-create-seeds-from-file`.
- M-3 [fold] The SLIP-132 pre-check reads "the text after an optional `[…]`
  origin". It does not say whether surrounding whitespace or a leading `@<j>=`
  (r3 M-2) is stripped first, so a paste like `@0=[…]Vpub…` or ` [ …]Vpub…`
  can reach mr's checksum text. It fails closed and needs two unusual
  conditions.

## Design concern (ungraded)

This round, nothing on create's screens ties "must pass before the first
deposit" to Restore's Receive, which hands out addresses for a set whose
holders have not yet run their seed checks.
