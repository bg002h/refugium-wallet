**⚠ 6 Important (I-1..I-6), 0 Critical: see below**

# Review r3 (FINAL) of the W2 slim build plan

Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), adversarial. Worktree /scratch/cache/wt-rw-w2-plan, head 23c56ed.
Scope: whole plan + coverage TSV vs spec. Printed commands run as printed where the base allows (see "Runs").

## Findings (appended as found)

### I-1 [fold: not a fold; pre-existing since r1 text] Step D2 cannot turn row `w2_sitting_deleted` green: the row asserts the script absent, the script goes at D3
Location: plan L117 (D2 cell), L118 (D3 cell), L242 (row's RED reason: "git ls-files lists ... the three tests and the script"); spec W2-21 row `w2_sitting_deleted` ("`scripts/sitting-feature-check.sh` absent").
Failure: D2 is the row's GREEN (L117: rows "w2_sitting_deleted", FOLLOWUPS w2-build-02) and lists "src, ui, three tests, `pub mod sitting`, the feature, `build.rs`, `child.rs`, the workspace comment" and not the script. D3 (a step with "gate checks", no rows) deletes `scripts/sitting-feature-check.sh`. Case: the implementer follows D2 exactly -> the row's printed command still fails (the script is in `git ls-files`) so D2's GREEN is not green; or deletes the script at D2 against the table, leaving D3's "and its use go" half-true. Undecided which. Verified: `git ls-files` today lists the script and `cargo metadata --locked` lists feature `sitting` for mr-gui (the RED reason holds for the other parts).
Fix (applied to a scratch copy, static gate green): D2 cell gains ", `scripts/sitting-feature-check.sh`: the row asserts it absent" after "the workspace comment"; D3 cell: "the four sitting steps go (the two `--features sitting` steps and the two `sitting-feature-check` steps; the script itself went at D2)" in place of "the four sitting steps go; `scripts/sitting-feature-check.sh` and its use go".

### I-2 [pre-existing] Leg L16 sits on row `w2_handback_reads` (step A5) but asserts A6's stale rule and Mint gate
Location: plan L409 (L16), coverage TSV lines 84, 179, 180 (tags `L16`); step table L125-126.
Failure: A5's row set is read/refusals/letters/clash; A6 builds "Mint's gate and request, stale rule" (L126) and `w2_stale_on_change`, whose (a) is exactly the window. L16 is "appended to its row's Expected cell by the RED commit that writes the row", so A5's RED writes: "after the rename ... key fields empty, Mint disabled with S4's wait line, no W2-HB-06; then the hand-back kept, Mint enabled". At A5 GREEN nothing may stale a hand-back (A6 owns it), so A5 cannot go green on L16 without building A6's logic; the implementer must either pull A6 forward or drop the leg: undecided. Also the stated RED reason "stub fills no key field" is false for the rename part (at A6 RED the fields are filled).
Fix (scratch copy, static gate green): change L16's Row cell from `w2_handback_reads` to `w2_stale_on_change` and its State-at-RED cell to "fails: stub keeps the key fields filled and Mint enabled in the window". The coverage TSV needs no change (its tags are `L16`, the gate resolves the leg's row; `w2_handback_reads` is still used by other lines).

### I-3 [pre-existing] Where W2 texts live, and who defines phase A's late texts, is undecided; the RED reason of `w2_texts_unique` is false
Location: plan L121 ("texts used by A1"), L123, L196, L235, L361 ("stub module empty"), L128 (A8), L129 (A9); spec W2-23 item 11 ("texts module").
Failure: A1 and A3 already add texts (so at A8 the "module" is not empty and the stated RED reason is false), yet the row at A8 must hold "every id of phases D and A" (L235) including ids first used at A9 (W2-L-01..03, W2-V-07) and by A6/A7 (W2-M-0x, W2-V-0x). Cases: (i) implementer puts each step's texts inline and builds a module only at A8; (ii) each step adds its own and A9's ids are missing at A8 GREEN, so `w2_texts_unique` cannot go green at A8 (plan gives A9 no text duty). Also "phases D" has no ids. Undecided.
Fix (scratch copy, gated): new paragraph "**Texts.**" before "### Phase D" naming the file (existing `create/texts.rs`), the step rule (RED adds the consts with the value "", GREEN fills), A8's RED adds every remaining phase A id, and the phase A id set (all of W2-17 except W2-H-*, W2-C-*, W2-W-*); row cell L361 becomes "a phase A text this RED added with the value `""` differs from its §W2-17 cell". (Exact text in /scratch/cache/r3-fix/fix.py.)

