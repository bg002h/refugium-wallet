architect claude-opus-5-5 (Claude Opus 5.5): 4 answered (items 0-3); 0 prior rulings changed

(Persisted by the coordinator from the agent's returned text: the harness blocked the agent's Write. Working notes:
/scratch/cache/architect-w2-letter-table-notes.md. Patch: /scratch/cache/arch-w2-letter-table.patch, base rw
feat/w2-phase-a 38ef72d260b3f79535765afbd96aa8025d136916; touches spec, plan, coverage TSV, TRACE, FOLLOWUPS.md (one
owed-to-build line). Coordinator check: `git apply --cached --check` also clean on a00b6e3.)

## Facts checked by running them
- BIP-39 english.txt from bitcoin/bips (2048 lines, sha256 2f5eed53…dbda); 128-word blocks by awk match the memory's
  16 ranges exactly (A abandon..avocado … P useless..zoo).
- mr's letter read: `entropy[0] >> 4` (mr-codec seeds.rs:744), A = 0.
- mr spec: `?` iff `make existing` (ST-PLAN-17, L260); brought seeds are read first (§8.1 step 2); ST-BR-07 fires
  when the read letter is a plan key's or an earlier brought seed's (L473-474); the hot search takes as taken
  `hot-taken` ∪ plan letters ∪ read letters (L504).
- rw model: a brought seed already holds a provisional letter in `Letters` (menu/seeds.rs:150-205); its pills are
  hidden (mod.rs:2033-2041).

## Item 0 ("I don't know Dave's seed phrase yet", Brian via coordinator): FOLD-READY, option (a)
mr-gui: the question's first radio is W2-S-09 `Not known yet`, the default. The plan then stays as today (`key ?`, a
provisional letter never written to I1, ST-BR-07 the only guard), and W2-S-12 names every letter a clash would hit,
e.g. `Not known yet: if this seed's first word is in block B (Alice's seed) or C (Bob's seed), the sitting stops
before any draw and this plan is made again with that letter.` W2-S-13 names the made-elsewhere seeds a read letter
would force to be remade. No mr change.
Rejected (b), the sitting re-letters around a brought letter: drawn/grown `key <L>` and the root `letters` become
preferences re-checked against ST-PLAN-11/12/15 after the read; grown keys' BIP-85 letter inputs shift mid-session;
I2 letters differ from the plan's, breaking mr-gui's W2-HB-04 check and §W2-9 "Current"; mr-gui must take
hand-back letters into pills, the root mask and the seat map (a second source of truth); made-elsewhere seeds are
still caught only after the sitting; the holder sees letters change between plan and sitting. W1 errata in §4.3, §5,
§8.1-8.2, ST-BR-07 plus a W2 rewrite, to save one re-plan. No FOLLOWUPS line.

