architect w2-r3: 2 answered; 0 prior rulings changed
Architect: Claude Opus 5.5 (claude-opus-5-5), 2026-11-17. Spec head 7ea4f72 (rw worktree /scratch/cache/wt-rw-w2-spec); mr 5c4f5966. No STOP: both points are settled by existing vocabulary and source.

## Point 1 (I-2): the none/several branch. Ruling: REPLACE (new text W2-C-08, no action)
Why: re-using W2-C-07 prints false advice. Its body says "put that drive back or make the folder writable, then write it
again", and its action "Write the closing file again" re-scans the same stdout and fails again forever (a printed step that
fails as printed). Nothing about a drive or folder is wrong in this case. At 5c4f5966 the case cannot arise: create.rs
L4227-4236 builds one `Option<String>` parentage step per run, L4645-4648 pushes it once, and hotrun.rs L1326-1335 gives
`None` only without `--hot-record`, which W2 always sends with a `hot` block. So the branch only catches a different mr (a
pin move) or a broken capture. It must fail closed (W2-C-01 stays, no I8) and send the holder to the step that exists:
ST-CL-01's `later` (W1 L1163). Wording reuses W2-C-07's opening, W2-C-01's "phone wallet check", ST-CL-01's "type later"
and W2-C-06's "Make no deposit to this card". This is a tie-break on size: one new row, and no new action.
Exit behaviour: Mint's card stands, no I8 is written, W2-C-01 stays, W2-C-08 shows in place of W2-C-02 with no action, and
steps 5 and 6 behave as for `later` (spec L468-469).

Final texts (these replace the reviewer's I-2 fix where they differ; the transcribed form is in patch.py, cited below):
- §W2-12 L455-456, old: "(the stdout line beginning `` `mr verify MR1_CARD `` that K16 prints)" new: "(the one backquoted
  span of `create`'s stdout, from a backquote through the next backquote, that begins `` `mr verify MR1_CARD `` and holds
  ` --hot-record `: K16's `parentage_step`; the checklist's other `mr verify MR1_CARD` spans have no `--hot-record` and are
  never used; none or more than one such span: Mint's card stands, no I8 is written, W2-C-01 stays and W2-C-08 shows in
  place of W2-C-02, with no action)"
- §W2-17, a new row after W2-C-07: "| W2-C-08 | warning | `Refugium Wallet wrote no closing file: mr's output for this card
  does not hold exactly one phone wallet check command. In the sitting, type later. Make no deposit to this card until a
  phone wallet check passes.` |"
- Row w2_hot_mint_real Expected (L754). The reviewer's new text is kept, and its first clause changes too: that clause
  claims a line beginning `` `mr verify MR1_CARD ``, which the real stdout does not have, so a correct build would fail
  it. Old: "its stdout holds the line beginning `` `mr verify MR1_CARD ``; the I8 built from that stdout has one `arg` per
  seat of key B after `--keys` and no `KEY_` word". New: "its stdout holds exactly one backquoted span beginning
  `` `mr verify MR1_CARD `` that holds ` --hot-record `; the I8 built from that stdout has one `arg` per seat of key B
  after `--keys`, no `KEY_` word, the words `--hot-record` `B/24/5` and four `--hot-key` values, and no `--set-id`"
- Row w2_closing_files Expected (L757). Old: "\"Write the closing file again\" after the folder is writable writes the same
  bytes and shows W2-C-02 |". New: "\"Write the closing file again\" after the folder is writable writes the same bytes
  and shows W2-C-02; a fake api whose stdout holds no span beginning `` `mr verify MR1_CARD `` with ` --hot-record `,
  then one holding two: W2-C-08, no I8 at the closing-in path, W2-C-01 stays, no \"Write the closing file again\" |"
- Owed-to-build line, changed: "FOLLOWUPS: `w2-closing-parentage-span` owed-to-build, owning phase W2 build (phase B), RED
  rows w2_hot_mint_real as fixed (with the line-215 span chosen it fails on `--hot-record`) and w2_closing_files' no-span
  and two-span case (a build that takes the first span, or shows W2-C-07, fails on W2-C-08 or on the I8 file)."
  The RED rows need W2 code and `mr-sitting`, which do not exist yet, so the build runs them. What runs today: the span
  rule on real stdout (evidence below).

