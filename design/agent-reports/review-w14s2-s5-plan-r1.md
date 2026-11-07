**⚠** r1: 0C/6I/7M/3N

# Review r1: S5 slim plan (refugium-wallet PR 76, head 7fd6497)

Reviewer: independent adversarial, round r1. Scope: `git diff origin/main..HEAD -- design/PLAN_w14s2_s5.md design/PLAN_w14s2_s5-coverage.tsv scripts/plan-w14s2-s5-check.py scripts/plan-w14s2-s5-gate.sh`.

## Findings (appended as found)

### Verified (machine) before findings
- Gate `static` on head 7fd6497 (outside the devShell, OUT in my scratch): 0 failures.
- S0 dry run: E1 to E6 applied to a `git archive` copy exactly as the S0 table words them (E4 wrapped over spec lines 345-347, E5 on line 244 alone, E6 before "- No spec text affected:"); checker `--want-post-edits` on the copy: 0 failures (coverage lines unmoved); `scripts/s5-spec-gate.sh <dry spec>` from the worktree: "cites 25, W 10, U 5, mr rows 6, gui-cmds 6, cmd rows 11, failures 0" (it also finds the two E1/E2 tests).
- `scripts/s4-spec-gate.sh` on head: "cites 26, W 16, U 12, mr rows 34, failures 0".
- The gate's SIGNER string equals spec S5-7's text (whitespace-folded).
- BIP-39 (raw english.txt + bip-0039.mediawiki): index 0 abandon, 128 avoid, 255 cable (B = avoid..cable), 2048 words; CS = ENT/32, so 23 words leave 3 entropy bits in word 24: 8 candidates, 3 flips. 2048/16 = 128 = 2^7: 7 flips. Plan's step M and row texts agree.
- Coldcard: master ChangeLog.md's July 2026 advisory names "6.6.0 (Edge Mk/Q)", and History-Mk.md covers "Mk4 and Mk5"; 6.6.1X / 6.6.1QX themselves are Brian's settled text (not re-litigated).
- `mnemonic` 0.106.0: `convert --network` accepts mainnet, testnet, signet, regtest; the S5-7 record command run as printed with a 24-word signet test phrase (bacon x 24) on signet, testnet, regtest (coin 1) and mainnet (coin 0) prints one `[fp/270028h/<c>h/0h]tpub…`/`xpub…` record, exit 0 (testnet/regtest legs are runnable as the plan words them).
- Gate `build` via the printed `nix develop .# -c env … scripts/plan-w14s2-s5-gate.sh build` (own CARGO_TARGET_DIR /scratch/cache/w14s2-s5-plan-r1-review/target): see below.

- Gate `build` (printed form, own target): "ok mr-codec pin 93643997…", "FAIL filter G1..G6 lists 0 of N" (6 failures, as expected unbuilt), "ok CHANGE tests of create_menu: 7/7 listed", "ok … create_menu_behaviour: 1/1", both list-count red proofs ok. `red G1` on head: "FAIL RED G1: expected '3 tests run: 0 passed, 3 failed'" (fails closed with no rows). Devshell `cargo --version` = 1.92.0 = rust-toolchain.toml.

## Critical

None.

## Important

