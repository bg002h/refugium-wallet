r3-create: 0C/2I/3M/1N

# UI spec draft 23, review r3, slice create (§4.1.1, §8.3, §8.4, MD23-1..5, MD23-18)

Reviewer: Opus, medium per the brief (the session cannot read its own effort
label; Brian, please check it was not low). Branch `spec/ui-create-restore` at
ccd49ff (fold 2e09651). mr at origin/master 94757414, `mr` built from `git
archive` of that tree with `CARGO_TARGET_DIR=/scratch/code/shibboleth/review-ui23-r3-create-target`
(source copy and target removed afterwards). Signet test records only (API spec
§8.2/§11 REC0 bacon, REC1 zebra); no seed was put on any command line; the one
mk1 plate used was made with `mk encode` from REC0's public values.

## Machine checks run

- `CreateArgs` at 94757414: 71 `pub` fields; every one is named in backticks in
  §8.3 (script over the extracted section: 0 missing).
- §8.3's example mints again: exit 0, set id `c28a084c0fcb06a1`, digest
  `7cd98b1f15bf0b1b`, the card string as printed. The card is tip-independent:
  the same inputs at tips 324,701 and 330,000 give the same set id and digest
  (only the tip lines of the kit notes change), so "Mint twice gives the same card"
  holds even though each press reads a new tip.
