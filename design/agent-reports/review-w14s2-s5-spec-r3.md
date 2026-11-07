**⚠ r3: 0C/3I/7M/2N**

# W14S2 S5 spec, review round 3 (FINAL), head b47246d

Reviewer: Sonnet 5.5 (adversarial). Whole spec read. Gate re-run green
(`cites 24, W 10, U 5, mr rows 6, gui-cmds 5, cmd rows 9, failures 0`).

Fold accounting (fold 8792171, Sonnet medium): 0C/0I/1M/0N come from the fold (M-7);
0C/3I/6M/2N are pre-existing in text the fold left untouched.

## Key question: mr refusals / failures reachable but not pre-empted

I ran mr 0.1.0-alpha.1 (93643997) and mnemonic 0.106.0 against: role-seed requests
(Co-signer+Heir person, Heir-only person on a Multisig, one-seed two-role person,
executor, creator with emergency key); sorted 2-of-15, 15-of-15 and `sortedmulti(1,..)`;
16-key `multi` and `sortedmulti`; every network spelling and coin (main/0, testnet,
regtest, signet/1; a wrong coin); a 2-refuge plane with a second seat of one seed.
mr accepted every request the GUI would send (exit 0), or refused with a message
S5-4/S4 already explain (shared letter; the wrong-coin path error is unreachable
because `<c>` follows the network). The reachable gaps are not in the request but in
the holder's printed commands: I-1 and I-2 below.

Create-input table (printed commands): `cat > f`, `cat >> f`, `wc -w < f`: no inputs
missing. `mnemonic final-word --from phrase=-`: accepts 11/14/17/20/23 words (see I-1).
`mnemonic convert --from phrase=- --to fingerprint,xpub --path .. --network <net>`:
`mainnet|testnet|signet|regtest` all accepted (run); any valid BIP-39 length accepted
(see I-1). `mr` rows: every flag exists.

## Important

### I-1 [pre-existing] A short or long seed file reaches a key record and Mint; the "24 words only" guarantee is unmet and step 3 has no remedy
Location: S5-6 step 2 text ("the 8 words follow"), step 3 (`wc -w`, "this prints 24"),
the closing sentence "the commands make 24 words only"; S5-7 record command.
Failure (run): a file of 20 words (a miscounted draw) makes `final-word` exit 0 and list
16 words (11 words: 128; 14: 64; 17: 32). A holder who flips 3 coins and picks 0 to 7
gets a valid 21-word seed. `wc -w` prints 21, and the spec says only "this prints 24":
no instruction when it does not. The record command then exits 0 with a record on a
21-word file (run: 20x bacon + asthma, exit 0). mr never sees the seed, so a
non-24-word seed reaches Mint and the plate. A doubled `cat >> seed-B.txt` gives 25
words: also no remedy at step 3 (the record command does fail there, on the checksum).
Fix text (three edits, anchored in S5-6 and S5-7):
1. After the `final-word` block, replace "... type the 23 words again." with
   "... type the 23 words again. If it lists more than 8 words, the file holds fewer
   than 23: run the first command again and type all 23 words."
2. Under step 3's `wc` block add: "If it prints any other number, the file is wrong:
   go back to the first command, type the 23 words again, and repeat the steps after
   it."
3. Replace the record command with (runs in bash and fish; both verified; no brace
   group, so fish accepts it):
   `[ "$(wc -w < seed-<L>.txt)" -eq 24 ] && mnemonic convert --from phrase=- --to fingerprint,xpub --path "m/270028'/<c>'/<i>'" --network <net> < seed-<L>.txt | awk '/^fingerprint:/{f=$2} /^xpub:/{x=$2} END{if(f==""||x==""){exit 1}; print "[" f "/270028h/<c>h/<i>h]" x}'`
   and the remedy: "If it prints nothing, or an error and no record, the file does not
   hold 24 words or its words are wrong: ..." (rest as now).
RED row (add after S5-C09; `bacon` x20 + `asthma` is a valid 21-word phrase):

    cmd-row S5-C10 a 21-word file prints no record and exits 1
    uses record
    set L=B i=0 c=1 net=signet
    file seed-B.txt bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon asthma
    exit 1

Run: gate on a spec copy with the row and the unguarded command prints
`FAIL cmd-row S5-C10: exit 0, expected 1`; with the guard `failures 0` (cmd rows 10),
and S5-C06 to C09 still pass.

