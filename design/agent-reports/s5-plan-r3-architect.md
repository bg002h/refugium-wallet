architect s5-plan-r3: 1 answered; 0 prior rulings changed

# Architect: S5 plan r3 Important (I-1)

Worktree /scratch/cache/w14s2-s5-plan, branch plan/w14s2-s5, head 140a63f (read-only; only this
report written). Sources: design/agent-reports/review-w14s2-s5-plan-r3.md, design/PLAN_w14s2_s5.md,
design/SPEC_w14s2_s5_seeds.md, my r2 ruling design/agent-reports/s5-plan-r2-architect.md (Q1).
Scratch (outside the repo, not /tmp): /scratch/cache/arch-s5-plan-r3/{red,final,target}.

## Q1 (r3 I-1): how a seat block exposes its record command

**Answer.** I take the reviewer's shape with one change. `SeatBlock` gets
`pub record: Option<String>`. `seat_blocks` sets it to
`Some(record_command(s, <letter>, run::NETWORK))` for a Build-my-own seat whose letter is known,
and to `None` on a preset. It does this at any step, not "None before step 4". The G5 RED commit adds
the field with `record: None`. `s5p_no_bitbox_line` asserts `record.is_some()` first, and then
checks the block's whole `Debug` text for `BitBox02`. `s5_record_command`'s step-4 half and its
preset leg read the same field.

**Why.** The reviewer is right (plan L166, L332-333). `SeatBlock` is
`{line, path, key_spoken, spends, see_details}` (mod.rs:446-459), so nothing names a reader. A
"no BitBox02 line" check would pass on today's code. I dropped "None before step 4" because
`seat_blocks` (mod.rs:2897) does not read the step. Step 3 tests call it too
(tests/create_round.rs:1419-1445), and only step 4 draws the record (spec S5-1 L63-64, S5-7
L298-299). Making the field depend on the step would add a model input that no row needs. The `Debug`
check covers every field, including any field a later build adds. Checking only `record` would miss
a BitBox02 line written into `line` or into a new field. This agrees with my r2 ruling.
`record_command` is still the only builder. The card's network is `run::NETWORK`. `seat_blocks` does
not call the stub before the GREEN (r2 Q1 "RED row"), and `record: None` at RED keeps that. The
field has one struct literal (mod.rs:2921). The workspace has no other `SeatBlock {` literal and no
whole-struct comparison, so adding the field breaks nothing.

**Ran** (scratch copy of 140a63f `git archive`, in `nix develop .#`, own CARGO_TARGET_DIR):
- RED shape (the field with `record: None`, the `record_command` stub with `unimplemented!()`, and the
  row as Edit 5 words it), run with the plan's full-binary command
  `cargo nextest run --locked -p refugium-view --test create_menu --no-fail-fast -j 8`:
  `72 tests run: 71 passed, 1 failed`. The only FAIL is `s5p_no_bitbox_line`, which panicked at the
  `record.is_some()` assertion ("seat block without a record command: SeatBlock { ... }"). The row
  fails for the stated reason and nothing else newly fails. With the other three G5 rows panicking
  "not implemented" from their stubs, `gate red G5` gets its "4 tests run: 0 passed, 4 failed".
- GREEN shape (the real `record_command` body, `record` set as Edit 1 says):
  `1 test run: 1 passed`.
- Mutant (a `BitBox02:` line appended to `record`): `0 passed, 1 failed`, at the Debug assertion.
- `cargo check --locked --tests -p refugium-view -p mr-gui` passes on the GREEN shape.

**Changes.** Plan Edits 1-6 and FOLLOWUPS Edit 7 (Appendix A); Edit 6 is the closing row for the new owed-to-build line. No spec
or coverage TSV change: TSV already maps `s5p_no_bitbox_line` and `s5_record_command`. A fold is
needed, and Haiku can transcribe it (script-applied).

**RED row.** `s5p_no_bitbox_line` stays in G5. RED fails with `assertion failed` at its first
assertion. To check: `nix develop .# -c env ... scripts/plan-w14s2-s5-gate.sh red G5`, expected
`RED G5: 4 rows run, all fail` (log line "4 tests run: 0 passed, 4 failed"). The FOLLOWUPS line
`s5-plan-r3-i1-owed-to-build` is closed by GREEN G5.

## FOLLOWUPS (r3's 5 Minors, 2 Nits; owning phase S5 build)
Edit 6 appends seven entries: `s5-plan-r3-m1..m5` and `s5-plan-r3-n1..n2`. I grade none of them up.
N-1 is the same item as `s5-plan-r2-m1` (with the target-dir half added). N-2 is the same item as
`s5-plan-r1-n1`. M-4 is a coordinator catalog row, outside this repo, so it is filed here and the
coordinator fixes it.