## Point 2 (I-3): the hot plate's title and what it covers. Ruling: function CONFIRMED; wording REPLACED
`mr_codec::hotrecord::word_letter` exists with the signature `pub fn word_letter(k: usize, word: &str) -> Result<u8, Error>`
(hotrecord.rs@5c4f5966 L105-113; `pub mod hotrecord;` lib.rs L40). It returns index/128 = 0..15 (seeds.rs L1610-1615), and
`k` only labels the error, so `word_letter(1, <word 1>)` as a letter A-P is right. It is also present at rw's pin 3815bb4e.
The fragment "phone wallet seed <C>" occurs in no source. Existing vocabulary settles the wording without needing a
decision from Brian. mr-sitting's own `verify` (ST-V-02, W1 L1176) names this block `the phone wallet seed (<person>)`,
next to `root <n> (...)` and `key <L> (...)`. W2's root and key forms already drop the person. W1 L380 says "the phone
wallet seed's plate covers `hot`", and W2-C-05 says "the phone wallet seed". The letter is already in the title
(`HOT SEED D`), so repeating it adds nothing. The covers value is therefore `the phone wallet seed`.
The reviewer's new case in the row also cannot be reached. It sits in w2_verified_no_warning, whose plan has key D
(`(root 1, key B, key D)`, L742). `crash` is letter D (fixture w2-hot-vectors.txt L34), and the sitting refuses such a
child (ST-HOT-08, L897): the same class of fault as I-1. The case moves to w2_hot_mint_real's hand-back fixture (Carol on
E, `hot-taken C,E`, L754), which carries `hot B 24 5 crash` legitimately.

