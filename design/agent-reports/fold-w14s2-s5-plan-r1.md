# Fold report: S5 plan r1 (Sonnet implementer)

Fold commit 41047e1 on top of c871e2c (pushed).

## Where each fix went (design/PLAN_w14s2_s5.md unless stated)
- I-1: replaced the "Every row: RED means ..." sentence in the Rows intro; deleted `RED: panic "not implemented".` at the end of `s5_role_seeds`.
- I-2: appended to the "A RED commit must show ..." sentence (Phases and step order).
- I-3: `s5_seeds_page_on_screen` Copy-leg wording replaced; the two mutants added to that entry's Mutant sentence.
- I-4: "a lock unsorts" replaced by the two legs in `s5_sorted_shape`.
- I-5: plan leg appended to `s5_record_command` (before its Mutant, which also gets "the record command and signer line on every entry's step 4"); gui leg appended to `s5_seeds_page_on_screen` after its mutants; coverage TSV line 354 re-pointed to `s5_record_command,s5_seeds_page_on_screen`.
- I-6: `origin/master` -> `origin/main` (G7 row).

## Joins I chose
1. I-4 mutant "Not before ignored": placed in a separate sentence after the "Mutants (each differs on some CASE line; the gate shows it)" list, not inside it. The checker's model has one `lock` flag, so that mutant is not caught by any CASE line and the gate would not show it; the report said CASE lines need no change. The Not before leg kills it. Gate output "sorted-shape mutants (6)" unchanged.
2. I-5: the Coverage map paragraph listed "S5-9's 'unchanged' line (S4's rows stay green)" as NOT this plan's; I removed that clause since line 354 is now mapped.
3. I-3/I-5 leg placement as above (end of each entry, before or after its Mutant sentence).

## Commands run
- `git rev-parse --verify -q origin/main` -> 8b0d8d16fc6f7e3098bcf1f73fe347f98d01cfad.
- I-2 command on head (devShell, own target dir /scratch/cache/w14s2-s5-fold/target): `Summary [29.416s] 71 tests run: 71 passed, 0 skipped`, rc 0; `grep -E '^\s+FAIL \['` count 0. (G6's mr-gui variant not run.)
- I-1's RED reasons are plan text about rows that do not exist yet; I could not show them happen (no row code). The existing-item facts (seeds() feeds the existing tests) are the reviewer's, not re-run.
- Gate static (devShell): `RESULT: 0 failure(s)` for parts 1 and 3, spec gate 63 ok, self-test ok, rc=0.
- Gate build: pin ok, CHANGE tests 7/7 and 1/1 listed, red proofs ok, but 6 x `FAIL filter Gk lists 0 of n`, `RESULT: 6 failure(s)`, rc=1.

## FOLLOWUPS
11 blocks appended: s5-plan-r1-m1..m7, s5-plan-r1-n1..n3, s5-plan-fold-e6-quotes (grep count 11).

## STOPs
- Gate `build` cannot pass on a plan-only head: its FILTER lists need the s5 rows that G1..G6 create. It fails identically before this fold; nothing in the fold touches it. Brief said both must pass; reporting, not changing the gate.
