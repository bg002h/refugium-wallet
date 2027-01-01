# SPEC W-14 Stage 2 S5: seeds and letters (Create step 4, Build my own)

**Erratum, 2027-01-01.** S5-3 identifies a seed by person, role and number within the role. A person can hold several seeds on a path. Their titles show their number, and a later path reuses the first seeds in order. See the coordinator’s `design/SPEC_several_keys_per_person_v0_1.md`.

Status: signed off after review r3 (fold 07bec64). Branch `spec/w14s2-s5`, base origin/main
b2f44ff. Points the walk notes left open were STOPs (§S5-14); the STOPs architect
(coordinator `agent-reports/s5-architect-stops.md`) closed them. The S5 architect's four answers
(coordinator `agent-reports/s5-architect.md`, Q-A to Q-D) are folded in and bind; two
of them change walk rulings (Q11's warning becomes a refusal; U5 leaves S5), and the
errata (§S5-11) say so.

## S5-0 Form, scope and sources

**Form: a delta file**, as S4's (at design/SPEC_w14s2_s4_create.md:10 "this change adds a second Create entry"). It changes S4-7 (step 4's page) and one
row of S4-8 (a path's fragment), and adds what S4-7 left to S5. The gate is
`scripts/s5-spec-gate.sh` (§S5-15).

**What this delta does.** Step 4 of the Build my own entry, "Seeds and keys", becomes the
place where each seed is made. It assumes no seed exists yet (walk Q2), explains what a
letter is and when key order matters (Q3b), gives each seed its letter and its 128-word
block (W17, U6), prints the exact commands that make the seed and export each seat's key
record, with seed words kept in files (s5-direction pt 3), and takes each seat's public
key record as today. The GUI machine is the offline computer (Q12). One seed per role
(Q14). A seed is independent unless step 4 grows it from root 1 (W2) (E-W2-4; architect Q-A). A
sole-path, lock-free multisig refuge of 2 to 15 keys is minted sorted (Brian's ruling,
architect Q-B).

**What it does not do.** It does not change the preset entry (multi-role rows: design/SPEC_preset_multi_role.md): presets are frozen (W71,
walk Q15), and its steps 2 and 3 keep today's letter ticks and first-word checks. It adds
no seed generation (W3): Refugium makes no random value and takes no seed words
(s5-direction pt 5). It asks no copy question (walk Q8a). It does not repeat S4's
creator-cannot-spend warning (walk Q15). It builds no Sitting screens (W-14 stage 4) and
no draw-entry helper (U6). Secret hardening (seed files on this computer, the terminal's
history) is a later item and is not S5 text (Q12); FOLLOWUPS carries it (§S5-13).

**Sources (binding).**
- The walk rulings: coordinator `agent-reports/s5-walk-notes.md` (Q1 to Q15 and the
  rulings after the fact-check), cited here as "walk Qn".
- Brian's 2026-11-07 direction: coordinator `memory/s5-direction-2026-11-07.md`
  (points 1 to 7), and the standing rule `memory/offline-secret-conflicts-warn-proceed.md`.
- Staging S5 and the rulings U2, U3, U5, U6, U7: `design/W14S2_STAGING.md` on
  origin/design/w14s2-staging. W items: coordinator `handoffs/w14s2-gui-walk.md`.
- The sort fact-check: coordinator `agent-reports/s5-sortedmulti-factcheck.md`.
- mr facts: mnemonic-refugium origin/master e329ab29.

**Pins.** (Superseded by the re-baselined pin below.) The gate ran the installed `mr 0.1.0-alpha.1 (93643997)`, an ancestor of
mr master e329ab29 with no change to `create`, `child` or `root` between them, and
`mnemonic 0.106.0`, the least version §S5-6's lead text names (the toolkit installer's
pin, mnemonic-toolkit-v0.106.0; no older version is run). rw pins mr-codec by rev in
`Cargo.lock`; this delta needs no mr change.

**Re-baselined pin (2026-11-23).** The `mr-row` outputs below were re-run on the installed `mr 0.1.0-alpha.2 (34300ff2)` (errata E88 block waits, E92 `--seeds -`); `scripts/spec-gates.sh` refuses to run on any other `mr`. It also refuses a `mnemonic` below 0.106.0, the version S5-C00 checks with `out>=`.

**The example.** Signet test wallets only (memory walks-supply-test-seeds). S4's people
(at design/SPEC_w14s2_s4_create.md:52 "| Person | Role | Main seed | Letter |"):
Alice Creator (bacon, B), Alice's emergency key (flag, F), Bob Heir (gas, G), Carol Heir
(zebra, P), Dave Co-signer (slice, M). A made-at-step-4 seed in the command rows is
"bacon" × 23 plus the final word the command prints.

## S5-1 Step 4's page, in order (walk Q1)

Step 4 keeps its title "Seeds and keys" and its rail place. Its page shows these parts in
this order, each a section with a heading (field label role):
1. **"Letters and key order"**: the explanation (§S5-2).
2. **"Your seeds"**: one block per seed (§S5-3, §S5-4, §S5-5).
3. **"Make each seed"**: per seed, the commands that make it (§S5-6).
4. **"Each seat's key"**: the signer line once, then today's seat blocks, with the
   record command added to each (§S5-7).

The text under step 4's title (body role), drafted: "Here you make every seed this card
needs, on this computer, and bring each seat's public key back to this page. Refugium
shows the commands; it never sees a seed's words."

