r2: 0C/0I/2M/2N

# Review r2 of the S4 plan fold eada18f (Opus reviewer; fold authored by a Haiku folder applying an Opus analyst medium architect's exact edits)

Head eada18f. My scratch: /scratch/cache/r2work (own CARGO_TARGET_DIRs tgt, tgt2; archive copy w2).

## Machine checks I ran (as printed)
- Static gate in the printed form (nix develop .# -c env PLAN=... static): RESULT 0 failure(s) (both parts), incl. the two new records red proofs.
- Build mode in the printed form: RESULT 12 failure(s) = pin + 10 FILTER "lists 0 of n" + records file missing; both list-count proofs ok. Matches the plan's "12".
- Counts per FILTER: G1 3, G2 3, G3a 1, G3b 10, G3c 3, G4 6, G5 6, G6 3, G7 7 = 42 view, G8 5.
- G9 shift: archive copy, pointer inserted after SPEC_ui line 4291 (blank + line), the printed perl run on the S4 spec: 16 cites moved by 2, spec gate "cites 24, W 16, U 12, mr rows 34", zero cite failures (13 other failures are only the missing origin staging ref in an archive copy; not the plan's). With the pointer in SPEC_ui, refugium-view + mr-gui spec/texts/verbatim/golden tests: 29 passed.
- Goldens: bare `cargo nextest run --locked -p mr-gui --test screenshots -j 8` (outside nix, ~/.cargo/bin first) 3 passed; the REFUGIUM_UPDATE_GOLDENS=1 form: 3 passed, `git status --short crates/mr-gui/tests/goldens` empty. The 12 files of wizard-create-mainnet and wizard-step1-* exist; no other golden draws Create step 1.
- `create_texts_are_the_specs` filter: `1 test run: 1 passed, 387 skipped`.
- Same command run inside nix develop on a target built outside it: rebuilds (toolchains differ), then 3 passed. Not a defect.
- Rows S4-M22 / S4-M22b: ok in the spec gate (exit 1 with "template: @32 is out of range: a card holds at most 32 keys"; exit 0).
- Extra rows I added in a scratch spec copy (not committed): two refuges each with M22b's first four paths, second with older(4321): exit 0 (28 seats; so the "not for" leg is right and a per-refuge sum of 56 would be wrong). Names "a<U+200B>b", "a<U+2028>b": exit 0.
- Date arithmetic (python3): 2028-01-01 = 1830297600; 2026-09-01 12:00 UTC = 1788264000; 2026-09-01 + 457 d = 2027-12-02; 1830297600 - 39,321,000 = 1,790,976,600; 455 x 86,400 = 39,312,000. Row mutants: `>` refuses the 39,321,000 case; 455 x 86,400 accepts the 39,320,999 and 39,315,000 cases. `tip_checks` (checks.rs:128-141) only compares clock to `time`, so a mediantime 31 days after the clock is reachable.

## 1. Per r1 I-n: ruling -> folded text -> verdict
- I-1 (pointer breaks cites): ruling = pointer + perl shift + re-point rule. Folded at plan 262-272 verbatim. Run: failures 0 on cites. OK.
- I-2 (date row): ruling = clock 1,788,264,000, 3 mediantimes. Folded at the G7 row and the fixed-clock sentence (plan line ~54, NOW 1,790,986,000 verified in create_round.rs:39). OK.
- I-3 (nextest list): `-T human` + `listed()`; both proofs run (2, then 1). OK.
- I-4 (records check): `records()`; 84 entries pass, one changed and one deleted fail as printed. Same derivation as s4-spec-gate.sh:86-98. OK.
- I-5 (more than 32 seats): item 13 + M22/M22b + G5 legs + S4-12 cell + TSV line 521. See case table. OK.
- I-6/I-9 (gate in devShell): printed form runs; `IN_NIX_SHELL` guard in the script. OK.
- I-7 (step order): all seven rows moved; counts and FILTERs as the reviewer's; closing table r3-i4 G7, r3-i6 G3c, r3-i7 G3b; the api::create leg moved to s4_shapes_file. I re-read each moved row's setup against its new group: no row now needs a later group's item. OK.
- I-8 (goldens): folded with the 12-file expectation; run. OK.
- I-10 (create_texts_are_the_specs): folded, FOLLOWUPS line rewritten. OK.

## 2. Case table, gate item 13 (spec line 521)
| case | decided output | source |
|---|---|---|
| 1 refuge, 33 seats (7 people, paths of 7,7,7,7,5) | item 13 shown at top of plane | S4-M22 mr exit 1; plan G5 leg |
| 1 refuge, exactly 32 seats (last path 4) | no item 13 | S4-M22b exit 0; leg "not for" |
| 2 refuges, 28 seats each (a seed fills one seat across refuges) | no item 13 (card has 28 seats) | my X1 row exit 0; mutant "56" |
| several roles on one person | not reachable as extra seats: step 2 item 5 forbids Creator + other role; seats follow seeds and paths, not roles | S4-3 item 5, S4-8 |
| 33 seats and > 16 seeds | item 10 first (order) | lines 516-521 |
| 33 seats and a Decaying multisig over 4,096 paths | item 12 first | order |

## Findings
No Critical and no Important. No printed command or RED row fails as printed.

### Minor
- M-1 [fold eada18f] plan 392-400 (G5 `s4_refuges_gate_order` item 13 legs): the fixture leaves choices open: which five of the seven people are on the 5-person path (and which four for M22b), the k and the wait of each Multisig path, and refuge 1's waits for the two-refuge leg. Seat count is 7 x 4 + 5 = 33 (or 32) whichever people, k or waits are chosen, so the decided output cannot change (hence not Important). Fix wording: "on the 5-person path the first five people in step 2 order (the first four for M22b); every path keeps its Multisig default keys and has no wait; in the two-refuge leg refuge 1's paths have no wait and refuge 2's path 2 has a wait of 4,321 blocks."
- M-2 [fold eada18f] spec line 521, item 13 remedy: "put fewer people on one refuge's spending paths, or remove a person at step 2". Seats grow with the number of paths a seed is on, so 33 seats can come from fewer people on many paths (for example 4 people on 9 paths of one refuge); removing a person may then not be enough and "fewer people on its paths" does not name removing a path. It fails closed (the bar stays disabled) and needs an unusual setup (9+ paths in one refuge), so Minor. Wording is on the deferred wording list already (`s4-plan-r1-i5-gate13-wording`); suggested text: "...at most 32: put fewer people, or fewer spending paths, on one refuge, or remove a person at step 2."

### Nit
- N-1 [fold eada18f] plan line 39-40: a build run outside the devShell then the gate inside it share `target/` and recompile (toolchains differ; I saw a 77 s rebuild). Say "use a separate CARGO_TARGET_DIR for the gate" if that cost matters.
- N-2 [fold eada18f] plan 401: `s4p_page_intros_and_statuses` header still says "step 4 no gate" but the Expect line and its group (G5, before the step 4 page in G6) test nothing about step 4. Drop the phrase or move that leg to G6.

## Design concerns (ungraded)
- The G1 GREEN leaves the three golden tests red until the separate golden commit; a bisecting reader sees a red commit. Acceptable only because the plan says so.
- Item 13 text uses "seats", a word the holder first meets at step 4 (S4-7 "seat" names), yet the message is shown at step 3. Wording review owns it.

## Fold accounting
All of C/I/M/N here (0/0/2/2) come from fold eada18f (Haiku folder applying an Opus analyst medium architect's exact edits); M-1, M-2 trace to the architect's wording of the ruled text, N-1, N-2 to the fold text. None pre-existing.

0 C / 0 I / 2 M / 2 N