### I-4 [pre-existing] The "changed tests" list cannot come from "one RED run": a RED stub fails no records-class test
Location: plan L432-436 and L451 ("the A1 RED run lists it"); spec W2-26 class rule ("The plan lists each such test by name from a RED run").
Failure: the RED stub leaves today's behaviour (plan L259: "stub gives every seed `make` none"; seat key fields stay editable), so every existing test that types records (`fill_keys` has 22 users in create_menu.rs, plus create_round.rs and save_file.rs, plus mr-gui `type_key`) PASSES at RED. The TSV "committed in the A1 RED commit" therefore holds only the letters class (the six probed) and the records class stays unlisted; at A1 GREEN, when sitting seeds become default and the seat fields read-only, dozens of existing tests fail while "NOT on the tests-that-change list" means STOP (plan L54) and "never edit it to pass". The implementer must improvise how to find and bless them: undecided.
Fix (scratch copy, static gate green): in the class-rule bullet replace the "**The list by name** is the output of one RED run ... is a STOP." sentences by: the list is the TSV committed in the A1 RED commit; no RED stub run can make it; the implementer writes A1's model first as an uncommitted spike, runs both suites once to a file, takes every failing existing test as the list (class `records` or `letters`), restores the tree, commits RED (TSV, helpers, rewrites, stubbed rows), then GREEN; a test failing in the spike run and in neither class is a STOP. L451 reads "the spike run of the class rule above lists it". This relaxes W2-26's "from a RED run" to "from a run of the A1 model before RED": the architect should confirm (the deviation is the spec's own sentence, not the plan's). Exact text: /scratch/cache/r3-fix/fix2.py.

### I-5 [pre-existing] Where row `w2p_pin_sitting_api` gets the spec's plan bytes is undecided; "changes only w2_sitting.rs" forbids the fixture file
Location: plan L280-286 (A2 RED "changes only `crates/refugium-view/tests/w2_sitting.rs`"; GREEN "`plan::parse` of the spec fixture"), L190-195 (fixtures written "once by a helper" at no named step), gate `in_steps A3` fixture check.
Failure: `plan-example.txt` is a copy of the spec's block, not a `handback::write` output, and no step creates it before A3. The A2 row parses "the spec fixture": inline constant, the file, or the spec text? Three readings, only one matches "changes only w2_sitting.rs" (inline), and it gives A3 a second copy that the gate's equality check (A3) never sees.
Fix (scratch copy, gated): "the RED commit changes only `.../w2_sitting.rs` and adds the fixture `tests/fixtures/w2/plan-example.txt` (a copy of the spec's block, which the row reads with `include_str!`; A3 keeps it)". The gate's A3 check then covers the A2 copy.

### I-6 [pre-existing, spec] `<what differs>` of W2-HB-04 and W2-L-02 has no decided fill; leg L5 pins keywords the spec never defines
Location: spec §W2-17 W2-HB-04 (L615) and W2-L-02 (L632); plan L398 (L5: each case "holds `root`, `letters`, `key`, `record` or `hot`"), L402 (L9: "W2-L-02").
Failure: W2-7 item 4 says "naming the first of ..." but defines no words, W2-L-02's fill is not even named ("a difference"), and `w2_texts_unique` makes each text equal its cell. The implementer must invent a wording (the plan's own STOP rule, L51: "a wording"), so A5 and A9 stop at the first W2-HB-04 / W2-L-02. L5's keywords are the plan's invention and only hold if the fill words happen to contain them.
Fix: needs the architect's ruling on the words (a product wording). Proposal, applied to a scratch spec and gated green (spec gate: texts 70, 0 failures): W2-HB-04 gains "(`<what differs>`: the first that differs in §W2-7 item 4's order, as `the root block`, `the letters of root 1`, `the number of keys`, `key <L>'s person`, `key <L>'s role`, `key <L>'s letter`, `key <L>'s record seats` or `a hot block`)"; W2-L-02 gains "(`<what differs>`: `the set id` or `a card string`)". These contain L5's keywords `root`, `letters`, `key`, `record`, `hot`. Any other wording is the architect's to pick.