Step 4 has no gate of its own (today's rule, at design/SPEC_w14s2_s4_create.md:124 "Step 4 has no gate of its own"). Mint at step 5 waits for every key field, as today.

## S5-2 The explanation (Q3b; s5-direction pt 6)

Shown always, not behind a disclosure (STOP-5, closed). Body role. Three paragraphs,
then one line per refuge, then a closing paragraph.

1. "Each seed has a letter, A to P. The letter is the block of 128 words in the English
   word list that the seed's first word falls in: B is the block from avoid to cable.
   You make each seed below so that its first word falls in its letter's block. The
   letter is engraved next to the seed's plate, so people can tell the plates apart."
2. "Each refuge's script lists its keys in a fixed order: @0, @1, @2 and so on, one
   place for each seat. The card records which seed fills each place (its seat map), so
   no one has to remember the order. Keep the card: rebuilding a refuge needs the card
   as well as the seeds."
3. "Whether the order changes a refuge's addresses depends on the refuge:"

Then, per refuge in plane order, one line (body role), by the refuge's shape:

| Refuge shape | Line |
|---|---|
| one seat in total | "<refuge name>: one key, so there is no key order." |
| sorted (§S5-8) | "<refuge name>: its keys are sorted, so their order does not change its addresses. Rebuilding it still needs every one of its keys and the card." |
| any other | "<refuge name>: key order matters. Swapping the seeds of two of its seats would give other addresses. Its order: <@i> <seat name>, <@i> <seat name>, …" |

The order list names each seat the refuge uses, ascending by `@i`, as "@<i> <seat name>"
(S4-7's seat names), joined by ", ". A refuge with no path has no line. This part
changes whenever the plane changes, as the template does.

After the lines, one more paragraph (body role):

4. W2-P-02 (design/SPEC_w2_mr_gui_sitting.md §W2-17; E-W2-4, in place of the architect's Q-A
   sentence "In this version every seed is made on its own. Growing an heir's seed from yours,
   as a second backup, comes in a later version."): "A seed can be drawn in the sitting from
   dice, coins or pills, brought by its holder, or grown from root 1, the Creator's root: root
   1's plate and passphrase can make every seed grown from it again, as a second backup of an
   heir's seed."

Fact behind the rows (walk Q7, fact-check Q4): the minted template keeps `multi`/`thresh`
order everywhere except the sorted shape, so the line for every other shape is true; mr
sorts only `sortedmulti` keys (row S5-M01 against S5-M02).

## S5-3 The seeds: one per role (walk Q14, architect Q-C)

Ruling: "one seed per ROLE. A person with two roles gets two seeds, two plates, one in
each role's kit (one kit = one seed)." mr already works this way: a letter is in one role
only, and mr makes one kit per (name, role) (architect Q-C; row S5-M04). This replaces
S4-7's "The derived seeds" and S4-3's "A person keeps one seed whatever their roles"
(erratum S5-E4).

**Which seed fills a seat.** Each seat on a path takes, by the path's type:

| Path type | The seat's seed |
|---|---|
| Emergency key | the Creator's emergency key (unchanged) |
| Primary heir, Secondary heir | the person's Heir seed |
| Multisig, Decaying multisig | the Creator's seed for the Creator; for anyone else, their Co-signer seed when Co-signer is one of their roles, otherwise their Heir seed |

So a person has a Co-signer seed when a Multisig or Decaying multisig path holds them and
Co-signer is one of their roles, and an Heir seed when a Primary or Secondary heir path
holds them, or a Multisig or Decaying multisig path holds them and Co-signer is not one
of their roles. The Creator has their seed (on any path but an Emergency key path) and
their emergency key, as today. An Executor holds no seed (unchanged). A person is on a
path at most once (one tick each in the picker), so no path holds two seeds of one person.

**Order.** For each person in step 2's row order: the Creator's seed, or the person's
Co-signer seed, then their Heir seed (S4-8's role order); then, for each person with an
Emergency key path, in row order, their emergency key (as today).

**Titles** (drafted). A person with one seed keeps today's titles: "<row title>'s seed",
and "<row title>'s emergency key". A person with a Co-signer seed and an Heir seed gets
"<row title>'s Co-signer seed" and "<row title>'s Heir seed". The Creator's titles are
today's (the Creator holds no other role, S4 Q18).

**Identity** (architect s5-r3 I-3). A seed is its person and its kind: Creator,
Co-signer, Heir or emergency key. One case differs: when a change leaves a person with
one seed other than an emergency key, as before, and only that seed's kind changed (a
Co-signer tick added or removed), it is the same seed. It keeps its title (one seed has
today's title), its letter (§S5-4) and, at each seat index it still fills, its key field
(§S5-7); a seat's record depends on the seed and the index only
(`m/270028'/<c>'/<i>'`), not on the kind. When a change gives a person a second seed or
takes one of two away, the seed whose kind stays is the same seed; the other is new (it
takes the default letter) or gone.

**The request** (replaces S4-8's role-value letters, at design/SPEC_w14s2_s4_create.md:648 "each value of one person lists the same letters"): each `role` value lists only the letters of
that role's own seeds: the Creator's `creator=creator:<seed>,<emergency key>` as today; a
person with two seeds `<token>=cosigner:<Co-signer seed's letter>` and
`<token>=heir:<Heir seed's letter>`; a person with one seed lists it in each of their
roles' values, as today (row S4-M15's form); an Executor `<token>=helper`, as today.
Tokens, heir cards and the seat map's form are S4-8's. Example (row S5-M04): Dave
Co-signer and Heir, on a Multisig with Alice and a Primary heir path, is `cosigner1=cosigner:M`
and `cosigner1=heir:G`, seat map `B,M,G`, and mr's who-holds table lists
`cosigner1 | cosigner | M (own) | @1 | 1` and `cosigner1 | heir | G (own) | @2 | 2`.

**Seats** follow seeds as today (S4-8's derivation, unchanged): one seat per (seed,
refuge) for each seed the refuge's paths name.

**Letters run out sooner**: a card holds at most 16 seeds, each with its own letter
(rw `MAX_SEEDS`, at crates/refugium-view/src/create/menu/checks.rs:16 "pub const MAX_SEEDS: usize = 16;"), and S4-6's gate item for too many seeds now counts role seeds.

## S5-4 Letters (walk Q2; architect Q-D)

**The story** (walk Q2). No seed exists yet. Each seed gets a proposed letter, and the
holder makes the seed to fit it. The page never asks "what letter is your seed".

**Defaults.** Today's rule stands (at design/SPEC_w14s2_s4_create.md:556 "**Letter defaults.**"): a seed with no letter starts on the first letter, from B (E-W2-7: A is a root's letter), that no other seed has; a seed keeps its letter while it lasts (which seed is the same seed: §S5-3's Identity). A is
offered: every S5 seed is independent (architect Q-A), and mr mints an independent seed
of letter A (row S5-M05); A is a root's letter only when roots come (the W-14 note's
"ordinary seeds skip A" belongs to the stage with roots, FOLLOWUPS §S5-13 item 4).

**A shared letter is refused** (architect Q-D, overriding walk Q11's "warn"; erratum
S5-E2). mr refuses two different seeds with one letter on a card
(at crates/mr-codec/src/error.rs@e329ab29:2537 "are two different seeds with letter"),
row S5-M03, exit 1, so a warning the holder could go past would always fail at Mint.
`Letters::set` keeps its refusal (at crates/refugium-view/src/create/menu/seeds.rs:209 "self.other_with(s, l).is_some()"): a letter another seed has is disabled, as today, and its reason, spoken as the pill's description as today, becomes (drafted from the architect's text, the clearer content Q11 asked for):
"<L> is already <other seed's title>'s letter. The letter is engraved on each plate so
people can tell plates apart; two seeds with one letter could be mixed up, the wrong plate
picked up and the wrong seed restored, so a card never holds two seeds with the same
letter. Choose a free letter, and make this seed to fit it."

**The help under the pills** replaces S4-7's (erratum S5-E6), drafted:
"This seed's letter. Make the seed so that its first word falls in this letter's block
(below). Refugium cannot see your seed, so it cannot check the letter: a seed whose first
word falls in another block names the wrong seed on the card, and the check each holder
runs with their own seed before the first deposit refuses it. Each seed on this card has
its own letter. Use a letter that no other seed of this person's, on any other card,
already has." (Its last sentence is the architect's warning line for what the GUI cannot
see, mr's rule that letters stay distinct across every seed one holder keeps together,
at design/SPEC_refugium_mr1.md@e329ab29:15563-15564 "Letters should be distinct across **every seed the heir will hold together**").

**A grown seed's letter** (walk Q6) has no S5 text: S5 grows no seed. The ruling (the
letter is the only choice; mr finds the index,
at design/DESIGN_w14_refugium_roles_seeds.md@e329ab29:894 "grown(P_master_key, coin, L), L in B … P (1 … 15)") binds the stage that ships grown seeds.