Final texts:
- §W2-10 L334-335. Old: "Text W2-V-01, with three actions:". New: "Text W2-V-01, with three actions. `<TITLE>` in W2-V-01
  … W2-V-07 is the plate's engraved title (W1 §6, I3 `title`): root 1 `KEEP; DO NOT LOAD`; key `<L>` `SEED <L>` (a brought
  key: its read letter); the phone wallet seed `HOT SEED <C>`, where `<C>` is the child's own letter,
  `mr_codec::hotrecord::word_letter(1, <word 1>)` of I2's `hot` line as a letter A-P, never the `hot` line's `<L>` (the
  parent's). `<the keys it covers>`: a root `root 1, key <L>, …` (its grown keys, ascending); a key `key <L>`; the phone
  wallet seed `the phone wallet seed`. The actions:"
- Row w2_verified_no_warning Expected (L742). Old: "W2-V-01 `Plate KEEP; DO NOT LOAD … (root 1, key B, key D)` on steps 4,
  5, 6; Mint enabled |". New: "W2-V-01 `Plate KEEP; DO NOT LOAD … (root 1, key B, key D)` on steps 4, 5, 6; Mint enabled;
  the hand-back fixture of w2_hot_mint_real (`hot B 24 5 crash`) with its `hot` block `verified no`: W2-V-01 `Plate HOT
  SEED D was not checked in the sitting (the phone wallet seed). …`, not `HOT SEED B` |"
- Owed-to-build line: the reviewer's `w2-plate-title-fill` line stands as written (phase A texts, hot case phase B, RED
  row w2_verified_no_warning's new hot case).

## Gate run (all three r3 fixes plus these, applied to a scratch copy)
Patcher: /scratch/cache/arch-w2-r3/patch.py (8 whitespace-flexible replacements, each asserted to match exactly once; I-1
is the reviewer's text unchanged). Copy: /scratch/cache/arch-w2-r3/patched.md (22 diff lines against the spec).
`bash scripts/spec-gate-w2.sh /scratch/cache/arch-w2-r3/patched.md` ->
`spec-gate-w2: cites 54, quotes 22, symbols 27, file keys and flags 63, texts 69, trace rows 48, stops 12, build impact 19; 0 failure(s)`
(the unmodified spec gives texts 68, also 0 failures). Plant: the W2-C-08 table row deleted ->
`FAIL text W2-C-08 named but not defined in §W2-17`, 1 failure. The gate does not check whether the text reads well or
whether a row can be reached (its own header, L28-32).


## Evidence log (appended as found)
- mr 5c4f5966 is not an ancestor of mr master (master now 88593072); the spec and gate pin 5c4f5966, so all reads are there.
- Probe binary /scratch/cache/arch-w2-fold-stops/target/debug/mr: `diff -rq` of its mr-src/crates against `git archive 5c4f5966 crates` = only an extra `mr-codec/examples` dir; built from 5c4f5966 sources.
- Real create (reviewer's em.sh setup, signet test seeds of arch-w2-fold-stops/seeds.txt, out to /scratch/cache/arch-w2-r3/create-out.txt): `create exit=0`; `` grep -o '`mr verify MR1_CARD[^`]*`' `` = 14 spans; with ` --hot-record ` = 1 (line 241, starts `` `mr verify MR1_CARD --network signet --seeds "SEEDS_YOU_HOLD" --keys "KEY_1" "KEY_2" --hot-record B/24/5 --hot-key ``); lines beginning `` `mr verify MR1_CARD `` = 0. Confirms I-2's premise.
- Source: mr-codec/src/app/create.rs@5c4f5966 L4227-4236 builds one `parentage` (`Option<String>`) per run; L4645-4648 pushes it once into `checklist`; hotrun.rs L1326-1335 returns `None` when the run has no `--hot-record`. So with W2's `hot_record` always set, a 5c4f5966 `create` prints exactly one such span: none/several only under a different mr (a pin move) or a broken stdout capture. The branch is defensive and must fail closed with true advice.
- `mr_codec::hotrecord::word_letter`: crates/mr-codec/src/hotrecord.rs@5c4f5966 L105-113, `pub fn word_letter(k: usize, word: &str) -> Result<u8, Error>`; `pub mod hotrecord;` lib.rs L40 (no cfg gate). It calls `seeds::word1_letter(0, word)` (seeds.rs L1610-1615: `Ok((*i / 128) as u8)`, so 0..15 = A..P); `k` only labels the error. Same signature at rw's current pin 3815bb4e (L108).
- Vocabulary: W1 ST-V-02 (W1 spec @5c4f5966 L1176) names the hot plate's `<block>` `the phone wallet seed (<person>)` (root `root <n> (...)`, key `key <L> (...)`); W1 L380 "the phone wallet seed's plate covers `hot`"; W2-C-05 "the phone wallet seed is seed <L>'s child". No source says "phone wallet seed <C>"; ST-HOT-04 puts the letter after a colon ("phone wallet seed: child <i> of seed <L> ..., letter <C>").
- I-3 row case: reviewer's `hot B 24 5 crash` sits in row w2_verified_no_warning, whose plan has key D (L742 `(root 1, key B, key D)`); crash is letter D (fixture w2-hot-vectors.txt L34), which ST-HOT-08 refuses (spec L897): the same unreachable-fixture class as I-1. w2_hot_mint_real's hand-back fixture (L754, Carol on E, hot-taken C,E) carries `hot B 24 5 crash` legitimately.

## Essential files
- design/SPEC_w2_mr_gui_sitting.md L330-336, L451-470, L594-617, L742, L753-757
- design/agent-reports/review-w2-spec-r3.md L33-72 (I-2, I-3 fix texts)
- /scratch/cache/arch-w2-r3/patch.py (the exact transcription)
- mr:crates/mr-codec/src/app/create/hotrun.rs@5c4f5966 L1326-1390; mr:crates/mr-codec/src/app/create.rs@5c4f5966 L4227-4236, L4645-4648
- mr:crates/mr-codec/src/hotrecord.rs@5c4f5966 L105-113; mr:design/SPEC_mr_sitting.md@5c4f5966 L380, L1163, L1176

Counts: 2 points answered (I-2 branch replaced; I-3 function confirmed, wording replaced, row setup moved); 0 STOP; 0 prior rulings changed; C/I/M/N found = 0/0/0/0 (corrections to the r3 fix texts, not new spec findings).
