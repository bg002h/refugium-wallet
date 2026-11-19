**⚠ r1: 0C/7I/6M/5N**

# Review r1: W2 slim build plan (refugium-wallet, plan/w2-mr-gui-sitting @ cfdba7c)

Reviewer: Claude Opus 5.5 (claude-opus-5-5). Scope: `git diff 4d3d21a..HEAD` of the plan, coverage TSV,
spec errata, FOLLOWUPS, plan-w2-gate.sh, plan-w2-check.py. Read-only; this file is the only edit.

## Findings (appended as found)

### I-1 [fold 25d8736] STOP-P2 (a) has no spec erratum; the spec's "(the step is then today's step 4)" still contradicts it, and the plan says the spec wins

- Location: spec `design/SPEC_w2_mr_gui_sitting.md:77-78` ("... are not shown when no seed is a sitting
  seed (the step is then today's step 4)."), its row `w2_page_all_records` (spec :736, Expected ends
  "(today's step 4)"), and coverage TSV line 33 (spec line 77, tag `w2_page_all_records`); against plan
  :65-71 (STOP-P2 ruled (a): W2-P-01 and W2-P-02 always) and plan :8 ("Where plan and spec disagree the
  spec wins and the plan is the defect").
- Failure: with every seed W2-S-00 the spec says the step "is then today's step 4", whose title text is Q3
  and closing paragraph Q1; the plan's row `w2p_page_texts` asserts W2-P-01 and W2-P-02. A Sonnet
  implementer who follows plan :8 literally builds Q3/Q1 for the all-records page (and then
  `w2p_page_texts` cannot go GREEN), or STOPs. The ruling is against frozen spec text and has no erratum
  (memory rule: a ruling against frozen spec text gets its erratum; STOP-P3 got one, STOP-P2 did not).
  Grade: Important (an unmet rule, and the precedence rule makes the ruling unenforceable as written).
- Fix (three edits; line count unchanged so every coverage line number stays valid; run: the static gate
  on the edited copies prints `RESULT ok (static)` and the spec gate `0 failure(s)`):
  1. spec :78, old (occurs once):
     `not shown when no seed is a sitting seed (the step is then today's step 4).`
     new:
     `not shown when no seed is a sitting seed (today's step 4's sections; W2-P-01 and W2-P-02 stay).`
  2. spec :736 (row `w2_page_all_records`), old (occurs once):
     `` `Each seat's key` (today's step 4) | ``
     new:
     `` `Each seat's key` (today's step 4's sections) | ``
  3. coverage TSV line 33, old (occurs once; tab-separated):
     `77<TAB>W2-1<TAB>are not shown when no seed is a sitting seed (the step is then today's step 4).<TAB>w2_page_all_records`
     new:
     `77<TAB>W2-1<TAB>are not shown when no seed is a sitting seed (today's step 4's sections; W2-P-01 and W2-P-02 stay).<TAB>w2_page_all_records,w2p_page_texts`
  The erratum lands in the plan's fold commit, as STOP-P3's did (STOP-P4 (a) is about the shipped specs'
  errata E-W2-n, not this spec).

### I-2 [fold 19241b0; the pending-window gap pre-exists in the merged spec] "Current" is undecided between a change and the next path line result, and the erratum's "(the node has not been Synced since they last changed)" is false in that window

- Location: spec :162-166 (erratum: seat paths are "the result of step 3's path line call for steps 1 and 2
  as they are or, when there is none (the node has not been Synced since they last changed), the same call
  with mr's signet anchor ... made by mr-gui for Export and for §W2-9 \"Current\""); spec :333-339 (§W2-9
  Current: "the plan mr-gui would export now ... equals the exported plan's bytes"); spec row
  `w2_stale_on_change` (:759, "(a) rename Alice -> hand-back kept, Mint enabled"); plan :145-147 (the
  anchor call runs "at Export and when \"Current\" needs the paths"); plan leg L16.
- Failure (case table, inputs -> decided output):
  | node | path result for the inputs as they are | Current | decided? |
  |---|---|---|---|
  | Synced | step 3's, Paths | plan from it == exported bytes | yes (:162) |
  | not Synced | none; anchor call done | plan from the anchor call | yes (:163-165, L16) |
  | not Synced | none; anchor call running | ? | no |
  | Synced | none: dropped by a change (any rename or role tick runs `changed(true)`, which sets `path = None`, `crates/refugium-view/src/create/mod.rs:796-800`), the re-call not yet back | ? and which call (step 3's or the anchor's)? | no: the parenthetical says "none" means "not Synced since they changed", which is false here |
  Every rename hits rows 3-4. `w2_stale_on_change` (a) asserts "hand-back kept, Mint enabled" right
  after the rename, when the model holds no path result. A Sonnet implementer must choose: (i) treat
  "no result" as stale (key fields empty, W2-HB-06 "The plan changed after it was exported, so the
  hand-back no longer fits it. Export the plan again and run a new sitting." shown after a mere rename:
  a wrong card telling the holder to run a new sitting), (ii) keep the last verdict, or (iii) make the
  anchor call even with a Synced node. Each gives a different screen and a different test.
- Fix: needs a choice (do not pick here). Options, each to be written into spec §W2-9 "Current" and plan
  "Test seams" (:144-147), with `w2_stale_on_change` (a) and L16 naming the window:
  (A) While no path result exists for the inputs as they are (step 3's call or the anchor call running),
      the hand-back keeps its last verdict (key fields, W2-HB-06 and Mint as before the change); the
      verdict is recomputed when the result arrives. (Mint pressed in the window sends the old keys; mr's
      own path check at Mint refuses a record at a wrong path.)
  (B) In that window the hand-back counts as not current but W2-HB-06 is not shown: key fields empty,
      Mint's reason S4's path wait line; the verdict is recomputed when the result arrives.
  With either, replace the erratum's parenthetical at spec :163 "(the node has not been Synced since they
  last changed)" by "(the node is not Synced, or step 3's call since they last changed has not come
  back)", which is what "when there is none" already decides for Export (the anchor call), so Export in the
  window stays decided (narrowing it to "the node is not Synced" would leave Export with a Synced node and
  a pending call undecided: the fold narrowed refusal 1 to "a code 1 or 2 result", which a pending call is
  not).

  The parenthetical edit also changes coverage TSV line 83's quote: old (once) `when there is none (the
  node has not been Synced since they last changed), the same call` -> new `when there is none (the node
  is not Synced, or step 3's call since they last changed has not come back), the same call`. Run: both edits applied to copies of the spec and TSV (with I-1's), the
  static gate prints `RESULT ok (static)`.

### I-3 [pre-existing/b641a38] A2's RED cannot meet the plan's RED rule: the E0432 in the shared `w2_sitting` target fails every D1 and A1 row too

- Location: plan :97-100 ("A RED commit shows every row of its FILTER line failing for the stated reason and
  nothing else newly failing"), :186-188, :255-262 (A2's RED is `E0432`), FILTER A2 :518 (target
  `w2_sitting`, which also holds D1's and A1's 20 rows; `plan-w2-check.py` pins every non-gui row to that
  target, so the row cannot move to its own target without a script change).
- Failure (run): a copy of HEAD with `crates/refugium-view/tests/w2_sitting.rs` holding
  `use mr_codec::sitting::plan;`, `w2_sitting_deleted` and `w2p_pin_sitting_api`; the plan's printed row
  command `nix develop .# -c cargo nextest run --locked -p refugium-view --test w2_sitting -E
  'test(=w2p_pin_sitting_api)' -j 8` exits 101 with `error[E0432]: unresolved import \`mr_codec::sitting\``
  (`could not find \`sitting\` in \`mr_codec\``: at rw's pin 3815bb4e the whole `sitting` module is absent,
  not only `plan`) and `could not compile \`refugium-view\` (test "w2_sitting")`. Every D1 and A1 row in
  that target is then "newly failing" (it no longer builds), which the rule forbids; a Sonnet implementer
  must choose between breaking the rule, moving the row (gate FAIL) or STOPping.
- Fix (plan :255, old, occurs once):
  `Row of A2 (RED is the compile error \`E0432\` on \`mr_codec::sitting::plan\` at the old pin, never an assertion;`
  new:
  `Row of A2 (RED is the compile error \`E0432\`, \`unresolved import \`mr_codec::sitting\`\`, at the old pin, never an`
  `assertion; the RED commit changes only \`crates/refugium-view/tests/w2_sitting.rs\`, so the whole \`w2_sitting\``
  `target, the D1 and A1 rows included, does not build at RED: that is this RED's one exemption from "nothing else`
  `newly failing", and the RED run is the row's printed command, whose log holds \`error[E0432]\`;`
  (run: the printed command, as above, rc 101 with that error; log
  `/scratch/cache/review-w2-plan-r1/a2-red.log`.)

### I-4 [pre-existing/b641a38] "stubs with `unimplemented!()` bodies" contradicts the plan's own RED reasons; the implementer must choose the stub

- Location: plan :11-13 ("each step is a RED commit (stubs with `unimplemented!()` bodies, ...)") against
  plan :185-188 ("The reason each RED fails on the stub is the row's first assertion: the stub returns no
  heading, no text, no file or an empty request, so the row fails at that assertion") and the "RED fails
  because" cells (e.g. :270 "stub writes a file in every case and shows no W2-X-05", :298 "stub accepts all
  four", :325 "stub spawns with `sit`", :334 "stub loads").
- Failure: an `unimplemented!()` body panics; it returns nothing, writes nothing, accepts nothing. Every
  RED then fails at the panic `not implemented`, never at the row's first assertion and never for the
  stated reason, so no RED shows its assertion can fail (RULES: "RED rows seen to fail"; a gate that
  cannot fail is blocking). A Sonnet implementer must choose between the two sentences.
- Fix (plan :12, old, occurs once):
  `RED commit (stubs with \`unimplemented!()\` bodies, the tests, the rewrites of the existing tests the step`
  new:
  `RED commit (stubs whose bodies return an empty value: no text, no file, \`None\`, \`false\`, an empty request;`
  `where a row's "RED fails because" cell names another stub behaviour the stub does that; never \`unimplemented!()\`,`
  `whose panic is not a row's stated reason; the tests, the rewrites of the existing tests the step`

### I-5 [pre-existing/b641a38] The pin move breaks an existing test the plan says "stays green"; it is on no tests-that-change list

- Location: plan :135-138 ("`CreateRequest` gains a field with a `Default` ... so no literal changes; the
  existing row at `crates/refugium-view/tests/create_round.rs:5082` ... is the guard and stays green");
  "Tests that change" :383-408 (no A2 entry); FILTER block (no `CHANGE A2`).
- Failure (run): `create_request_fields_exhaustive` (create_round.rs:5081) destructures `CreateRequest`
  with no `..` (its comment: "A new field fails to compile"). A copy of HEAD with the pin moved to mr
  5c4f5966 (the first rev with `root_record`, K20):
  `nix develop .# -c cargo nextest run -p refugium-view --test create_round --no-run` -> rc 101,
  `error[E0027]: pattern does not mention field \`root_record\``, `could not compile \`refugium-view\` (test
  "create_round")`. The whole `create_round` target (125 tests) stops building at A2's GREEN; by plan :52 ("An
  existing test NOT on the tests-that-change list fails at a GREEN: never edit it to pass") a Sonnet
  implementer must STOP, or edit an unlisted test.
- Fix (three plan edits; run: all three applied to a copy of the plan, with I-1's and I-2's spec/TSV
  edits, the static gate prints `RESULT ok (static)`; the test edit below applied at the 5c4f5966 pin:
  `nix develop .# -c cargo nextest run -p refugium-view --test create_round -E
  'test(=create_request_fields_exhaustive)' -j 8` -> `1 passed`):
  1. plan :136-138, old (occurs once):
     ```
     `Default`, and rw builds it from `CreateRequest::default()` (`create/run.rs:153`), so no literal changes; the
     existing row at `crates/refugium-view/tests/create_round.rs:5082` (every unset field equals the default) is the
     guard and stays green.
     ```
     new:
     ```
     `Default`, and rw builds it from `CreateRequest::default()` (`create/run.rs:153`), so no request literal changes.
     But `create_request_fields_exhaustive` (`crates/refugium-view/tests/create_round.rs:5081`) destructures
     `CreateRequest` with no `..` ("A new field fails to compile"): at the new pin its target fails with `E0027`
     (pattern does not mention field `root_record`). A2's GREEN commit, with the pin, adds `root_record` to that
     pattern and `assert_eq!(*root_record, d.root_record, "{case}");` to its asserts (line CHANGE A2; the one rewrite
     not in a RED commit, since the field does not exist at the old pin). Every later pin move does the same for each
     field it adds.
     ```
  2. after the line `FILTER A2 refugium-view w2_sitting 1 w2p_pin_sitting_api` add the line
     `CHANGE A2 refugium-view create_round 1 create_request_fields_exhaustive`
  3. before the line starting `- Rewritten at A8: \`crates/refugium-view/tests/save_file.rs\`, four tests` add:
     ```
     - Rewritten at A2's GREEN (with the pin): `crates/refugium-view/tests/create_round.rs`,
       `create_request_fields_exhaustive` (its exhaustive `CreateRequest` pattern gains `root_record`; see "Pin step A2").
     ```

### I-6 [pre-existing/b641a38] Phase B needs mr W1 18.x through rw's mr-codec pin, but the plan (and spec) plan only one pin move

- Location: plan step table :120-121 (B1 waits on "W1 18.1, 18.7", B2 on "W1 18.3-18.6"), "Pin step A2"
  :132-138 (the pin moves to "the first mr master commit that holds" `plan`, `closing`, `verify_code`);
  spec :52-55 and W2-23 item 1 (one pin move); gate `built` checks the pin only with A2 in STEPS.
- Failure: W1 18.1 is mr work ("SPEC_mr_sitting §4.2 grammar ... and the unbuilt I1 parser with it",
  FOLLOWUPS `w2-build-18-1-w1-plan-grammar`); B1's `w2_hot_plan_block` writes the `hot` block with
  `plan::write` and B1's `w2_hot_emergency_parent` checks `plan::parse`. If W1 item 1 lands before 18.1,
  A2's pin cannot write or parse the B1 grammar, so B1's GREEN needs a second pin move that no step,
  rule, gate check or FOLLOWUPS line names. A Sonnet implementer must decide whether, when and to which
  rev to pin (or STOP as "W1 has not shipped", though it has, on mr master).
- Fix (plan, old, occurs once: the heading line
  `## Test seams (decided; nothing reaches a real node, terminal, clipboard or network by accident)`;
  insert before it this paragraph and a blank line; run: applied to a copy of the plan with the fixes
  above, the static gate prints `RESULT ok (static)`):
  ```
  **Pin at B1 and B2.** B1 waits on W1 18.1 (the I1 grammar and parser with `hot`) and B2 on W1 18.3-18.6, all mr
  work. When the rev pinned at A2 does not hold them, B1's RED commit moves the pin to the first mr master commit that
  holds 18.1, and B2's RED commit to the first that holds 18.3-18.6, by A2's rules (40-hex rev, never a branch;
  `Cargo.lock`; the miniscript `[patch.crates-io]` equal to mr's; `create_request_fields_exhaustive` gains each new
  `CreateRequest` field); the gate's `built` mode checks the rev with `STEPS` naming `A2` and the step.
  ```

### I-7 [fold 19241b0] Export with step 3's gate off is no longer decided: the fold narrowed refusal 1 to "a code 1 or 2 result", and with the gate off no call is made

- Location: spec :177-178 (refusal 1: "mr gives no seat paths (a code 1 or 2 result, `PathLine::Other`, K10)");
  before the fold it read "step 3's path line shows no paths (node not Synced, or a code 1 or 2 result)",
  which covered it. Code: `path_call` returns `None` when `step3_gate_off()` is some
  (`crates/refugium-view/src/create/mod.rs:3242-3244`), and the gate goes off at step 4 on its own: "A date
  can start to refuse while step 4 or 5 is open (the clock passes it)" (mod.rs:3457-3460). The anchor call
  is "the same call", so it is not made either.
- Failure: Build my own, a Secondary heir date that the clock passes while step 4 is open; press Export. No
  path result exists, no call is made, so refusal 1's condition ("a code 1 or 2 result") is false, refusal
  2 and 3 do not apply, and there are no seat paths to write. The spec decides nothing: a Sonnet
  implementer must choose between exporting nothing silently, W2-X-01 with no lead, W2-X-01 with the
  gate's reason, or a new text. `w2_export_refusals` and L1 test only code 1/2 results.
- Fix: needs a choice (wording). Options:
  (a) refusal 1 covers it with W2-X-01 and the gate's reason (the line step 3's path line already shows,
      `PathLine::Waiting(r)`). Spec :178, old (occurs once):
      `   that result's lead lines (\`Shown::lead\`: mr's failure lines, or S4's usage-error text);`
      new (one line, so no coverage line number moves):
      `   that result's lead lines (\`Shown::lead\`: mr's failure lines, or S4's usage-error text); with step 3's gate off (S4-9: no call is made), the gate's reason in their place;`
      and add to L1 (plan :366) a third case: "then step 3's gate off (a Secondary heir date passed by the
      clock): W2-X-01 then the gate's reason, no file". Run: the spec edit applied to a copy with the fixes
      above, the static gate prints `RESULT ok (static)`.
  (b) a new warning text for the gate-off case (a wording ruling).

Advice-lens addendum to I-2: W2-X-05's own remedy ("change that lock at step 3 and press Mint again: the plan
holds no lock, so the hand-back still fits") runs `changed(true)` (a step-3 edit), which drops the path
result; under reading (i) of I-2 the holder who follows W2-X-05 literally is next shown W2-HB-06 "Export
the plan again and run a new sitting", the opposite card. Option (A) or (B) of I-2 closes this too.

## Minor (one line each)

- M-1 [fold 19241b0] After an export with no Synced node, a later Synced step-3 call with no paths (`PathLine::Other`: mr's tip check refuses, or a lock value mr refuses) leaves no plan to compare, so the hand-back goes stale and W2-HB-06 says "The plan changed ... run a new sitting" though the plan did not change; fails closed (Mint waits); needs two unusual conditions (unsynced export, then a refused Synced call).
- M-2 [pre-existing/b641a38] Between A1's and A8's GREEN the draft is still schema 1 with no `sitting`, so a holder testing milestone M1 (plan :32-37) who saves and reloads gets every seed W2-S-00; the M1 note to Brian should say step 4's choices are saved from A8.
- M-3 [pre-existing/b641a38] `plan-w2-gate.sh built` defaults STEPS to every step, so it FAILs at D5 and A10 (later rows absent); the plan prints no per-phase `built` command with its STEPS value (fails closed).
- M-4 [pre-existing/b641a38] Gate D4 check (`plan-w2-gate.sh` :108-116) skips any `w14s4-*` entry whose block holds "mr " (case-insensitive), so a Sitting-only entry mentioning mr passes unchecked, while plan :221 says every such entry is checked.
- M-5 [pre-existing/b641a38] Gate header :9-10 and plan :26-27 say `built` checks "no file outside this repository"; the code checks only `^docs/manual` (the other half is vacuous for a git diff).
- M-6 [pre-existing/b641a38] Plan :99 prints the RED run as `cargo nextest run --locked ... --no-fail-fast -j 8` with a literal `...`; not runnable as printed (the row command at :182 is).

## Nit (one line each)

- N-1 Plan :502 "`develop .#xvfb`" lacks `nix --extra-experimental-features 'nix-command flakes'` (CI-only job).
- N-2 Legs table lists L14 before L13 (:378-379).
- N-3 L13's "Decisive expected output" holds "(ST-HOT-02 may change it)"; the decisive value is `hot_child "B:12"`.
- N-4 The full-gate list omits the regtest job's `test-regtest` clippy and the two "No ... enables test-regtest" checks (ci.yml:469-473); covered only by "green CI on the head".
- N-5 Plan :132 says mr 5c4f5966 "holds `sitting::handback`" while rw's pin 3815bb4e has no `sitting` module at all, so A2's RED names `mr_codec::sitting` (I-3's fix text uses the real message).

## Checks run (evidence)

- Static gate on HEAD (controller's, not re-spent) and `red-proof` on HEAD: `RESULT ok (red-proof)`, 5 of 5 plants caught.
- Every fix above applied cumulatively to copies of the plan, spec and TSV under `/scratch/cache/review-w2-plan-r1/`: static gate `RESULT ok (static)` after each; spec gate 0 failure(s).
- A2 RED probe (own CARGO_TARGET_DIR, `nix develop .#`): E0432 on `mr_codec::sitting`, whole `w2_sitting` target unbuilt.
- Pin probe at mr 5c4f5966: `create_round` target E0027 on `root_record`; with I-5's edit the test passes.
- Probe log `/scratch/cache/rw-w2-plan-logs/exp-letters.txt`: 615 run, 6 failed, the six named (plan :416-419 confirmed).
- External facts: signet genesis `nTime` 1598918400 (Core `src/kernel/chainparams.cpp`, `CreateGenesisBlock(1598918400, 52613770, 0x1e0377ae, 1, 50 * COIN)`), mr `tip::anchor(Signet)` = (0, 1598918400) at 5c4f5966; SLIP-44 coin type 1 "Testnet (all coins)" for the `1h` step.
- Steps confirmed: locks live at step 3 ("Refuges"), Mint is step 5 (`BMO_STEP_TITLES`), so W2-X-05's step numbers are right.
- A8's four `save_file.rs` tests read schema 1/2 as the plan says (save_file.rs:1976, 2194, 2403).
- No secret-handling defect found.

## Provenance

r1 is the first round. Of the 7 Important: 1 from fold 25d8736 (Claude Sonnet 5.5, claude-sonnet-5-5,
effort high: I-1); 2 from fold 19241b0 (controller transcription of the Opus architect's patch: I-2,
I-7); 4 pre-existing in b641a38 (Claude Sonnet 5.5 plan author: I-3, I-4, I-5, I-6). Minor: 1 from
19241b0 (M-1), 5 pre-existing. Nits: all pre-existing.

Design concern (ungraded): the anchor call builds the shapes file at height 0, so a "Blocks after Mint"
lock is `after(N)` there and `after(tip + N)` at Mint (run.rs:157-163, path.rs:577); seat paths are
tip-independent per mr today, but any future mr check on lock values before `seat_keys` would make the two
calls diverge.

C / I / M / N: 0 / 7 / 6 / 5