## S5-5 Each seed's block

Each seed block holds, in order:
1. The title (body role, weight 600), as today.
2. "Letter", the pills and the help (§S5-4).
3. **"Show letter <L>'s 128 words"**, a disclosure, closed at first (W17, U6). Open, it
   shows: "Flip a coin 7 times. Heads is 1, tails is 0, and the first flip is the
   leftmost digit. The 7 digits are the number of your first word in this list." Then the
   128 words of the letter's block, in list order, each as "<7-bit number> <word>", the
   number from 0000000 to 1111111 (index − 128 × letter number, A = 0). The block is
   mr-codec's (`block_bounds`, the one today's letter table uses). The disclosure shows
   the seed's current letter: a letter change redraws it, open or closed as it was.
4. Today's "Show the letter table" disclosure stands once, under the first seed block.

There is no source choice and no parent warning: every seed is independent (architect
Q-A). W47's parent warning and U5 wait for the stage that ships grown seeds.

## S5-6 Make each seed (the commands)

One subsection per seed, in seed order, headed "<seed title> (letter <L>)". The text says
where to run them (Q12: this computer; no other computer is mentioned).

**Lead text** (once, above the first subsection), drafted: "Run these commands in a
terminal on this computer, in a folder kept for this card's seeds. Each seed's words go
into its own file, named by its letter (seed-B.txt for letter B), typed into the
terminal, never on a command line."

**The program** (architect s5-r3 I-2; once, under the lead text), drafted: "These
commands use the `mnemonic` program, version 0.106.0 or later. Check it first; this
prints `mnemonic` and its version:"
```gui-cmd version
mnemonic --version
```
"If the terminal says `mnemonic` is not found, or the version is older, install it from
mnemonic-toolkit (github.com/bg002h/mnemonic-toolkit, the Install section of its README;
`--only mnemonic` installs this program alone), then check again. A command that says
`mnemonic` is not found has not read your seed's file: your words are not wrong." Run
with 0.106.0 it prints `mnemonic 0.106.0` and exits 0 (row S5-C00).

