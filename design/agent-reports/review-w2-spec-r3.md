**⚠ r3: 0C/3I/5M/2N**
Reviewer: Claude Opus 5.5 (claude-opus-5-5), 2026-11-17. Round r3 (final), whole spec at 8b442c4.

## Findings (appended as found)

### I-1 [fold 369aa25] Row `w2_hot_brought_request` cannot reach its expected request: Bob's read letter B is Alice's (§W2-21 row w2_hot_brought_request, spec L753)
Setup: "the plan of w2_hot_brought_plan_block" (Example; Alice `key B` grown, Bob `key ?` brought, Carol `key D`;
`hot-taken B,D`) and "a hand-back answering it whose Bob key is `key B`". §W2-7 check 4 (L265-268) refuses a
hand-back whose brought key's letter is another key's ("a brought key: any letter that no other key has"): Alice
holds key B, so the read gives W2-HB-04 and keeps nothing; the expected `hot_child "B:24"` request can never be
built (and `mr-sitting` would never write it: W1 ST-PLAN-15/§4.3 item 3, key letters distinct). A Sonnet builder
writing the fixture as stated gets a red row that cannot turn green, or "fixes" check 4 to make it pass.
Fix, row w2_hot_brought_request Setup and Expected, old: "a hand-back answering it whose Bob key is `key B` and
whose `hot B 24 5 crash` block follows | request `hot_child "B:24"`, `hot_record ["B/24/5=crash"]`,
`first_hot_child ["B"]`, Bob's role value ends `,hot`;" new: "a hand-back answering it whose Bob key is `key K`
and whose `hot K 24 0 educate` block follows (child letter E, free on this card; a fake api: `create` is not run)
| request `hot_child "K:24"`, `hot_record ["K/24/0=educate"]`, `first_hot_child ["K"]`, Bob's role value lists `K`
and ends `,hot`;" (`crash` is letter D, Carol's, which `mr-sitting` refuses, ST-HOT-08, so it is not used.)
FOLLOWUPS: `w2-trace-brought-request-letter` owed-to-build, owning phase W2 build (phase B), RED row
w2_hot_brought_request as fixed (a hand-back with Bob `key B` must instead give W2-HB-04, which the build may add
as a second case).

### I-2 [pre-existing, 64a3ae0] I8's source line does not exist as described: no stdout line begins `` `mr verify MR1_CARD ``, and nine spans contain it (§W2-12 "Closing check", spec L455-456)
Spec: "the words ... of the parentage-form command in Mint's closing checklist (the stdout line beginning
`` `mr verify MR1_CARD `` that K16 prints)". Probe (the real `mr create` stdout of the r2 probe, mr 5c4f5966,
`/scratch/cache/rev-w2-r2/out-E.txt`, the w2_hot_mint_real setup): `grep -c '^`mr verify MR1_CARD'` = 0;
`grep -o '`mr verify MR1_CARD[^`]*`'` = 9 spans (stdout lines 39 92 149 150 215 216 218 224 225); exactly 1 holds
` --hot-record ` (line 224, which begins `  - before the first deposit, check hot child 24/5's parentage ...: `).
Failure: a literal builder finds no line, or (taking "contains") the first span with `"KEY_1" "KEY_2"`, line 215's
`mr verify MR1_CARD --network signet --set-id 044bd629226bd574 --seeds "SEEDS_YOU_HOLD" --keys "KEY_1" "KEY_2"`.
That I8 has no `--hot-record`/`--hot-key`; W1 §7.1 refuses neither (its refusals are --passphrase, no SEEDS pair,
parse error). Probe (mr 5c4f5966 binary of arch-w2-fold-stops; /scratch/cache/rev-w2-r3/emv2.sh): that form with
the parent's seat alone exits 1 ("seat @1 has no key in this run"): I9 `result fail`, W2-C-06 "make no deposit to
this card" for a good child (a wrong result). Where the parent fills every seat it exits 0 and W2-C-05 says "the
phone wallet seed is seed <L>'s child" for a check that never looked at the child (a false PASS, B44). The real
parentage span with the parent's seats alone exits 0, "verify: passed for hot child 24/5's parentage", also when
the parent's role lists a second seed left out of `--seeds` (emv.sh: role creator:B,P,hot; the emergency case). Rows do not catch it: w2_hot_mint_real asks only "one `arg` per seat of key B after
`--keys` and no `KEY_` word", which line 215's form also meets; w2_closing_files uses a fake stdout.
Fix, §W2-12 L455-456, old: "(the stdout line beginning `` `mr verify MR1_CARD `` that K16 prints)" new: "(the one
backquoted span of `create`'s stdout, from a backquote through the next backquote, that begins
`` `mr verify MR1_CARD `` and holds ` --hot-record `: K16's `parentage_step`; the checklist's other
`mr verify MR1_CARD` spans have no `--hot-record` and are never used; none or more than one such span: Mint's card
stands, W2-C-07 shows with `<os error>` = `create printed no single parentage command`, and no I8 is written)".
Row w2_hot_mint_real Expected, old: "the I8 built from that stdout has one `arg` per seat of key B after `--keys`
and no `KEY_` word" new: "the I8 built from that stdout has one `arg` per seat of key B after `--keys`, no `KEY_`
word, the words `--hot-record` `B/24/5` and four `--hot-key` values, and no `--set-id`". Probe run of the
span rule on the real stdout (printed above): 9 spans, 1 with ` --hot-record `, it starts
`` `mr verify MR1_CARD --network signet --seeds "SEEDS_YOU_HOLD" --keys "KEY_1" "KEY_2" --hot-record B/24/5 ``.
The none/several branch re-uses W2-C-07 with a filled `<os error>`: a text choice, architect to confirm.
FOLLOWUPS: `w2-closing-parentage-span` owed-to-build, owning phase W2 build (phase B), RED row w2_hot_mint_real as
fixed (with the line-215 span chosen it fails on `--hot-record`).

