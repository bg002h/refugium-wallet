**⚠ 1 Important (I-1): the window rule is tied to "a change", so reading a hand-back with no path result and no change is undecided.**

# Review r2 of the W2 plan fold (4ac0b54..eb08375)

Model: Claude Sonnet 5.5 (claude-sonnet-5-5), reviewer. Fold author: Claude Sonnet 5.5, medium effort.
Gate re-run: `RESULT ok (static)` on head 9e7d120.

## Round 1's seven Importants

- I-1 closed: spec :78, row `w2_page_all_records`, TSV 77 (gate green).
- I-2 closed on W2-X-05, but gap I-1 below remains for one entry route. Case table (r1 :49-54): not Synced + anchor running = window (spec §W2-9 new paragraph);
  Synced + step 3's call and anchor running = window; not Synced + anchor done = anchor's; Synced + step 3's = step 3's. All four decided. The
  §W2-5 parenthetical no longer says "not Synced since they last changed". W2-X-05's remedy: change a lock -> window (keys empty, Mint disabled) -> result
  -> plan holds no lock -> hand-back kept, Mint enabled. It no longer reaches W2-HB-06 (unless the later result is code 1/2: filed w2-r1p-m-1).
  The `PathCall`/`PathDone` seam (`create/mod.rs:3241-3267`) lets a test hold and deliver a result, so rows (a) and L16 are testable.
- I-3 (A2 RED exemption), I-4 (stub rule), I-5 (E0027, CHANGE A2 row), I-6 (B1/B2 pin move), I-7 (Export gate-off clause, L1 third case): applied as ruled; gate green; I did not re-derive the machine-verified probes.

## Findings

### I-1 [fold eb08375] Window defined "from the change"; a hand-back read with no path result and no change is undecided
- Location: spec §W2-9 "Current while no path result exists" (spec :346-348, "Any change ... starts the anchor call ... From the change until the first call ... comes back"); plan :168-171; plan L16 first half.
- Case: Example defaults, node never Synced, no edit made, the holder reads `handback-example.txt`. No path result exists, no call was started (the anchor call is
  started by a change, or "when Current needs the paths" per the older §W2-5/plan sentences), so the window as written (from a change) does not apply.
  Decided output: undecided between (i) the window (keys empty, Mint disabled, no W2-HB-06), (ii) current with fields filled at once (L16 as printed, which a stub api that answers
  synchronously gives), (iii) not current with W2-HB-06 (the wrong card Brian's ruling forbids). Brian's ruling text was "while no path result exists for the inputs as they are"; the fold narrowed it to "from the change".
- Fix (same line count; applied to a copy at /scratch/cache/wt-rw-w2-plan-r2scratch, gate `RESULT ok (static)`). Spec old (occurs once, spans two lines):
  `and starts step 3's call too when the node is Synced. From the change until the first call for the` + newline + `inputs as they are comes back`
  new: `and starts step 3's call too when the node is Synced. From the change, or from reading a hand-back with no path result and no call running (which starts the anchor call), until the first call for the` + newline + `inputs as they are comes back`.
  Plan :168 sentence "after a change that drops the path result," likewise gains "or at a hand-back read with none," (plan text, no coverage line moves). No design choice needed (it is Brian's ruling stated at its full width).

## Minor / Nit
- M-1 (eb08375) spec :347-349: "When that result arrives the verdict is recomputed" covers only the first result; with a Synced node the second (step 3's or anchor's) may differ in principle; L15 shows tip and anchor bytes are equal, so low risk. Say "each result".
- M-2 (eb08375) "S4's path wait line" for a Synced node reads "shows once your node is synced (Node: Synced)" (`texts.rs:162`), self-contradictory; and with step 3's gate off `path_line` returns the gate's reason instead (`mod.rs:3312-3317`). Brian's wording; name which line in the gate-off case.
- M-3 (eb08375) spec :346: "starts step 3's call too when the node is Synced" omits the gate-off case (no call made, S4-9); the anchor alone ends the window.
- N-1 (eb08375) plan "Who builds it" RED sentence (plan :11-16) nests the stub rule and "the tests, the rewrites" in one parenthesis; the sentence reads awkwardly.

## Accounting
From eb08375: C 0 / I 1 / M 3 / N 1. Not from the fold: none.

C / I / M / N: 0 / 1 / 3 / 1