**Each seed** follows the hand procedure of mr's "Making a lettered seed"
(at design/SPEC_refugium_mr1.md@e329ab29:14589 "**Making a lettered seed.**") and the
W-14 note's sitting S2: word 1 by 7 flips, 22 draws, word 24 by 3 flips
(at design/DESIGN_w14_refugium_roles_seeds.md@e329ab29:2360 "word 24 (3 flips"). The
subsection shows, in order (the command lines in monospace, each with a Copy button as
§S5-11 S5-E9 rules):

1. "Choose word 1 with 7 coin flips from letter <L>'s 128 words (Your seeds, above).
   Make words 2 to 23 at random: 22 Entropia pill draws (toss each pill and take the word
   facing up), or dice or coins as the manual's "Making a lettered seed" page shows.
   Never choose them yourself. Then type word 1 and words 2 to 23 into the seed's file:
   run this command, type the 23 words, press Enter, then Ctrl-D:"
   ```gui-cmd make-file
   sh -c 'umask 077; f=$(mktemp ./seed-<L>.XXXXXXXX) || exit 1; trap "rm -f $f" EXIT; trap "exit 1" HUP INT TERM; cat > $f && mv -f $f seed-<L>.txt'
   ```
2. "List the 8 words that can end it:"
   ```gui-cmd final-word
   mnemonic final-word --from phrase=- < seed-<L>.txt
   ```
   "It prints two warnings first; the 8 words follow. If it prints an error and no words,
   a word in the file is misspelled or missing (mnemonic counts positions from 0:
   position 0 is word 1): run the first command again and type the 23 words again. If it lists more than 8 words, the file holds fewer
   than 23: run the first command again and type all 23 words."
   "Flip a coin 3 times (heads 1, tails 0, first flip leftmost). The number, 0 to 7,
   picks your last word: 0 is the first word listed, 7 the last. Add it to the file: run
   this command, type that one word, press Enter, then Ctrl-D:"
   ```gui-cmd add-last
   cat >> seed-<L>.txt
   ```
3. "Check that the file holds 24 words; this prints 24:"
   ```gui-cmd count
   wc -w < seed-<L>.txt
   ```
   "If it prints any other number, the file is wrong: go back to the first command, type
   the 23 words again, and repeat the steps after it."
4. "Write the 24 words on paper for the plate, in order. The key for each of this
   seed's seats is made in Each seat's key, below."

Values: `<L>` is the seed's letter. A card's letters are distinct (§S5-4), and a seed
keeps its letter while it lasts, so each file names one seed whatever else changes; a
seed whose letter changes is made again, into its new letter's file. A 12-word seed is
not offered (mr refuses a 12-word seed with a chosen first word,
at design/SPEC_refugium_mr1.md@e329ab29:14597 "seeds with a chosen letter are ruled out"); the commands make 24 words only.

What the commands print, run on the test seed (rows S5-C01 to S5-C04): `final-word` on
"bacon" × 23 prints the 8 lines `bacon`, `cupboard`, `double`, `jelly`, `neutral`,
`review`, `smile`, `voice` and exits 0; `wc`
prints `24` after the last word is added. A file of 22 words makes `final-word` exit 1
(row S5-C05), so the holder cannot go on with a short seed.

## S5-7 Each seat's key

**The signer line** (walk Q13, W45; STOP-4): under the section's heading, before the
first seat block, one line (hint role), shown once on the page: "Use a signer that can
load this wallet's descriptor. For a Coldcard, that means EDGE firmware (6.6.1X or later
on a Mk4 or Mk5, 6.6.1QX or later on a Q)." Once, because Coldcard is the only v1 signer
(at design/SPEC_ui_refugium_wallet.md:1982 "Coldcard is the only signer in v1"), so the
line holds for every seat; the GUI asks no signer. Refugium cannot read the firmware.

Today's seat blocks (S4-7 part 2 and 3: first line, Spends line, key field, path line,
Show details, other-cards tick) stay. Each block adds, under its path line:

1. **The record command** (drafted lead): "Make this seat's key record from its seed's
   file, then paste the line it prints into the field above:"
   ```gui-cmd record
   [ "$(wc -w < seed-<L>.txt)" -eq 24 ] && mnemonic convert --from phrase=- --to fingerprint,xpub --path "m/270028'/<c>'/<i>'" --network <net> < seed-<L>.txt | awk '/^fingerprint:/{f=$2} /^xpub:/{x=$2} END{if(f==""||x==""){exit 1}; print "[" f "/270028h/<c>h/<i>h]" x}'
   ```
   `<i>` is the seat's index, `<L>` its seed's letter. `<net>` is the card's network in
   mnemonic's spelling: `mainnet` for mr's `main`, else `signet`, `testnet` or `regtest`
   as mr spells them. `<c>` is the coin type: 0 on mainnet, 1 on the others (mr's seat
   path, `m/270028'/<coin>'/<i>'`). Run on the test seed on signet (`<c>` 1) at seat 0, it
   prints
   `[4fcfb6de/270028h/1h/0h]tpubDD17qLHG9tqnMaXaZEfmszPX4VstTH4mfQxQ6u93K9Aj7XsAdVa8mJgZHAGqce7iwZPWek4SUzhq7AjQi9GtU26jeoZnDSsqYigtNRSY4qi`
   (row S5-C06), the form the key field takes today; on mainnet (`<c>` 0) the same seed
   prints `[4fcfb6de/270028h/0h/0h]xpub6CjVc7rY3ZoZuKg3xVebqmGe5pE1ePfv5ea1gfBV6dYCHTkpjcSM6rdgFoLiWuXx4n4WQv71noVFZCjR8Ka5vXUcc5m3Ufg2pZ8UYZzgD4o`
   (row S5-C09). A file whose last word fails the checksum prints an error and no record
   and exits 1 (row S5-C07). The page then says: "If it prints nothing, or an error and no record,
   the file does not hold 24 words or its words are wrong: check them against your paper; to type them again, run
   `sh -c 'umask 077; f=$(mktemp ./seed-<L>.XXXXXXXX) || exit 1; trap "rm -f $f" EXIT; trap "exit 1" HUP INT TERM; cat > $f && mv -f $f seed-<L>.txt'`, type the 24 words, press Enter, then Ctrl-D."