### I-3 [pre-existing, 64a3ae0] `<TITLE>` in W2-V-01 … W2-V-07 is never defined, and the phone wallet plate's title needs a letter I2 does not carry (§W2-17 rows W2-V-01..07, spec L594-600; §W2-10)
§W2-17 says "`<…>` filled as named", but no sentence names `<TITLE>`; only rows show `Plate KEEP; DO NOT LOAD`
(w2_verified_no_warning) and `Plate SEED D` (w2_receive_warns). The plate a holder holds is titled by W1 §6 (I3
`title`): root `KEEP; DO NOT LOAD`, key `SEED <L>`, phone wallet `HOT SEED <L>` "with its own letter" (W1 L400;
row ms_sit_plate_order `HOT SEED <letter>`). I2's `hot <L> <len> <i> <word 1>` gives the PARENT's letter (W1 §5:
"`<L>` the parent's letter"); the child's letter is only derivable from `<word 1>`. Failure: hand-back with
`hot B 24 5 crash` and `verified no` on `hot` (the phone wallet plate skipped, ST-PL-10). The natural fill
`HOT SEED B` names a plate that does not exist (the plate reads `HOT SEED D`: `crash` is BIP-39 index 403, letter D, as
the fixture's CHILD B/24/5 says); W2-V-04 then makes the holder type "… checked plate HOT SEED B at their kit and it
matched" about plate HOT SEED D, and W2-V-07 in Receive names the wrong plate. Also `<the keys it covers>` has no
value for `hot` (the deferred nit w2-n-v01-keys-format gives only the root's format).
Fix, §W2-10 L335-336, old: "Text W2-V-01, with three actions:" new: "Text W2-V-01, with three actions. "`<TITLE>` in W2-V-01 … W2-V-07 is the plate's engraved title (W1 §6, I3 `title`): root 1
`KEEP; DO NOT LOAD`; key `<L>` `SEED <L>` (a brought key: its read letter); the phone wallet seed `HOT SEED <C>`,
where `<C>` is the child's own letter, `mr_codec::hotrecord::word_letter(1, <word 1>)` of I2's `hot` line as a
letter A-P, never the `hot` line's `<L>` (the parent's). `<the keys it covers>`: a root `root 1, key <L>, …` (its
grown keys, ascending); a key `key <L>`; the phone wallet `phone wallet seed <C>`." The `phone wallet seed <C>`
fragment is new wording: architect to confirm. (Ends: "… `phone wallet seed <C>`. The actions:") Row w2_verified_no_warning gains a case: "hand-back
`hot B 24 5 crash` with `hot` `verified no`: W2-V-01 `Plate HOT SEED D was not checked in the sitting (phone wallet
seed D). …`, not `HOT SEED B`". Letter check run: `grep -n '^crash$'` of the BIP-39 English list (bitcoin/bips master,
fetched raw) gives line 404, index 403, 403 div 128 = 3 = D, as fixture line `CHILD B/24/5 letter=D word1=crash`.
FOLLOWUPS: `w2-plate-title-fill` owed-to-build, owning phase W2 build (phase A texts, hot case phase B), RED row
w2_verified_no_warning's new hot case.