## Gate on the applied copy
`git archive 140a63f` copy at /scratch/cache/arch-s5-plan-r3/final.
- `apply-architect-appendix.py --dry-run`: "7 edits would apply, 0 prose" (rc 0). Real apply: "7 edits
  applied" (rc 0). The first draft anchored Edits 2 and 4 mid-line and got NOT FOUND, because the
  fence keeps its newline. Both now run to the end of the line.
- Plan checker (`PLAN=… SPEC=… COV=… FOLLOWUPS=… python3 -I scripts/plan-w14s2-s5-check.py`, run on
  the copy): `RESULT: 0 failure(s)`, rc 0. Its output is identical to the run on head 140a63f. The
  checker reads only `s5-spec-*` FOLLOWUPS entries, so the new `s5-plan-r3-*` entries are not
  machine-checked.
- `scripts/plan-w14s2-s5-gate.sh static` (nix devShell, the copy's PLAN/SPEC/COV/FOLLOWUPS):
  rc 0, `RESULT: 0 failure(s)`.
- `diff` against HEAD touches only plan L116, L166, L324, L328, L332-333 and the closing table
  (+1 row), plus 8 entries appended to FOLLOWUPS.md.
- Not run: `gate red G5` / `green` on a real build. No G5 code exists yet. The RED-shape run above
  is the substitute, and it covers only `s5p_no_bitbox_line`, not the other three G5 rows.
- Fold check: `cmp` design/PLAN_w14s2_s5.md and design/FOLLOWUPS.md against the same files in
  /scratch/cache/arch-s5-plan-r3/final/.

## Open points
None. The field name `record` is code, and the plan's "Names the plan decides" section lets the plan
pick it.

## Essential files
- design/PLAN_w14s2_s5.md:113-116, 166, 316-333, 360-371
- crates/refugium-view/src/create/mod.rs:445-459 (SeatBlock), 2894-2938 (seat_blocks)
- crates/refugium-view/tests/create_menu.rs:1724 (example), 3030-3080
- design/SPEC_w14s2_s5_seeds.md:56-64, 289-319
- scripts/plan-w14s2-s5-gate.sh:110-125 (red/green counts)

Counts: 1 answered (Q1); 0 prior rulings changed; 7 edits (6 plan, 1 FOLLOWUPS append: 1
owed-to-build + 5 Minors + 2 Nits filed); 0 C / 0 I found by this architect pass.

## Appendix A: ordered edits

### Edit 1: design/PLAN_w14s2_s5.md
~~~~text
  `seed(p)` and `emerg(p)` in `create_menu.rs`. Every other name follows the existing items.
~~~~
~~~~text
  `seed(p)` and `emerg(p)` in `create_menu.rs`. `SeatBlock` (`create/mod.rs`) gets one field,
  `pub record: Option<String>`, the seat's S5-7 record command: `seat_blocks` sets it to
  `Some(record_command(s, <the seat's letter>, run::NETWORK))` for a Build-my-own seat whose letter
  is known, at any step (`seat_blocks` reads no step; only step 4 draws it), and to `None` on a
  preset or for a seat with no letter. The G5 RED commit adds the field with `record: None` in
  `seat_blocks` (it never calls the `record_command` stub, so `seat_blocks`' callers keep passing).
  Every other name follows the existing items.
~~~~

### Edit 2: design/PLAN_w14s2_s5.md
~~~~text
`s5p_no_bitbox_line` reads each seat block's lines through the same new item `s5_record_command` reads, so it panics too. G1, G2, G3 and G6 rows fail at their first assertion of S5 behaviour against today's code (`assertion `left == right` failed` or `assertion failed`), and no existing item is stubbed. There are
~~~~
~~~~text
`s5p_no_bitbox_line` fails at its first assertion (`assertion failed`), since the RED commit's `seat_blocks` leaves every `record` `None`. G1, G2, G3 and G6 rows fail at their first assertion of S5 behaviour against today's code (`assertion `left == right` failed` or `assertion failed`), and no existing item is stubbed. There are
~~~~

### Edit 3: design/PLAN_w14s2_s5.md
~~~~text
  each seat's record command equals `record_command(<seat>, <its letter>, mr_api::Network::Signet)`; the
~~~~
~~~~text
  each seat block's `record` (`seat_blocks(&node)[s].record`) equals
  `Some(record_command(<seat>, <its letter>, mr_api::Network::Signet))`; the
~~~~

### Edit 4: design/PLAN_w14s2_s5.md
~~~~text
step 4) no seat block has a record command and the page has none of S5's parts (no "Letters and key order", "Your seeds", "Make each seed" or "Each seat's key" heading, no lead, program or signer text). Mutant: coin 0 on every
~~~~
~~~~text
step 4) every seat block's `record` is `None` and the page has none of S5's parts (no "Letters and key order", "Your seeds", "Make each seed" or "Each seat's key" heading, no lead, program or signer text). Mutant: coin 0 on every
~~~~