A BitBox02 seat gets no line of its own: BitBox02's multisig is sorted (architect Q-B).

**Key fields after a change** (S4-7's rule) reads "same seed" as §S5-3's Identity: a
person's one seed whose kind changes is the same seed, so a seat it still fills at the
same index keeps its key field. The rule also holds for a letter change: a seat's key
field is cleared when its seed's letter changes (today's rule, unchanged).

## S5-8 The sorted shape (Brian's ruling; architect Q-B)

Ruling (after the fact-check): "Only sort for multisig without other paths or locks."
A refuge is **sorted** when, and only when, it has exactly one path, that path is a
Multisig of 2 to 15 people, and it has no wait and no Not before. Its template is
`wsh(sortedmulti(k,@s1,…,@sn))`; every other refuge's template is unchanged (S4-8),
including a 16-person sole Multisig, which stays `multi`: no listed signer signs a
16-key sorted multisig, and BitBox02's native multisig, which is always sorted, takes at
most 15 (architect Q-B). This changes one row of S4-8's fragment table (erratum S5-E3):

| Path | Key part | Fragment with a lock |
|---|---|---|
| Multisig, 2 ≤ n ≤ 15, the refuge's only path, no lock | the template is `wsh(sortedmulti(k,@s1,…,@sn))` | (has no lock) |
| Multisig, n ≥ 2, otherwise | `multi(k,@s1,…,@sn)` | `and_v(v:multi(k,@s1,…,@sn),L)` |

So adding a second path or a lock to a sorted refuge turns it back to `multi` (the next
template the page shows), and removing them sorts it again. A sorted multisig with a lock
is refused by mr (row S5-M02b) and by Core (fact-check Q1), and mr refuses a wait on a
sorted unit ("use multi or multi_a in a fixed key order",
at crates/mr-codec/src/eval.rs@e329ab29:1247 "fixed key order"). mr stores a sorted unit's
`@i` as the GUI wrote them; any order gives the same addresses (row S5-M01).
Taproot stays out (S4 Q7).

## S5-9 Mint and what changes elsewhere

- The request is S4-8's, with the sorted template where §S5-8 applies and §S5-3's role
  values, seats and seat map.
- A shared letter cannot reach mr (§S5-4).
- The preset entry, Guided's and Advanced's steps 1 to 3, and steps 5 to 10 are unchanged. Multi-role rows of the preset entry: design/SPEC_preset_multi_role.md.

## S5-10 mr and command rows (run by the gate)

`mr-row` blocks are S4-11's form, run by the same rules (records
`m15_offline::record(word, j)`; `mr create --shapes <file> --network signet --height
324700 --time 1790985704 --seat-map <letters> --no-other-cards-on-these-paths …`).

```mr-row S5-M01 a sorted sole-path multisig: mr keeps the GUI's template
seats bacon gas slice
role creator=creator:B
role cosigner1=cosigner:G
role cosigner2=cosigner:M
shape
template wsh(sortedmulti(2,@0,@1,@2))
slots none
name Joint
exit 0
out template, in the stored numbering: wsh(sortedmulti(2,@0,@1,@2))
out~ refuge 0 "Joint" (shape 0, id
```

```mr-row S5-M02 the same refuge unsorted: another card (key order matters)
seats bacon gas slice
role creator=creator:B
role cosigner1=cosigner:G
role cosigner2=cosigner:M
shape
template wsh(multi(2,@0,@1,@2))
slots none
name Joint
exit 0
out template, in the stored numbering: wsh(multi(2,@0,@1,@2))
```

```mr-row S5-M02b a sorted multisig with a wait is refused: why the lock stays multi
seats bacon gas slice
role creator=creator:B
role cosigner1=cosigner:G
role cosigner2=cosigner:M
shape
template wsh(and_v(v:sortedmulti(2,@0,@1,@2),older(13140)))
slots none
name Joint
exit 1
err~ md1 cannot carry this template
```

```mr-row S5-M03 two different seeds with one letter: mr refuses (why §S5-4 refuses)
seats bacon bag
role creator=creator:B
role cosigner1=cosigner:B
shape
template wsh(multi(2,@0,@1))
slots none
name Joint
exit 1
err mr: seat @0 and seat @1 are two different seeds with letter B: make a new seed for one of them with a free letter; an heir holding both could not tell them apart
```

```mr-row S5-M04 one person, two roles, two seeds (§S5-3)
seats bacon slice gas
role creator=creator:B
role cosigner1=cosigner:M
role cosigner1=heir:G
heir-card cosigner1=sealed
shape
template wsh(or_i(multi(2,@0,@1),and_v(v:pkh(@2),older(26280))))
slots none
name Vault
exit 0
out cosigner1 | cosigner | M (own) | @1 | 1
out cosigner1 | heir | G (own) | @2 | 2
```

```mr-row S5-M05 an independent seed of letter A is minted (why §S5-4 offers A)
seats abandon gas
role creator=creator:A
role cosigner1=cosigner:G
shape
template wsh(sortedmulti(2,@0,@1))
slots none
name Joint
exit 0
out template, in the stored numbering: wsh(sortedmulti(2,@0,@1))
```