### I-2 [pre-existing] The holder's commands need the `mnemonic` program; nothing says where it comes from or which version  (design question)
Location: S5-6 lead text; S5-13 item 2; S5-0 Pins (gate only).
Failure: on a computer without it, `final-word` and the record command print "command
not found"; the record remedy then tells the holder their words are wrong.
`final-word` exists only from toolkit 0.11.0 on; the spec pins 0.106.0 for the gate
only. No S5 rule or text pre-empts this; the walk notes and architect files are silent.
Design question, options (do not pick): (a) lead text names the program and a minimum
version and says to install it first, e.g. "These commands use the `mnemonic` program
(mnemonic-toolkit 0.106.0 or later)." plus a source Brian names; (b) the GUI checks
`mnemonic --version` on PATH and shows the commands only when present; (c) the app
ships the binary. RED row for (a)/(b): `mnemonic --version` as a cmd-row, `exit 0`.

### I-3 [pre-existing] Seed identity when a person's only seed changes kind is undecided  (design question)
Location: S5-3 (kinds), S5-4 ("a seed keeps its letter while it lasts"), S5-7 (key
fields), S4-7 key-field rule ("same person and kind, main or emergency").
Case: Dave is Heir-only on a Multisig (Heir seed, letter G, key pasted). The user
ticks Co-signer for Dave, who has no heir path. His Heir seed ends and a Co-signer seed
appears on the same seat. Does the one seed keep G and its key field (person-keyed), or
is it a new seed with a fresh default letter and a cleared field (kind-keyed)? The
reverse flip is the same question. S5 defines the kinds but not the identity, so an
implementer must choose. Both outcomes are safe (the file is named by letter), so not
Critical.
Options: (A) identity = (person, kind) with kinds Creator, Co-signer, Heir, Emergency:
a kind change is a new seed (S4's rule extended); (B) a person with exactly one seed
keeps it across a kind change. The fix text for either is one sentence at S5-3 after the
Titles paragraph plus a row in `s5_role_seeds`.

## Minor
- M-1 [pre-existing] S5-3 "Seats" paragraph says "one seat per (seed, refuge)"; S4-8
  (which it says is unchanged) gives a seed a second seat in a refuge when two paths of
  it need the seed (Heir-only person on a Multisig and a Primary heir path). Fix: "a
  seed fills one seat per refuge, and a further seat in a refuge only when two paths of
  that refuge both need it (S4-8)".
- M-2 [pre-existing] S5-8 "the GUI's seats are already ascending" is false in a
  multi-refuge plane: refuge 1 gives F@0, G@1, then B@2 and G@3 on a Multisig path;
  refuge 2, a sole [B, G] Multisig, is `sortedmulti(2,@2,@1)`. Run: mr accepts it
  (exit 0) and stores it as typed. Benign (sorted), but the sentence and row S5-M01
  cover only ascending. Fix: "mr stores a sorted unit's `@i` as the GUI wrote them; any
  order gives the same addresses".
- M-3 [pre-existing] The record remedy ("the file's words are wrong") is also what the
  holder reads when the terminal is in another folder ("No such file"). Retyping into
  the wrong folder works, but the stated cause is wrong. Fix: add "(run it in the
  folder that holds the seed files)". Fails closed; one unusual condition.
- M-4 [pre-existing] S5-12 `s5_record_command` and the cmd rows cover signet and
  mainnet only; `testnet` and `regtest` (coin 1, mnemonic spelling) are untested. I ran
  both: tpub, path `270028h/1h/<i>h`, mr exit 0.
- M-5 [pre-existing] Step 1 text points the holder to "the manual's 'Making a lettered
  seed' page", which is owed-to-build (S5-13 item 2) and does not exist yet; which
  manual is not named. Fix: name the manual, or inline the dice/coin rules.
- M-6 [pre-existing] S5-3 changes which seats share a seed (a Co-signer+Heir person no
  longer trips mr's hot-cold consent on one seed), but S5-12 does not list
  `s4_hot_cold_consent` or rows S4-M15/S4-M03 as re-derived. Fix: add a table row.
- M-7 [fold 8792171] Dropping `2>/dev/null` makes the record command print a stderr
  line `note: stdout is watch-only — public keys only, cannot spend` before the record
  (run). The lead says "paste the line it prints"; a holder may paste the note. Fix the
  lead: "paste the line that starts with `[` (a note may print before it)".

## Nit
- N-1 Status line 3 still reads "draft 1 for review (spec round 1)".
- N-2 The 16-key `multi` rule has no row. I ran it: mr accepts `multi` and
  `sortedmulti` of 16 keys (Jade warning only) and `sortedmulti` of 15 (k=2, k=15), so
  "stays multi" rests on the signer limit alone. BitBox02 `MAX_SIGNERS = 15` confirmed
  in bitbox02-firmware `multisig.rs`.

## Checked, no finding
Block B `avoid` to `cable` and bacon index 138 against BIP-39 english.txt; coin 0 on
main / 1 elsewhere against mr; role-value forms and the S5-M04 seat map; S5-2 Vault
order against S4-M12; the shared-letter refusal (S5-M03).

Design concern (ungraded): seed files and shell history stay on the GUI machine
(S5-13 item 3, already filed).

0 / 3 / 7 / 2
