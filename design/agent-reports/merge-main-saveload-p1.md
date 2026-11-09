**⚠ STOP: the merge does not compile. `create/draft.rs` meets Preset's new `Row`, and the save format for it is undecided. Merge commit b2f3545 is local only, not pushed. Clippy, nextest, doc and `green-group P1d` could not earn a green result.**

# Merge origin/main (cabc794e) into build/saveload-p1 (PR #86)

Head: b2f3545 (local, unpushed; parent 0b1e56d and cabc794e).

## 1. Conflicts and how they were resolved

| File | Resolution |
|---|---|
| crates/mr-gui/src/create_round.rs | Both kept: main's `SaveTarget` enum, and save/load's `pub(crate) struct Ctl` with `pub(crate) model`. |
| crates/mr-gui/tests/common/mod.rs | Both kept: save/load's `press_id` and main's `role_index`. |
| design/SPEC_ui_refugium_wallet.md, around 4296 | Both kept: main's "Step 6 ... SPEC_w14s2_s6_kits.md" paragraph, then save/load's "no SeedHammer fork, Sitting image or signer transport," (save/load had dropped "profile file"). |
| design/SPEC_ui_refugium_wallet.md, section 10.3 "This round (draft 23)" | **A judgement the controller should confirm.** Both sides rewrote the same sentence: save/load adds save files and the "five kinds" count; main adds the kit card's "Save this kit's notes" as a third picked-path file and also says "five kinds". Merged text keeps save/load's wording and adds the kit-notes file. The count becomes **"exactly six kinds"**: save files, three picked-path files (text, kit notes, PSBT), the scan record, the cookie-path file. Main's "No profile file exists (plan A5 ...) *pending* MD23-5" clause is not kept, because save/load removed it. |
| SPEC_preset_multi_role.md (14 hunks), SPEC_w14s2_s4_create.md (2 hunks) | Every hunk was cite-line numbers only (checked by script). Took the HEAD side, then re-pointed by gate. |

FOLLOWUPS auto-merged. `grep '^## '` shows no duplicate slug.

## 2. Cite drift (only where a gate showed it)

43 cites in the s4, s5 and Preset specs failed after the merge, because save/load's SPEC_ui edits moved lines. I updated each cited line number to where the quoted text now is (nearest match to the old number, line span kept). Repeated anchors chose the nearest match; the script printed each such choice. After that, `FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/spec-gates.sh`: **all 5 passed** (s4, s5, s6, preset, saveload).

## 3. Gates and results

| Gate | Result |
|---|---|
| spec-gates.sh (5 gates) | all 5 passed |
| plan-w14s2-s5-gate static | RESULT: 0 failure(s) |
| plan-w14s2-s6-gate static | RESULT: 0 failure(s) |
| plan-preset-gate static | RESULT: 0 failure(s) |
| plan-w14s2-s4-gate static | RESULT: 2 failure(s), **the same on origin/main (3 failures there, includes `FAIL spec gate` which this merge fixes)**. See finding M1. |
| plan-w14s4-gate static | RESULT FAIL (static): `spec gate` (needs mr at 08b6ccb7; installed mr is 32dab049, environmental) and `mr --version`. Not a cite problem; the spec cites `rw`/`mr` at fixed commits. |
| cargo fmt --all --check | exit 0 |
| cargo clippy, nextest, `cargo test --doc` | **fail to compile** (below) |
| policy jobs: deny self-test, codec-check (+self-test), check-unwrap-deny-plant-target-test, ci/run-decision-test.sh, ci/code-docs-check.sh | exit 0. |
| check-unwrap-deny.sh | exit 1 only because clippy cannot compile (message: "clippy failed ... but not for unwrap_used"). |
| plan-saveload-gate green-group P1d | not run (cannot build) |
| Windows-target clippy, xvfb, regtest jobs | not run (blocked by the same compile error) |

## 4. STOP: Preset's `Row` against `create/draft.rs`

Five errors, all in `crates/refugium-view/src/create/draft.rs` (`row_value` at lines 121-135, the Row reader around lines 528-540):

- Save/load's base `Row`: `{ id, role: Option<Role>, number: u32, name, letters: BTreeSet<char>, heir_card }`.
- Preset's `Row` (mod.rs:495): `{ id, ticks: [bool;4], numbers: [u32;4], name, sets: [BTreeSet<char>;3], heir_card }`. `sets` is the tick set per seat-holding role (Creator, Co-signer, Heir).

The plan (PLAN_gui_save_load_v0.md, the D-6 line near 235) says: "If Preset's G3 (it changes `Row`) lands after P1b, that build bumps `schema` and keeps reading schema 1; the coordinator's brief for it names `create/draft.rs` and this rule." My brief does not name that rule, and it leaves these points undecided:

1. Does the schema become 2 (plan line 235), or stay 1 with an additive change (plan line 161 says a changed meaning bumps)?
2. Test row `slp1_draft_schema_refusals` (plan line 594) says "A draft of schema 2 ... loads as T14 and opens nothing". Writing schema 2 contradicts that row, so the row changes (to schema 3?), or the schema is not bumped.
3. How does a schema-1 Row (`role`, `number`, `letters`) read into the new Row: which `ticks`/`numbers` entry the role sets, which `sets` entry the letters fill, and what a role-less row becomes?
4. The JSON keys for the new fields: draft.rs already writes `Person` as `ticks`/`numbers` (arrays in `Role::ALL` order); `sets` has no key or shape yet (an array of three ascending arrays of one-character strings is the obvious one, but the plan does not say it).
5. Whether `slp1_draft_fields_accounted` and the P1b round-trip tests change.

I did not choose. Options for the controller: (a) rule 1-5 and dispatch the build to do it; (b) tell me the answers and I apply them here and re-run all gates.

## 5. Findings

- **M1 (Minor, pre-existing on origin/main).** `plan-w14s2-s4-gate static` has 177 `coverage quote not on line N` failures on origin/main itself: Preset edited SPEC_w14s2_s4_create.md (for example line 106 now reads "... hold a key or be an executor, starting ...") without updating PLAN_w14s2_s4-coverage.tsv quotes. After the merge the same 177 remain (2 other failures: that and one red proof). I did not touch the TSV; this is quote text drift, not line-cite drift.
- **M2 (Minor).** The brief said "five kinds"; the correct count is six after the merge (section 1). Confirm.

Files left in this worktree: merge commit b2f3545 (local, unpushed). Scratch scripts: /scratch/cache/fixcites.py (cite re-pointer), /scratch/cache/ci-linux.sh (the linux job's commands).

Counts: 0 Critical, 1 Important (compile break needing a ruling), 2 Minor