- The fold's citations resolve: `seedrun.rs:241` (heading), `:244` (two-space
  indent), `seeds.rs:1426` (`block_table`), `seating.rs:5909` (the "typed, not
  checked against a seed" line). The example's stdout holds `seat 0: letter B
  typed, not checked …` and `seat 1: letter P typed, …`, each beginning `seat `.
  The source loop (`seating.rs` ~5869-5935) prints one such line per seat except
  a seed-filled, `skip_seat`, `by_record` or `chain_kept` seat, none reachable this
  round, so "the amber block is always there" holds.
- §8.4 rows re-read at 94757414: `create.rs` 188-190, 1330, 1567, 1663, 1669,
  5017; `seedrun.rs:22`; `kits.rs` 225, 3598, 3806, 4519/4521/4524, 4548;
  `guard.rs:1068`; `kitrun.rs:441`; `plates.rs:1073`; `common.rs:954`: each holds
  the text named. `PRESET_PRIVACY`, the heir-1 note, the six descriptions and the
  to-deadline wording match `crates/refugium-view/src/fixtures/wizard.rs`.
- Every preset (`wsh` and `-tr`) prints its stored template identical to the
  typed one (so `seat_map` order = typed order holds).
- `parse_role` (`kits.rs:225`): `creator`/`heir`/`cosigner`/`helper`, a helper
  takes no letters, names may not hold whitespace `,` `:` `#` `=`: matches §8.3's
  grammar and tokens. `heir_card` value_name `name=sealed|executor:helper|open`
  matches. `sibling` (`SiblingCard`) returns its value unchanged, so raw text is
  what the field holds.
- Step-3 key field forms, run (owner-heir, none, REC1 at @1): an mk1 plate as
  `mk encode` prints it, in one `@0=` value with a newline, a space, CRLF or a
  trailing newline between its strings: all mint the same card. A record with
  `'` or `h`, or a trailing space: same card. An unbound record: code 1 ("create
  takes every key as `@j=KEY`"). `@0=@0=[…]`: code 1 "neither an mk1 plate nor a
  `[fingerprint/path]xpub` record". Records at another seat's path, or the
  mainnet path: code 1 with `create.rs:1567`'s text.
- Two different seeds typed with the same letter: code 1 "seat @0 and seat @1 are
  two different seeds with letter B: make a new seed for one of them with a free
  letter …". mr's `L#<fp>` shared-letter form is refused in `--seat-map`, so the
  GUI's A-P-only field loses nothing.
- No RNG, salt or nonce in the slice; no request field carries a seed.

## r2 C/I check

- r2 create I-1 (seed letter): fixed as the fold record says: "The seed's letter"
  paragraph (field, refusal text, fixture table, hint, amber repeat on Minted) and
  the journey row are in §8.3.

## Re-grade of deferred minors whose text the fold changed

The fold 2e09651 changed, in this slice, only by adding the "The seed's letter"
paragraph and one journey row. No `ui-spec-d23-r1-deferred-minors` or
`ui-spec-d23-r2-deferred-minors` create item's text was changed; none re-graded.

## Important

### I-1 [pre-existing] Step 3 sends a SLIP-132 key (`Vpub…`) to mr, whose refusal tells the holder to copy it again: a loop with no way out

Location: §8.3 step table row 3 ("typed or pasted from its holder's export"),
journey table (no row).

Journey: the holder exports the seat's key from Sparrow or Electrum on signet for
a P2WSH multisig wallet, which by default shows the key as `Vpub…` (Coldcard's
multisig export also uses `Vpub`). They paste `[9a6a2580/270028h/1h/0h]Vpub5j4W…`.
Run at 94757414 (REC0's key re-encoded with version `02575483`):

`mr: `--keys` value 1: key 1: not a `[fingerprint/path]xpub` record: the xpub does not read as an xpub (a character is mistyped, so its checksum fails): copy it again from the signer`

The checksum is valid; the version bytes are not a tpub/xpub. Following the advice
literally gives the same key and the same refusal. mr itself knows these prefixes
(`plates.rs:529-530`, for a bare xpub only). §8.3 decides nothing for this input, so
the holder cannot mint and is told the wrong reason. A wallet's default export is a
typical holder's choice, so the likelihood test does not lower it.

Fix text (add after the step table's row 3, and a journey row):

"**A key in another wallet's form.** Before any call, step 3 checks each key
field: when the text after an optional `[…]` origin begins `Vpub`, `Upub`,
`vpub`, `upub`, `Zpub`, `Ypub`, `zpub` or `ypub`, the field is refused with
"This key is in a wallet-specific form (<the four letters>…). Export it from your
signer as a plain tpub key record, `[fingerprint/path]tpub…`, at this seat's path."
and no call is made. (mr's own text for it names a checksum; follow-up for
mnemonic-refugium: `mr-slip132-key-text`.)"

Journey row: "| 3 | pastes a `Vpub`/`zpub`-form key | refusal | the text above |"

### I-2 [pre-existing] On Minted, the `--seeds` legend and §4.1.1's "command mr prints in full" sentence tell the holder the kit notes' seed checks are done or not theirs to do

Location: §4.1.1 "Where mr names a flag" (the `--seeds` legend line and the
sentence "A command mr prints in full (for example `mr verify MR1_CARD …`) is shown
as printed: it is the command-line form of the check this screen runs."), as
applied to §8.3 step 4's Minted panel.

Scenario: every Minted panel this round holds `--seeds` (each `seat N: letter X
typed, not checked against a seed …: the holder of that seed must run `mr verify
MR1_CARD --network signet --seeds "THEIR_SEED" …` … before the first deposit`, and
the closing checklist's "this set is unrecoverable until … `mr verify … --seeds
"SEEDS_YOU_HOLD" …` passes"). So under the panel the holder reads "`--seeds`:
Refugium never takes a seed on this computer (D13); give the seat's mk1 plate or
key record instead.", and §4.1.1 says each printed `mr verify` "is the command-line
form of the check this screen runs". On Minted, neither is true: these are checks
each holder must run with `mr` and their own seed, which Refugium did not run and
cannot run this round (steps 6 and 7 disabled). Read literally, the holder either
believes the check was done or swaps the seed for a plate, which checks nothing
about the seed. The seed check is what catches a record exported from the wrong
seed or with a mistyped passphrase before the first deposit; Restore then accepts
the card ("passed, but", MD23-10). The result is funds sent to a set one of whose
seat keys its holder's seed may not make, with the screen's own text having
waived the one check that would have said so. That is a wrong outcome reached by
following printed advice, so the likelihood test does not lower it.

Fix text (§4.1.1, after the legend list):

"On create's Minted state (§8.3 step 4) the legend line for `--seeds` reads
instead: "`--seeds` (in the kit notes): a check each holder runs with `mr` and
their own seed on their own offline computer. Refugium does not run it and cannot
(D13). It must pass before the first deposit." There, and only there, the commands
mr prints are checks the holders run themselves, not the check this screen ran."

## Minor

- M-1 [pre-existing] A record whose fingerprint is `00000000` is refused at mint
  with "…; give its seed, or pass `--accept-typed-letter @0`" (run); neither is
  possible in Refugium and §8.3 gives no text or legend line. Fails closed.
- M-2 [pre-existing] A key pasted with its own `@j=` (the kit notes print records
  as `"@1=[5d388376/270028'/1'/1']XPUB"`) becomes `@1=@1=[…]`, refused as "neither an
  mk1 plate nor a `[fingerprint/path]xpub` record". Say: a leading `@<j>=` equal to
  the field's seat is dropped; any other is refused with a named text.
- M-3 [pre-existing] Step 3/4 refusals name `--network main` ("rerun with
  `--network main`") and "If a seat's key is in doubt" in `mr --help`; §4.1.1's
  legend has no line for either (same class as r2 create M-3).

## Nit

- N-1 [fold] "The seed's letter" shows mr's table "as a fixture", while the GUI
  links `mr_codec::seeds::block_table()` (§4.1: never re-implement); say call it,
  or pin the fixture to it by a test.

## Design concern (ungraded)

With every seed made by its holder, letters are drawn at random: for the 7-seat
`3of5-2heirs` with 7 distinct seeds, two share a letter about 79% of the time (1 - 16!/(9!·16^7) = 0.785), and
mr's remedy is a remake; the round has no step that tells holders this before they
make their seeds.