### I-1 RED reason "panic not implemented" is impossible for G1, G2, G3 and G6 without breaking unrelated tests (PLAN L155-157, L220 `s5_role_seeds` "RED: panic "not implemented"", L52-56)
The plan says every row's RED is "from the `unimplemented!()` stub of the group's items (panic "not implemented") unless stated", and G1's `s5_role_seeds` states it outright. But the G1, G2, G3 and G6 rows assert on items that exist today: `build_seeds`, `seed_title`, `seat_seeds`, `set_seed_letter`, `seed_letter_refusal`, `seed_letter_help` (create/mod.rs:1717, 1735), the template, the request, S4-6 item 10 (`checks.rs:351` already calls `seeds()`), and for G6 the Slint page (`seed_blocks()` create_round.rs:1507). There is no new public item for those rows to call, so the only way to get "not implemented" is to stub an existing item. `seeds()` alone feeds 50 `seed(…)` uses across example(), m15d(), hc_*(), s4p_key_fields_after_change, s4p_inherited_texts, s2_*, s4_shapes_file. Each of those would then panic at RED, which breaks "a RED commit must show … nothing else newly failing" (L55-56). A Sonnet implementer either STOPs or ships a RED that fails for a reason other than the one its entry names. `s5p_no_bitbox_line` (G5) is a pure absence assertion. Read through today's `seat_blocks(node)` (mod.rs:2897), it PASSES at RED, so `red G5` prints "4 tests run: 1 passed, 3 failed" and fails, and the plan names no G5 item that row should read.
Fix (replace L155-157's sentence "Every row: RED means … unless stated." with):
"Every row's RED reason: G4 and G5 rows panic "not implemented" from the stubs of the group's new items; `s5p_no_bitbox_line` reads each seat block's lines through the same new item `s5_record_command` reads, so it panics too. G1, G2, G3 and G6 rows fail at their first assertion of S5 behaviour against today's code (`assertion `left == right` failed` or `assertion failed`), and no existing item is stubbed."
Then delete "RED: panic "not implemented"." at the end of the `s5_role_seeds` entry.

### I-2 "nothing else newly failing" has no printed command, and the RED rewrites of CHANGE tests contradict it (PLAN L53-56, L100-101; gate `run_group`)
`red <group>` runs only the group's FILTER (`-E test(=…)`), so no printed command can show the second half of the RED proof. Also, the RED commit includes "the rewrites of existing tests the group changes". A rewritten CHANGE test (for example `s4_templates` at G3, which expects `sortedmulti`) fails at RED by design, so the plan's own rule calls it "newly failing" and the implementer has to decide whether that is allowed.
Fix: after "with the printed command." (L56), add:
"…and, from the worktree root inside the devShell, `cargo nextest run --locked -p refugium-view --test create_menu --no-fail-fast -j 8 > red-<id>-all.txt 2>&1` (G6: `-p mr-gui --test create_menu_behaviour`), then `grep -E '^\s+FAIL \[' red-<id>-all.txt`: every line names one of the group's FILTER rows or a CHANGE test this RED commit rewrites; the build report pastes both."
(Run on head inside the devShell: "Summary … 71 tests run: 71 passed, 0 skipped", rc 0; the grep then prints nothing.)

### I-3 G6 pins two Copy buttons; spec S5-12 says "each Copy button copies its command" (PLAN L313-318)
`s5_seeds_page_on_screen` presses only the first seed's `cat > seed-<L>.txt` Copy and the first seat's record Copy. The view row `s5_make_commands` checks the model's copy text, but the Slint wiring of the other buttons is never pressed: `mnemonic --version`, `final-word`, `cat >>`, `wc -w`, and every seat's record after the first. The likely wiring slip is `cat >>`'s Copy bound to the neighbouring `cat >` text, or seat 2's Copy bound to seat 1's record. Either one passes, and the holder pastes a command that overwrites the 23-word file, or pastes a record whose `/<i>h` is another seat's. S5-E9's Why names exactly that failure.
Fix (replace "pressing the first seed's `cat > seed-<L>.txt` Copy and the first seat's record Copy each puts exactly that drawn line" with):
"pressing each Copy button on the page (the version line's, each of every seed's four, and every seat's record) puts exactly the drawn line beside it on the clipboard"
Add to the Mutant list: "the `cat >>` line's Copy copying `cat > seed-<L>.txt`; seat 2's Copy copying seat 1's record".

### I-4 Sorted shape: "a lock" leaves wait and Not before undistinguished (PLAN L250-252, CASE lines L254-261)
S5-8: sorted only with "no wait and no Not before". The plan has one leg ("a lock unsorts") and one CASE line `lock`. A mutant that unsorts only on a wait (`p.wait().is_some()`) passes when the lock leg uses a wait. A sole two-person Multisig with only a Not before then requests `sortedmulti` with `after()`, and mr refuses it at Mint (S5-M02b, fail closed), so the holder sees an mr refusal for a card the GUI let through. Only one condition is needed (a Not before on a sole Multisig), so this is not Minor.
Fix (replace "a lock unsorts" with):
"a wait alone unsorts; a Not before alone unsorts (two legs)"
and add the mutant "Not before ignored (only a wait unsorts)" to `s5_sorted_shape`. The mutant `locks ignored` also stays. The CASE lines need no change.

### I-5 No row pins S5-9/STOP-3 "the preset entry is unchanged" (coverage line 354 `NOT:unchanged from S4`; PLAN rows G4, G5, G6)
Step 4's seat blocks are shared by both entries: `seats()` → `model.seat_blocks(node)` (create_round.rs:1451-1453; mod.rs:2897 branches on `bmo` inside). Only `seed_blocks()` returns empty for a preset (create_round.rs:1508). Suppose the record command is added to `SeatBlock`, or the four headings, the explanation and the signer line are added to `create.slint`'s step 4 without the existing `bmo` gate. A preset card's step 4 then shows Build my own's record commands and signer line, and no test fails: the preset tests assert presence, not absence, and the Create round has no golden.
Fix: add a plan leg to `s5_record_command`:
"Plan leg (S5-9, STOP-3): on a preset card (`choose_preset("2of3-heir")`, step 4) no seat block has a record command and the page has none of S5's parts (no "Letters and key order", "Your seeds", "Make each seed" or "Each seat's key" heading, no lead, program or signer text). Mutant: the record command and signer line on every entry's step 4."
Add the gui leg to `s5_seeds_page_on_screen`: "on a preset's step 4 none of those texts is drawn".
Re-point coverage line 354 from `NOT:unchanged from S4` to `s5_record_command,s5_seeds_page_on_screen`.

### I-6 The printed mutation-gate command names a base that does not exist (PLAN L69)
"`coordinator/scripts/mutation-gate.sh <worktree> origin/master`": refugium-wallet's default branch is main. `git rev-parse --verify -q origin/master` in the worktree exits 1, while `origin/main` = 8b0d8d16. The script diffs from `merge-base(<base-rev>, HEAD)` (mutation-gate.sh:57) and cannot run as printed.
Fix: replace `origin/master` with `origin/main` (verified: `git rev-parse --verify -q origin/main` → 8b0d8d16fc6f…).

## Minor

- M-1 (PLAN L121-123) S1's kind rule ("the kind of the person's first path in step 3's order") contradicts S5-3. An Heir-only person on a Multisig is Heir under S5-3, but Co-signer under S1. The plan never says G1 replaces the rule, so the S1 helper choice (`cosigner_seed` vs `heir_seed`) follows a rule G1 drops. Today only CHANGE tests meet the difference (checked: the non-CHANGE users of `seed()` are example(), hc_*(), m15d(), s4p_key_fields_after_change, s4p_inherited_texts, s2_*, s4_shapes_file, and their people have one kind under both rules). Fix: "S1 gives a one-seed person S5-3's kind (Creator; Co-signer when a Multisig or Decaying multisig path holds them, Co-signer is a role and no heir path holds them; else Heir); a person who has two seeds at G1 is Co-signer in S1."
- M-2 (PLAN L44-46) The plan decides an undecided holder-visible edge (a disclosure's open state follows the seed index, not the seed) instead of STOPping. It matches `sync_seed_blocks` (create_round.rs:1539), but after a seed is inserted, an open "Show letter <L>'s 128 words" moves to another seed. Fix: send it to the architect, or say "state follows seed identity (§S5-3)".
- M-3 (gate `part_manual`) The `mnemonic final-word` grep passes today (toolkit 41-mnemonic.md:1987, rc 0 run now). The heading and signer greps search the whole manual rather than the Q-2 chapter, so a signer line placed in 37's Coldcard section (which the plan forbids) passes. Fix (run: rc 1 on the toolkit today, rc 0 on a sample chapter): `f="$TK/docs/manual/src/30-workflows/3C-making-a-lettered-seed.md"; [ "$(head -1 "$f" 2>/dev/null)" = "# Making a lettered seed" ] && grep -qxF -- "$SIGNER" "$f" && grep -qF 'mnemonic final-word' "$f"`.
- M-4 (PLAN L334) `s5-spec-manual-pages` closes at GREEN G7 "only when step M has merged", but L72-73 ship M after the GUI PR is reviewed, so the condition is always false and no step closes the line afterwards. Fix: "closed when the step M PR lands (controller sets `Status: closed (toolkit PR <n>)`)".
- M-5 (PLAN L313-316) "as `create_step2_glance_on_screen` does, its recorder noting which method ran": that test's `Recording` (create_round_behaviour.rs:1448-1463) is in another test binary and logs `set_text` and `set_text_excluded` the same way, so it cannot tell `copy` from `copy-excluded`. Fix: "a new recorder in create_menu_behaviour.rs that logs (method, text)".
- M-6 (PLAN Step M) A new chapter that says "Entropia" fails the manual's cspell. Run: cspell 8 with docs/manual/.cspell.json on a sample 3C chapter gives "Unknown word (Entropia)", rc 1, and adding `<!-- cspell:ignore Entropia -->` under the H1 gives rc 0. The plan says "No other manual file changes", so the fix has to live in the chapter. Fix: add "the chapter carries `<!-- cspell:ignore Entropia -->` under its H1". Also, the CI list misses `verify-examples`, `anchor-check` and the PDF/HTML builds (`make audit`, manual.yml:179-230). Part 6's "manual.yml green" covers them.
- M-7 (PLAN L285-288, coverage 214-215, 219-220) The coverage map points units at rows whose entries do not pin them: "no source choice and no parent warning" (→ `s5p_seed_block_on_screen`, which has no absence leg), "no other computer is mentioned" (→ `s5_make_commands`), and the record command "under its path line" (S5-7). Fix: add those legs, or map the units `NOT:reviewer`.

## Nit

- N-1 (PLAN L19) "one git worktree off `/tmp`" can be read as "branched from /tmp". Fix: "not under /tmp".
- N-2 (PLAN L194-198 note) "G1 rewrites its order-and-titles part" of `s4_seed_letters`, but that part's people (world(): Bob/Carol Heir, Dan Co-signer) keep one seed and today's titles. Nothing there changes at G1 beyond S1's helpers, which invites an invented rewrite.
- N-3 (PLAN L113-116) The G4/G5 public item names are left to "follow the existing items", even though the plan says it holds "the names the implementer would otherwise choose".

## Case table (mandatory check 2): spec rule → cases → pinning row
- S5-3 seat table: Emergency, Primary/Secondary heir, Multisig/Decaying × {Creator, Co-signer role, Heir-only} → `s5_role_seeds` ("row by row"). Order and titles (one seed, two seeds, emergency) → `s5_role_seeds`. Executor no seed → leg (b). Identity: kind change with one seed (tick on/off), split, merge → S5-12 values plus leg (a). Request: two-seed, one-seed, helper → `s5_role_values` (two-seed+Executor is not pinned: covered by spec text, no leg; noted, not graded). 16/17 role seeds → `s5p_too_many_seeds`.
- S5-4 refusal (other person, same person's two seeds), help → G2 rows. Defaults → existing `s4_seed_letters`.
- S5-5 closed/open/redraw, A and B blocks, the table once → `s5_block_disclosure`, `s5p_seed_block_on_screen`.
- S5-6 per seed, emergency seed, lead and program once, Copy spoken → `s5_make_commands`. Command outputs → gate S5-C00..C05.
- S5-7 signet/mainnet/testnet/regtest, remedy, signer once, Copy spoken → `s5_record_command`; preset absence: MISSING (I-5). BitBox → `s5p_no_bitbox_line` (RED reason I-1).
- S5-8 n=2/15/16, second path, Decaying, primary, emergency → CASE lines. Wait vs Not before: MISSING (I-4).
- Copy wiring per button: MISSING beyond two (I-3).

## Run what you print (mandatory check 4)
- Rows that run a fixture with expected output: `s5p_sorted_mint` (api::create in-process, S5-M01/M02 addresses, refusal), `s4_two_role_kit_lines`/`s4_what_mint_makes` (mint via RealApi), and the gate's cmd-rows/mr-rows (S5-C00..C10, S5-M01..M05), which run `mnemonic`/`mr` with exit codes.
- Rows that pin text and model values only: `s5_page_parts_order`, `s5_order_explanation`, `s5_letter_help`, `s5_shared_letter_refused`, `s5_block_disclosure`, `s5_make_commands`, `s5_record_command`, `s5p_no_bitbox_line`, `s5_role_values`, `s5_role_seeds`, `s5p_too_many_seeds`, `s5_sorted_shape` (template strings). The gui rows draw and press but run no command.

## Fold accounting
Fold 7fd6497 (Haiku folder of Opus architect texts): I-3 (the Copy legs it folded name only two buttons) and M-5 (the recorder wording). That is 0C/1I/1M/0N from the fold. Everything else comes from the plan author (Sonnet implementer, medium): 0C/5I/6M/3N.

C / I / M / N: 0 / 6 / 7 / 3