`cmd-row` blocks run the printed commands (`gui-cmd` blocks above) in a fresh folder:
`uses` names the `gui-cmd`; `set` gives each `<name>` its value; `file <name>` writes the
file from the words after it (test seeds only); `stdin` is the input typed at the
command; `exit`, `out`, `out~`, `err~` as in `mr-row`. `out>= <name> <x.y.z>` (cmd-rows only) passes when a stdout line is `<name> <a.b.c>` with a.b.c at or above x.y.z. The gate checks each `gui-cmd` is
used by at least one row, and runs the command text with the values put in.

```cmd-row S5-C00 the program's version
uses version
exit 0
out>= mnemonic 0.106.0
```

```cmd-row S5-C01 make the file: the 23 words typed
uses make-file
set L=B
stdin bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon
exit 0
then count 23
```

```cmd-row S5-C02 the 8 last words of bacon x 23
uses final-word
set L=B
file seed-B.txt bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon
exit 0
out bacon
out cupboard
out double
out jelly
out neutral
out review
out smile
out voice
```

```cmd-row S5-C03 add the last word
uses add-last
set L=B
file seed-B.txt bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon
stdin voice
exit 0
then count 24
```

```cmd-row S5-C04 the file holds 24 words
uses count
set L=B
file seed-B.txt bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon voice
exit 0
out 24
```

```cmd-row S5-C05 a short partial (22 words) is refused
uses final-word
set L=B
file seed-B.txt bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon
exit 1
```

```cmd-row S5-C06 the key record of seat 0
uses record
set L=B i=0 c=1 net=signet
file seed-B.txt bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon voice
exit 0
out [4fcfb6de/270028h/1h/0h]tpubDD17qLHG9tqnMaXaZEfmszPX4VstTH4mfQxQ6u93K9Aj7XsAdVa8mJgZHAGqce7iwZPWek4SUzhq7AjQi9GtU26jeoZnDSsqYigtNRSY4qi
```

```cmd-row S5-C07 a bad last word: no record, exit 1
uses record
set L=B i=0 c=1 net=signet
file seed-B.txt bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon zoo
exit 1
```

```cmd-row S5-C08 the record mr takes: seat 2's record of seed "bacon" x 23 + voice
uses record
set L=B i=2 c=1 net=signet
file seed-B.txt bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon voice
exit 0
out~ [4fcfb6de/270028h/1h/2h]tpub
```

```cmd-row S5-C09 the key record of seat 0 on a mainnet card (coin 0)
uses record
set L=B i=0 c=0 net=mainnet
file seed-B.txt bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon voice
exit 0
out [4fcfb6de/270028h/0h/0h]xpub6CjVc7rY3ZoZuKg3xVebqmGe5pE1ePfv5ea1gfBV6dYCHTkpjcSM6rdgFoLiWuXx4n4WQv71noVFZCjR8Ka5vXUcc5m3Ufg2pZ8UYZzgD4o
```

```cmd-row S5-C10 a 21-word file prints no record and exits 1
uses record
set L=B i=0 c=1 net=signet
file seed-B.txt bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon asthma
exit 1
```

`then count <k>` checks the file `seed-<L>.txt` then holds k words.

## S5-11 Errata (walk and architect rulings against spec text)

One line each: the text, the ruling, why (Brian's words, or the architect's where an
architect answer changed a ruling).

