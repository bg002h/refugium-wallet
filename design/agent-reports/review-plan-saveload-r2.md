**⚠** r2: 0C/2I/6M/0N

# Review: save/load v0 plan, round r2 (head a62b93e; folds 93f1728, 76f5e90)

Question: do the folds implement the architect's I-1..I-6 faithfully and Sonnet-proof? Answer: faithful on every
ruling I compared line by line (I-1 text, I-2 table and D-6, I-3 four edits, I-4 step 4, I-5 spec edits/DISP/FOLLOWUPS,
I-6 spec/plan edits). Two Importants are gaps the fold leaves around the rulings, not deviations from them.

Checked by tool:
- CreateModel has 34 fields (awk over mod.rs struct body); the D-5 table names the same 34 (diff empty; `preset_entry`
  appears only in a parenthesis). Nested structs (Row 6, People 2, Person 5, Plane 3, Letters 1, KeyField 4, Refuge 5
  already pub(crate), Path 12 already pub(crate)) match the table; Role::ALL has 4 entries, `ticks: [bool;4]`.
- I-1 text: applied to a `git archive` copy (test-kdf = [] plus both dev-dependency lines); `cargo metadata` rc=0.
- I-4 printed command: parses (`--cargo-profile`, `--run-ignored only`, `--no-capture`, `--test`, `-p`, `--locked`
  all valid in nextest 0.9.140); fails only with "no test target save_file", as expected before P1d. Benchmark not run.
- KDF_FROZEN line format matches check.py:396 regex.
- No nextest slow-timeout config in the repo; the 20 min wait is not cut off.

## Important

### I-1 [fold 93f1728 / Sonnet implementer medium: omission] The D-5 load rules have no failing row
PLAN D-5 (lines 144 area, "Ids and counters ... Loading") adds three behaviours the architect named as wrong-result
hazards: counters become max(saved, highest id + 1); no change path runs, so no loaded key field is cleared;
`generation`/`path_generation` move by one. Rows 493-496 (`slp1_draft_roundtrip`, `_fields_accounted`, `_no_results`,
`_schema_refusals`) cover none of them. Roundtrip equality passes with `key_ids` empty on load (it is saved, but the
test only compares the saved draft, not the first edit after load) and with generation left at 0. A wrong
implementation passes every P1b row and then clears pasted keys on the first edit after Open, or accepts a Mint result
stamped by the replaced model. Silent, so not Minor.
Fix (wording is new, so the architect or controller picks it; proposal): append to `slp1_draft_roundtrip` Asserts
`; after the load, adding a person clears no key field, the next row, person, refuge and path ids are above every loaded id, and a path or Mint result called before the load gives no result`
and to its Catches `; a counter reset to its start, key fields cleared by the first edit, a result from the replaced model accepted`.
Also set the first bullet of row 494 to say "in the draft, derived on load, or not saved (D-5 table)".

### I-2 [fold 93f1728 / Sonnet implementer medium: D-6 rule gap] Id and set encodings left to the implementer
D-6 now says "a struct is a JSON object of its fields by name". `RowId`, `PathId`, `RefugeId` are tuple structs
(`RowId(pub u32)`, mod.rs; menu/path.rs:47; menu/mod.rs:170), so read literally they are `{"0": 3}`; "every id is saved
as it is" and `{"executor": <row id or null>}` suggest a bare number. Sets (`first_words`, `Row.letters`:
BTreeSet<char>) and `seats`/`key_ids` (Vec of Option<char>) have no stated form either. The schema is frozen at P1b and
a later change bumps it, so this is a choice the implementer must not make.
Fix text, insert in D-6 after "a letter is a one-character string;":
`an id (RowId, PathId, RefugeId) is its number; a set is an array in ascending order; an Option<char> is a one-character string or null;`

## Minor
- M-1 [fold] PLAN row 494 still says "in the draft or on the plan's not-saved list"; D-5 now has a third class (derived).
- M-2 [fold, I-3 text] Row `slp1_residual_writes_named` (line 528) sets "home and XDG config folders"; on Windows
  `config_dir` reads `appdata` (scan_record.rs:625) and on macOS Library/Application Support, so from P2 the expected
  `last-save-path` is absent there. Windows job is advisory; fails closed. Say "home, XDG and APPDATA".
- M-3 [fold, I-1 text] `test-kdf = []` under `[features]` is not stated, nor which group adds each manifest line (P1a
  for refugium-view, P1c for mr-gui); P1a "Files" (line 213) lists only the root Cargo.toml.
- M-4 [fold] FOLLOWUPS saveload-plan-r1-m4 "what remains" is stale: the new KDF_FROZEN line carries the minimum in ms,
  so plan "its numbers are in the KDF_FROZEN line" is now true.
- M-5 [fold, I-3 incomplete] Only the residual row is told to use a test ConfigEnv; other P1c/P2 gui rows that build
  SaveServices (save_flow, open_flow, reopen) are not, and from P2 would write `last-save-path` in the real config
  folder. Add "every gui row builds SaveServices with that ConfigEnv".
- M-6 [fold, I-4 text] The benchmark's wait, sweep and message logic is written but never run by the implementer, so
  a loadavg parse slip costs a controller run and an implementer resume. Fails closed.

## Design question (ungraded)
Should the benchmark's decision logic (parse loadavg, pick the passes) be pure functions with a normal unit test?

C / I / M / N
0 / 2 / 6 / 0