### Edit 5: design/PLAN_w14s2_s5.md
~~~~text
- `s5p_no_bitbox_line`. No seat block holds a BitBox02 line (S5-7: BitBox02's multisig is sorted).
  Mutant: a per-seat BitBox02 line.
~~~~
~~~~text
- `s5p_no_bitbox_line`. On `example()`'s Build-my-own card (`connected(324_700)`), `seat_blocks` is
  not empty, and for each block: first `record.is_some()` (at RED every `record` is `None`, so the
  row fails here with `assertion failed`), then the block's `Debug` text (`format!("{b:?}")`, every
  field) holds no `BitBox02` (S5-7: BitBox02's multisig is sorted). Mutant: a per-seat BitBox02
  line (for example appended to `record`).
~~~~

### Edit 6: design/PLAN_w14s2_s5.md
~~~~text
| `s5-spec-r3-i3-owed-to-build` | GREEN G1 (`s5_role_seeds`, the Identity cases) |
~~~~
~~~~text
| `s5-spec-r3-i3-owed-to-build` | GREEN G1 (`s5_role_seeds`, the Identity cases) |
| `s5-plan-r3-i1-owed-to-build` | GREEN G5 (`SeatBlock.record` filled; `s5p_no_bitbox_line` and `s5_record_command` pass) |
~~~~

### Edit 7: design/FOLLOWUPS.md append at end of file
~~~~text

## s5-plan-r3-i1-owed-to-build

- Tier: S5 (mr-gui Create step 4)
- Status: owed-to-build
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md I-1; ruling design/agent-reports/s5-plan-r3-architect.md Q1
- Owed: `SeatBlock` gets `pub record: Option<String>` (RED G5: `record: None`; GREEN G5: `Some(record_command(s, letter, run::NETWORK))` on a Build-my-own seat with a letter, `None` on a preset). RED row: `scripts/plan-w14s2-s5-gate.sh red G5` prints `RED G5: 4 rows run, all fail` ("4 tests run: 0 passed, 4 failed"), with `s5p_no_bitbox_line` failing at its `record.is_some()` assertion. Closed by the GREEN G5 commit.

## s5-plan-r3-m1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md M-1 (fix text there)
- Owed: S1 gives a person's one seed kind Cosigner for any Multisig or Decaying multisig path; spec S5-3 gives Heir when Co-signer is not one of the person's roles. Implement S5-3's rule at G1 (`s5_role_seeds`' table row catches the S1 wording).

## s5-plan-r3-m2

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md M-2 (fix text there)
- Owed: The G7 row lists "cite re-points" while the Implementer protocol re-points in the GREEN that moves the line; follow the protocol (S4 spec cite `create/mod.rs:2027 "fn token"` moves at S1/G1/G5), G7 only re-points what is left.

## s5-plan-r3-m3

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md M-3
- Owed: G4/G5/G6 model items other than `record_command` and `SeatBlock.record` (page headings and texts, order lines, seed-block disclosure, make-command lines, Copy spoken texts, signer line) are unnamed; they follow the existing `seat_blocks`/`seed_letter_help` style and the RED commit names them.

## s5-plan-r3-m4

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md M-4
- Owed: Coordinator `scripts/catalog/refugium-wallet.tsv` row for `plan-w14s2-s5-check.py` says "E1 to E4 spec edit states"; it checks E1 to E6. Fix the row (coordinator repo).

## s5-plan-r3-m5

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md M-5 (fix text there)
- Owed: S0 says to wrap E4's new sentence "over the same three lines" without break points; any break passes the checker (whitespace folded), so use the reviewer's three-line break.

## s5-plan-r3-n1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md N-1
- Owed: The RED proof command writes `red-<id>-all.txt` in the worktree root and sets no CARGO_TARGET_DIR (a second build in `target/`); write to `$OUT/red-<id>-all.txt` with the gate's `CARGO_TARGET_DIR=` prefix. Same item as s5-plan-r2-m1 plus the target dir.

## s5-plan-r3-n2

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r3.md N-2
- Owed: Plan "Who builds it" still says "off `/tmp`"; same item as s5-plan-r1-n1 and closes with it.
~~~~

Counts: 1 answered; 0 prior rulings changed; 7 edits; 0 C / 0 I / 0 M / 0 N new from this pass (r3: 1 I ruled, 5 M + 2 N filed).