## Minors and Nits (one line each)
- M-1 plan L406 (L14): "change a name that alters the plan (a person's role)" reads as a rename; a rename keeps the plan bytes (spec W2-9), so the leg would see no new file. Say "change a person's role (this alters the plan)". [pre-existing]
- M-2 plan L409 (L16): the read with no path result opens the window (spec W2-9); the leg does not say the test delivers the anchor result before it asserts "key fields filled". [fold eb08375, Sonnet medium]
- M-3 coverage tags `GATE:changed-tests` and `GATE:trace-file`: plan-w2-gate.sh has no check for the changed-tests TSV, and the TRACE row check runs only when `TRACE` is set; the tags promise more than the script checks.
- M-4 plan L143-153, L155-159: no command is printed for finding "the first mr master commit that holds" `plan`, `closing`, `verify_code`; the implementer picks one (e.g. `git log -S`); it fails closed (the A2 RED/GREEN rows).
- M-5 plan L245-247: the prose "`git grep` ... finds nothing outside `design/`" also matches `scripts/plan-w2-gate.sh:106` (its own pattern literal); the gate's own grep is restricted to `crates` and `Cargo.toml`, so it is fine; widen the sentence ("under `crates` and `Cargo.toml`").
- N-1 spec W2-14 cites ci.yml L252/L255/L377/L378 at b4cd8744; the file now has them at 254/257/379/380 (the plan says only "four", so no effect).
- N-2 plan L539-545: a leg row L14 precedes L13 (already filed w2-r1p-n-2); not re-reported otherwise.

## Runs (what I executed)
- Gate on 23c56ed: not rerun (settled). On my scratch copy with I-1..I-6 fixes: `scripts/plan-w2-gate.sh static` -> RESULT ok (static) (spec gate 70 texts, plan-w2-check.py ok, code-docs ok); copies in /scratch/cache/r3-fix/ (plan.md, spec.md, cov.tsv; fix.py and fix2.py reproduce the plan edits).
- Every CHANGE line's `cargo nextest list --locked -p <pkg> --test <tgt> -E 'test(=n1) | ...' --message-format oneline` (rustup cargo 1.92.0, own target dir): create_menu 12 of 12, create_menu_behaviour 3 of 3, create_round 1 of 1, save_file 4 of 4 (log /scratch/cache/r3-list.log). FILTER/EXTEND lines name tests that do not exist yet (no step built): not runnable; the gate's `built` mode owns them.
- The printed row command shape `cargo nextest run --locked -p <pkg> --test <tgt> -E 'test(=a) | test(=b)' -j 8` run on two existing save_file tests: 2 passed. `nix develop .# -c cargo --version` works here (1.92.0).
- D1's RED reasons: `cargo metadata --locked` lists mr-gui feature `sitting`; `git ls-files crates/mr-gui` lists the six src/sitting files, the three tests and `ui/sitting.slint` (and `scripts/sitting-feature-check.sh` exists): the RED holds; I-1 concerns its GREEN.
- A8 claim "exactly these four fail": with `SCHEMA` 1 -> 2 alone on a scratch worktree, save_file + create_round: 3 failed (`slp1_draft_roundtrip`, `slp1_draft_schema_refusals`, `slp1_t14_no_create_draft`), 299 passed; the fourth (`slp1_draft_fields_accounted`) fails once `sitting` is added, as STOP-P5 says: consistent.
- mr master (checkout of mnemonic-refugium) has `sitting/{handback,mod,text}.rs` only: `plan`, `closing` and `verify_code` are absent, so A2 GREEN and every later step are blocked as the plan says; A2 RED (already run by the coordinator) not rerun. `mr_codec::tip::anchor(Network::Signet)` returns height 0, time 1598918400 at 3815bb4 and 5c4f5966.
- Advice lens: W2-X-01/X-05 hold none of may/maybe/might/could (whole words, grep: 0); W2-X-05's remedy ("change that lock at step 3 and press Mint again: the plan holds no lock, so the hand-back still fits") is consistent with spec W2-9 (a lock value keeps the plan bytes).
- Deferred minors in touched text: w2-r2p-m-2/m-3 and w2-r1p-* not re-graded upward (no new concrete failure). 

## Fold accounting
- From fold eb08375 (Claude Sonnet 5.5, medium): I-2 (L16 on the wrong row/step), M-2. From fold 23c56ed (Claude Opus 5.5, transcription of r2's text): none. Pre-existing (b641a38 or spec): I-1, I-3, I-4, I-5, I-6, M-1, M-3, M-4, M-5, N-1, N-2.
- Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5).

C / I / M / N: 0 / 6 / 5 / 2