## Item 1 (placement, texts, I1): FOLD-READY
In the brought seed's own block, replacing the pills (under W2-S-06): W2-S-08 `Which block holds this seed's first
word?`, 17 radios (W2-S-09, then W2-S-10 `<L>: <first word> to <last word>` for A-P; the radio list is the table),
hint W2-S-11. I1 keeps `key ?`; the answer becomes the seed's letter in `Letters`, so the existing S5-4 refusal
disables it for every other seed. ST-PLAN-17 and `hot-taken` unchanged.
Answering L: a drawn/grown/other not-known-yet brought seed holding L moves by the existing default rule (at 16 seeds
only A remains; a grown seed taking A becomes drawn), with W2-S-14 `Letter moved from C to D: C is Carol's seed's
letter, from its first word.` on moved drawn/grown seeds. Radio L disabled with W2-S-16 when a made-elsewhere seed
holds L; with W2-S-15 when another brought seed's answer is L. So ST-BR-07 cannot fire for true answers.
Wrong answer: a clashing read -> mr-sitting ST-BR-07 before any draw; the holder answers that letter in mr-gui and
re-exports. A non-clashing read replaces the answer (§W2-7), with W2-HB-07 when it is a made-elsewhere seed's
letter. An answer that moves no seed keeps the plan bytes and the hand-back current. Draft keeps `known` (answered
seeds, §W2-15). After a hand-back read the question hides while W2-S-07 shows.
Note for the W1 walk architect: ST-BR-07's tail could say "answer <L> for this seed in mr-gui" (their wording).

## Item 2 (step, rows, TRACE, coverage, texts check): FOLD-READY
New step A9a after A9, before A10 (A10 waits on A9a); GREEN closes `w2-build-20-brought-letter` (build-impact 20).
After A9 because it needs A3's export, A5's hand-back read and A8's draft.
Spec rows `w2_brought_letter_table`, `w2_brought_letter_moves`, `w2_brought_letter_refused`; plan rows
`w2p_brought_answer_lasts`, `w2p_brought_moves_onto_a`; `FILTER A9a … 5`; `EXTEND A9a … 3` (`w2_draft_schema2` gains
`known`; `w2_texts_unique` gains W2-S-08..16, the texts check; `w2_brought_letter_read` asserts the question is gone
after a read, current or stale). TRACE: the three spec rows. Coverage: 29 new lines, 3 re-quoted; line numbers
recomputed with the checker's rule.
Proof (git archive copies of 38ef72d + a reference model): GREEN 8/8 brought rows (/scratch/cache/arch-w2lt-green1.log);
whole refugium-view 747/748, the one failure `w2_sitting_deleted` = "git ls-files failed" (copy is not a git repo)
(/scratch/cache/arch-w2lt-green-all.log); RED stubs: the 5 new rows fail at first assertion, `w2_brought_no_pills` and
`w2p_brought_provisional` still pass (/scratch/cache/arch-w2lt-red.log); plant P1 (refuse instead of move) 4 rows fail
(/scratch/cache/arch-w2lt-p1.log); plant P2 (no made-elsewhere refusal) `_refused` fails (/scratch/cache/arch-w2lt-p2.log).
Not run: the I1 part of `_table` and the three EXTENDs (need A3/A5/A8, absent on 38ef72d).
Build note: draft.rs:240 destructures `CreateModel` exhaustively; the new fields gave E0027 in the copy, so the A9a
GREEN must account for them. mr: no change, no mr FOLLOWUPS line.

## Item 3 (gates): FOLD-READY
Patched static: spec gate `texts 79, trace rows 51, build impact 20; 0 failure(s)`; self-test ok; plan-w2-check
`RESULT ok` (79 rows, 425 coverage lines); code-docs ok; red-proof ok. Built gate vs unpatched: base `RESULT FAIL
(built): 77`, patched 87; the 10 new MISS lines are only A9a FILTER/EXTEND (not built). Lists:
/scratch/cache/arch-w2lt-miss-{base,patched}.txt.

## Findings
- Minor (proposed): `scripts/plan-w2-gate.sh:63` `filters()` (`grep -E '^(FILTER|EXTEND|CHANGE) '`) also matches two
  wrapped prose lines in the plan (L210 "FILTER line (end of…", L525 "FILTER checks against the…"), each giving
  `FAIL … nextest list failed`, on the base too, so the `built` gate can never print `RESULT ok`. Fix (separate fold):
  rewrap those lines, or anchor the grep to `[A-D][0-9]+[a-z]? `.

## Open
- W2-S-08..W2-S-16 are the architect's wording, not yet walked with Brian.

## Essential files
rw (38ef72d + patch) design/SPEC_w2_mr_gui_sitting.md §W2-2 item 4 (L100-135), §W2-7, §W2-15 `known`, §W2-17
W2-S-08..16, §W2-21 `w2_brought_letter_*`; design/PLAN_w2_mr_gui_sitting.md A9a; refugium-view create/mod.rs:847-857,
1910-1940, 2033-2041; menu/seeds.rs:150-205; draft.rs:240-282; reference model
/scratch/cache/arch-w2lt-run/crates/refugium-view/src/create/mod.rs and tests/w2_sitting.rs (new rows at end).
mr design/SPEC_mr_sitting.md L260, L445-475, L504, L1102-1103.

Counts: Critical 0, Important 0, Minor 1, Nit 0; items FOLD-READY 4, STOP 0.