- **S5-E1 (walk Q12).** SPEC_ui "The online app takes no seed (D13)" (at design/SPEC_ui_refugium_wallet.md:4373 "The online app takes no seed (D13)") and "typed only on their own offline computer, never on" this one (at design/SPEC_ui_refugium_wallet.md:4970 "typed only on their own offline computer, never on"): for the Build my own entry, the GUI machine is the offline computer; it still takes no seed words, and step 4 prints the commands run on it. Why: "GUI itself is offline".
- **S5-E2 (walk Q11, changed by architect Q-D).** S4-7's letter refusal stands ("Two seeds never share a letter", at design/SPEC_w14s2_s4_create.md:557 "Two seeds never share a letter"); its reason text becomes §S5-4's. Walk Q11 ("Warned but needs a more clear warning.") and staging U2 become a refusal with the clearer text. Why (architect): mr `create` refuses two different seeds with one letter on a card, so a holder who went past a warning would always be refused at Mint (row S5-M03).
- **S5-E3 (sort ruling).** S4-8's fragment row "Multisig, n ≥ 2" (at design/SPEC_w14s2_s4_create.md:612 "| Multisig, n ≥ 2 |"): sorted for a sole-path lock-free refuge of 2 to 15 keys (§S5-8). Why: "Only sort for multisig without other paths or locks."
- **S5-E4 (walk Q14).** S4-7's derived seeds, one main seed per person (at design/SPEC_w14s2_s4_create.md:535 "For each person in step 2's row order"), S4-3's "A person keeps one seed whatever their roles" (at design/SPEC_w14s2_s4_create.md:152 "A person keeps one seed whatever their"), S4-8's role values (at design/SPEC_w14s2_s4_create.md:648 "each value of one person lists the same letters"), and the W-14 note's "per person their seeds" (at design/DESIGN_w14_refugium_roles_seeds.md@e329ab29:2347 "per person their seeds"): one seed per role (§S5-3). Why: Brian chose "A" (one seed per role).
- **S5-E5 (walk Q8a).** U3 (the copy question, staging): dropped; no copy question, and kits never mention extra copies. Why: Brian "no" ("Even if I do keep a copy of wife's seed, her kit needs a copy of it").
- **S5-E6 (walk Q2).** S4-7's letter help "Pick the letter of this seed phrase" (at design/SPEC_w14s2_s4_create.md:548 "Pick the letter of this seed phrase"): replaced by §S5-4's help, since the seed is made after its letter. Why: "assume keys don't exist yet".
- **S5-E7 (walk Q5, changed by architect Q-A).** Staging S5's "Each seed is chosen as independent or derived" and U5 ("S5 offers only root parents until mr's stage 5a ships"): S5 offers independent seeds only; W47's parent warning, W48's parent pick, W57's growing and U5 move to the stage that ships grown seeds, where Brian's Q5 ("Could be any but default to creator") stands. Why (architect): a GUI Mint of a root-grown seat would leave out `--root`, skipping the day-0 check and naming ms1 plates the holder never engraves (wrong kits); `mr child --parent` is unbuilt.
- **S5-E8 (architect s5-r3 I-3).** S4-7's key-field rule, "same person and kind, main or emergency" (at design/SPEC_w14s2_s4_create.md:582 "kind, main or emergency"): the kinds are now Creator, Co-signer, Heir and emergency key, and a person's one seed whose kind changes is the same seed (§S5-3's Identity). Why (architect): a one-seed person's title shows no kind, so a new letter and a cleared field would change a block that looks the same, and the seat's record does not depend on the kind.
- **S5-E9 (plan Q-1, architect).** §S5-6's "each with a Copy button as today's command lines have": no command line has one today (the Create round's only Copy buttons are the glance card's and "What Mint makes"'s). Every command line on step 4's page (`mnemonic --version`, each seed's four, each seat's record command; not the `cat > seed-<L>.txt` inside the record's remedy text) is a selectable block in monospace with a secondary button "Copy" to its right. "Copy" puts the line's text as drawn on the clipboard, its values put in and no line break added, as the glance card's Copy does: not excluded from clipboard history and not cleared (no command holds a secret); nothing else shows. Spoken: "Copy the command that checks mnemonic's version"; "Copy the command that makes seed-<L>.txt"; "Copy the command that lists the words that can end seed-<L>.txt"; "Copy the command that adds the last word to seed-<L>.txt"; "Copy the command that counts the words in seed-<L>.txt"; "Copy the key record command for <seat name>" (§S4-7's seat name). Why: the record command is one line of about 250 characters whose `--path` and `awk` label must agree; retyping it can print a record whose origin is not its key's.
- No spec text affected: Q1 (shape), Q3b (no spec text said order never matters), Q6 (no S5 text; binds the grown-seed stage), Q13 (§4.3's EDGE text stands; the GUI line is new), Q15.

The staging file and the walk ledger rows (U2, U3, U5, W16, W47, W48, W57) are on
other branches; their folds are FOLLOWUPS lines (§S5-13 item 5).

## S5-12 Tests

**Existing tests that change** (the gate checks each name exists):

| Test | Why |
|---|---|
| refugium-view create_menu::s4_seed_letters | §S5-3 seed order and titles; §S5-4 the refusal reason text and the help (it asserts today's "Two seeds on one card cannot share a letter." and "<L> is <title>'s letter.") |
| refugium-view create_menu::s4_templates | §S5-8: a sole-path two-person Multisig is `wsh(sortedmulti(2,@0,@1))`; with a wait, `multi` as today |
| refugium-view create_menu::s4_seat_derivation | §S5-3: a Co-signer-and-Heir person's seats split between two seeds |
| refugium-view create_menu::s4_request_fields | §S5-3: role values list each role's own seed's letter |
| refugium-view create_menu::s4_two_role_kit_lines | §S5-3: a two-role person's two seeds and two kits |
| mr-gui create_menu_behaviour::s4p_seeds_on_screen | §S5-1: the four parts drawn in order |
| refugium-view create_menu::s4_what_mint_makes | §S5-3: Bob's Co-signer seed and Heir seed (two letters), 4 seats' seeds, 4 first-word ticks, `mr_full` with four words |
| refugium-view create_menu::s4_hot_cold_consent | §S5-3: seeds carry a kind; the Creator's and a Co-signer's seeds are named as before (rows S4-M03 and S4-M15 keep their values; helper calls rewritten) |

**New tests** (TRACE row names; refugium-view `tests/create_menu.rs` unless marked mr-gui
`tests/create_menu_behaviour.rs`). Each is RED before its build step:

| Test | Asserts |
|---|---|
| s5_page_parts_order | §S5-1: the four headings in order, the intro text |
| s5_order_explanation | §S5-2: the three paragraphs and the closing one; one line per refuge for one seat, sorted, and order-matters (the S4 Vault: "@0 Alice's seed, @1 Alice's emergency key, @2 Bob's seed, @3 Carol's seed"); a refuge with no path has none; a plane change updates it |
| s5_role_seeds | §S5-3: the seat-to-seed table row by row; Dave Co-signer and Heir on a Multisig and a Primary heir path gets two seeds, ordered and titled; on only a Primary heir path, one seed with today's title; an Heir-only person on a Multisig uses their Heir seed; Identity: Alice (Creator) and Dave (Heir only) on one Multisig, Dave's seed set to G and seat 1's field filled, then Co-signer ticked: one seed "Dave's seed", letter G, seat 1's field kept (a seed keyed by person and kind alone gives B and a cleared field), and the same after the tick is removed; with a Primary heir path in that refuge holding Dave too (his Heir seed then fills seats 1 and 2) and seat 2's field filled, the tick gives "Dave's Co-signer seed" B and "Dave's Heir seed" G, seat 1's field cleared and seat 2's kept |
| s5_role_values | §S5-3: `cosigner1=cosigner:M` and `cosigner1=heir:G` (row S5-M04's request); one-seed persons as today |
| s5_shared_letter_refused | §S5-4: the taken pill disabled with the new reason text; `set_seed_letter` refuses it |
| s5_letter_help | §S5-4: the new help text |
| s5_block_disclosure | §S5-5: closed at first; open shows the 7-flip text and 128 lines `0000000 avoid` … `1111111 cable` for B; a letter change redraws it |
| s5_make_commands | §S5-6: each command line, with `<L>` put in, per seed in order; the lead text; the program text and `mnemonic --version` once, under the lead text and above the first seed's commands |
| s5_record_command | §S5-7: the record command per seat with `<i>`, `<L>`, `<c>` and `<net>`, for a signet card and a mainnet card (coin 1 and `signet`; coin 0 and `mainnet`); the signer line ("Use a signer that can load this wallet's descriptor. For a Coldcard, that means EDGE firmware (6.6.1X or later on a Mk4 or Mk5, 6.6.1QX or later on a Q).") once, above the first seat block, and in no seat block (STOP-4) |
| s5_sorted_shape | §S5-8: sorted only for one path, Multisig, 2 ≤ n ≤ 15, no lock; n = 16 stays `multi`; a second path or a lock unsorts it; Decaying never sorted |
| mr-gui s5_seeds_page_on_screen | §S5-1 to §S5-7 drawn; the disclosure opens; each Copy button copies its command |

## S5-13 Build impact (FOLLOWUPS lines)

1. (`owed-to-build`) SPEC_ui §8.3 gets a pointer under S4's: "Step 4 of the Build my own
   entry is specified in design/SPEC_w14s2_s5_seeds.md."
2. (`owed-to-build`) Toolkit manual (mnemonic-toolkit `docs/manual`): the signer line with
   its Coldcard EDGE firmware text (walk Q13) and a "Making a lettered seed" page (W58: word 1 by 7 flips from the
   block; words 2 to 23 by 22 pill draws, or dice by W60's rule (1 to 4 = 2 bits 00 to
   11, 5 = 0, 6 = 1; a last roll past the 11th bit gives only its first bit, nothing
   carried to the next word) or coins, 11 bits per word; word 24 by 3 flips among
   `mnemonic final-word`'s 8). No `mr` or `md-cli` flag or printed text changes here.
3. (`deferred-minor`, S5) Secret hardening (memory offline-secret-conflicts-warn-proceed):
   seed files stay on the GUI machine after step 4, and `cat > file` input may be kept
   by the terminal. Reproduction: run §S5-6's commands; `ls seed-*.txt`.
4. (`deferred-minor`, S5) Letter A: when roots come, the W-14 note's "ordinary seeds
   skip A" decides whether the defaults start at B (§S5-4).
5. (`deferred-minor`, S5) Fold the architect's changes into the staging file (S5 goal,
   U2, U5) and the walk ledger (W16, W47, W48, W57), and amend the fact-check's
   BitBox02 row (architect Q-B FOLLOWUP 1); mr Minor: policy.rs's ">15 keys" line says
   BitBox02 takes 20, true only for its policies path (architect Q-B FOLLOWUP 2).

## S5-14 STOPs

Every STOP is closed (coordinator `agent-reports/s5-architect-stops.md`).

- **STOP-1 (final word): (a).** The page shows each seed's final word the one way a GUI
  that takes no seed words can: §S5-6 step 2 prints `mnemonic final-word`, run on this
  computer (Q12), which lists the 8 words, and the 3 flips pick one. A words-in field
  would put seed words in the GUI (s5-direction pt 5 and its 11-07 follow-up). The final
  word inside Refugium's own window is the Offline Sitting's S2 screen (W-14 stage 4).
- **STOP-2** is closed by architect Q-D (a shared letter is refused, §S5-4).
- **STOP-3 (scope): confirmed.** S5 changes only the Build my own entry's step 4; the
  preset entry keeps today's letters and first-word ticks (multi-role rows: design/SPEC_preset_multi_role.md). Presets are parked as they
  are (W71), and the code S5 changes (`create/menu/seeds.rs`) serves only Build my own.
- **STOP-4 (Coldcard seats): one line for the page** (§S5-7), the signer line (a Coldcard
  needs EDGE firmware). Coldcard is the only v1
  signer, so the line holds for every seat; once keeps the page short and asks the
  holder nothing.
- **STOP-5 (explanation placement): always shown** (pt 6 "clearly explained").

No `[ARCHITECT` placeholder is left.

## S5-15 What the gate checks and does not

`scripts/s5-spec-gate.sh` checks:
- every `(at <path>:<line> "<anchor>")` cite: the line holds the anchor (`@<sha>` reads
  mr at that SHA);
- every W and U number, against the walk handoff and the staging file;
- every test name in §S5-12's "Existing tests that change";
- every `mr-row`, run against the installed `mr`;
- every `gui-cmd` is run by a `cmd-row`, and every `cmd-row` runs with `mnemonic`;
- no `[ARCHITECT` placeholder is left (unless `--allow-placeholders`).

It does **not** check: the screen texts' wording, layout or roles; whether a rule is
wise; that a sorted refuge's addresses ignore seat order (fact-check Q1 and mr's own
sort, not re-run); the 16-key `multi` rule (no row; architect Q-B's source read); any
hardware signer, BitBox02 included; the seat derivation's code; cites written without
`(at …)`; the new tests (they do not exist yet); the manual's pages.