Gate run of the I-1, I-2, I-3 fix texts applied to a copy (/scratch/cache/rev-w2-r3/patched.md, 4 lines changed):
`scripts/spec-gate-w2.sh patched.md` -> "cites 54, quotes 22, symbols 27, file keys and flags 63, texts 68, trace
rows 48, stops 12, build impact 19; 0 failure(s)".

## Minor
- M-1 [fold 8b442c4] W2-SI-08 (Q1-B) is also a `verify` fallback (§W2-10 "same fallbacks"), with the sit-only lead "Copy the plan file … bring the hand-back file back here"; deferred `w2-m-si05-verify-lead` names W2-SI-05 only. Extend that entry to W2-SI-08. Not re-graded: the command works in the exported folder (fails closed otherwise; not Linux or no mr-sitting, plus a hand-back absent from that folder).
- M-2 [pre-existing] §W2-12 `hot-taken` "(brought seeds' letters are unknown and added by `mr-sitting`)": once a hand-back is read they are known; no row pins that a hot plan with a brought non-parent seed stays current after the read (a builder that adds the read letter makes every such plan stale at once; Mint waits, fails closed). Add to w2_brought_letter_read: "with a phone wallet (Alice, her seed): the plan stays current and `hot-taken` in the rebuilt plan omits K".
- M-3 [pre-existing] §W2-13 "the four first addresses Mint printed" names no stdout line; two carry them (`first receive address of account 0: … (BIP 86), …` and the cheap-wallet checklist line; probe em-out.txt L83, L240), equal, so no wrong address.
- M-4 [pre-existing, c106baf] §W2-6 "A spawn error shows W2-SI-03." does not name the command after its colon; the early-exit case says "the command of W2-SI-04". Say the same.
- M-5 [pre-existing] W2-C-02 "In the sitting, type ready" when `exported_to` is not the folder the sitting runs in (not Linux, the plan copied to another drive as W2-SI-05 says): I8 is not where `sit` reads it; ST-CI-01 then ST-CL-01 again (fails closed; conditions: not Linux, plan copied off `exported_to`, phone wallet).

## Nit
- N-1 [fold 8b442c4] §W2-6 L209's list "W2-SI-02, W2-SI-03, W2-SI-04 and W2-SI-05" omits W2-SI-08 (it shows W2-SI-05's command, so it is covered).
- N-2 [pre-existing] §W2-5 `plan-id` cell parses two ways ("… SHA-256 of the plan's bytes …, followed by the export time"); the fixture paragraph (L765-767) and gate check 9 settle it (recomputed: 2290d2c2).

## Checks run (what holds)
- Create-input table: `sit` (+ closing flags exactly with `hot`), `verify` (one selector, no closing flags), W2-SI-04 quoted form, W2-SI-05/08 `./` form, against W1 §3.1 L79-87: all accepted inputs. I8 words: real mr 5c4f5966 `verify` of the parentage span with the parent's seats only exits 0 ("passed for hot child 24/5's parentage"), also with a second creator seed left out (emv.sh: the emergency-parent case of w2_hot_emergency_parent).
- Spawn script run under bash with a stub in a `PATH` dir holding a space and `=`: `sit` 0 exits with no prompt; `verify` 0 holds with W2-SI-06; env as specified (dash is not installed here; r1 ran dash).
- Fixture plan-id recomputed: `2290d2c2`. BIP-85 path `m/83696968'/39'/0'/<len>'/<index>'` matches BIP-85 L117 (raw text). `crash` -> D, `educate` -> E (BIP-39 list).
- §W2-23 items 1-19 each have a FOLLOWUPS line (18.2 and 18.8 are "unchanged"/"none"); §W2-26 test names all exist at b4cd8744.
- Deferred minors re-graded: none meets C/I (w2-m-si05-verify-lead see M-1).

## Fold accounting
- [fold 8b442c4] (architect Opus 5.5 appendix + coordinator Q1-B substitution, applied by script): 0C/0I/1M/1N.
- [fold 369aa25] (architect Opus 5.5 appendix, r1): 0C/1I (I-1)/0M/0N.
- [pre-existing] (author Opus 5.5, 64a3ae0; c106baf): 0C/2I (I-2, I-3)/4M/1N.

## Design concerns (ungraded)
- I8 is built by scraping `create`'s human checklist text; a structured `api::create` output field for the parentage command would remove I-2's class.

**⚠ r3: 0C/3I/5M/2N** (C / I / M / N = 0 / 3 / 5 / 2)
