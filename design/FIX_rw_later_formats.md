# FIX_rw_later_formats: later result formats and the R13c last-screen sentence (rw#313 s1 M-3, M-2, M-1)

- Author: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-12-14, transcription of the architect's ruling. The ruling is binding:
  `coordinator/agent-reports/architect-rw-later-formats-1214.md` (Claude Opus 5.5, effort high), Q1, Q2, Q3. Brief
  `coordinator/briefs/author-fix-rw-later-formats-1214.md`.
- Track: small fix. No flag, command or exit code, no mr change, no manual lockstep. One holder text changes (RF-G4u), one is reused at a
  second refusal site, and one existing refusal ("Expected the complete offline result JSON file.") now shows in more cases, wording unchanged.
- Base: refugium-wallet `main` at `c781624a0fe56ef2a709f10307f0bc7529c5fada`. Every line number below is on that commit.
- Where the text is: the whole intended change is two diffs, kept by the architect (who ran them on a copy of c781624a):
  `/scratch/cache/arch-rwlf/src.diff` (87 lines; `crates/refugium-view/src/create/sitting.rs`, `.../create/sitting/offline.rs`) and
  `/scratch/cache/arch-rwlf/tests.diff` (79 lines; `crates/refugium-view/tests/w2_sitting.rs`). Both pass `git apply --check` on the base, alone and
  together. (`tests-fixed.diff` in that directory is a rustfmt delta on an older 82-line tests diff; it does not apply and is not used.) The builder applies
  both with `git apply`. This doc does not repeat the diffs.
- Not in this FIX: the architect's F-1 (`crates/mr-gui/ui/round/create.slint:2684`, the note under the result check is the pre-spec literal and
  `compare_note` has no caller). A separate small FIX later; do not touch that line.
- Companion (coordinator repo, applied by the coordinator at landing, not in rw): `/scratch/cache/arch-rwlf/spec.diff` (BW spec
  `design/SPEC_backup_workflow_v0_1.md`) and `/scratch/cache/arch-rwlf/tsv.diff` (`design/PLAN_backup_workflow_v0_1-coverage.tsv`).

## 1. Spec delta (what changes, by BW spec section)

Q1 (M-3, regraded I): the import reads the result file's outer `format` right after RF-G1 and before `core` or `receipt`:

| result file `format` | outcome |
|---|---|
| `refugium-offline-result-1` | RF-G2, unchanged |
| `refugium-offline-result-2` with no `receipt` object or no `core` object | RF-G2, unchanged |
| `refugium-offline-result-2` otherwise | today's path, unchanged |
| any other string that begins `refugium-offline-result-` (`-3`, `-10`, also the bare prefix) | RF-G4u (no field of the file is read, so not RF-G3 either) |
| no `format`, a non-string, or any other string (the approval `refugium-offline-sitting-2`, the receipt alone, `{}`, `[]`) | "Expected the complete offline result JSON file." (the kept read refusal), never RF-G2 |

Q3 (Brian's sentence): the third sentence of RF-G4u. Q2 (M-2): the BW 4.4 receipt contract with the architect's three adjustments.

Holder text, verbatim (ASCII apostrophe, as every RF text in `offline.rs`). RF-G4u is `RF_G4U` at `offline.rs:25`; it reaches both refusal sites, because
Q1 reuses the constant (item `state` / later receipt format, and later result format):

> "This result was written by a newer mr-sitting than this Refugium Wallet reads, so it is not taken. Keep every plate and paper of that sitting, and the result file. Keep mr-sitting's last screen open, or the recovery sheet, to compare the result check. Update Refugium Wallet, then import the same result file."

Kept read refusal (now `offline::NOT_A_RESULT`, `pub(super)`, used by `sitting.rs:1217`), unchanged wording:

> "Expected the complete offline result JSON file."

RF-G2 is unchanged (the text is not edited; only its doc comment). Companion edits to the BW spec (`spec.diff`; quoted from the ruling):

- 3.3.1 :398 "v2 file (RF-G2)" becomes "v2 file (RF-G2; by `format`, 4.3: a later result RF-G4u, no result the kept read refusal)".
- 4.3 :517, append after `"refugium-offline-result-2".`: "The import reads `format` right after RF-G1 (3.3.1), before `core` or `receipt`: "refugium-offline-result-1" gets
  RF-G2; any other value that begins `refugium-offline-result-` gets RF-G4u (a later mr-sitting's result); no `format`, or any other value, gets the kept read
  refusal "Expected the complete offline result JSON file." (RV/sitting.rs:1217 @c781624a), never RF-G2. A later mr-sitting that changes `core`, or a receipt
  field that 4.4 says a later receipt format keeps, writes a later `refugium-offline-result-<n>`."
- 4.4 :557, insert after "RF-G5.": "A later receipt format keeps `core_sha256`, `inventory_sha256`, `network`, `test_network_skip`, `wallet_check`, `made_by` and
  an `items` array with at least one entry per inventory item, each with its -1 meaning (a skipped item's `state` stays "skipped-test-network"), so a Refugium
  Wallet from rw-4 (refugium-wallet 55abcd9d) on reaches RF-G4u, not RF-G4 or RF-G5 (one from before rw-4 gives RF-G4 for a later receipt format or
  item `state`, so mr-sitting writes either only once the Refugium Wallets in use carry rw-4); a change that cannot keep them writes a later result
  format (4.3)."
- Row RF-G2 :590 unchanged. Row RF-G4u :593: trigger becomes "(an item `state` not in 4.4's list, a receipt format that begins `refugium-sitting-receipt-` other than
  `-1`, or a result `format` that begins `refugium-offline-result-` other than `-1` and `-2`, 4.3)"; text = the RF-G4u text above.
- Coverage TSV (`tsv.diff`): :105 quote becomes "approval present (RF-G1), v2 file (RF-G2; by `format`, 4.3: "; :160 owner list gains
  `rv_import_later_result_format_keeps_backups, rv_import_not_a_result_file`.
- `plan-gate-backup-workflow.sh cov` (architect, scratch): before exit 0 GATE PASS (205 quotes, 55/55); after (SPEC/COV overrides) exit 0 GATE PASS; plant (new
  spec, old TSV) exit 1 "FAIL coverage quote not in the spec: approval present (RF-G1), v2 file (RF-G2), approval digest (". The coordinator applies both and runs it.
- The merged record `design/FIX_rw_daybreak_create_save.md` quotes the old R13c text (:98, :136, :278, :681, :963): left as it is; this doc carries the new text.

Also in `src.diff` (no holder effect): `import_offline`'s doc comment (`offline.rs:1351-1352`) names RF-G4u in both places (closes `rw-import-offline-doc-rfg4u`);
new consts `RESULT_FORMAT`, `RESULT_FORMAT_V1`, `RESULT_FORMAT_FAMILY`, `NOT_A_RESULT`; the `format` test becomes a four-way match, then the
receipt/core object check (RF-G2).

## 2. RED rows

Rows are in `crates/refugium-view/tests/w2_sitting.rs`. Run on today's code (c781624a plus `tests.diff` only, in a scratch copy
`/scratch/cache/fix-rw-later-formats/red`, a `git archive` of the base with `git init`, committed so nix sees the files; the worktree itself stays clean), from the copy root:

`. ~/bin/jobserver-env && build-at-const-path nix develop .# -c cargo nextest run --locked --build-jobs 6 -j 6 -p refugium-view --test w2_sitting --no-fail-fast -E 'test(/^(rv_import_later_result_format_keeps_backups|rv_import_not_a_result_file|rv_import_unknown_state_keeps_backups|rv_import_later_receipt_format_keeps_backups|rv_import_unknown_state_on_an_si7b_item_keeps_backups|rv_import_refuses_v1_result|rv_import_check_order)$/)'`

Result: rc=100, "Summary 7 tests run: 2 passed, 5 failed, 174 skipped" (log `/scratch/cache/fix-rw-later-formats/red.log`). Line numbers are in the copy (tests.diff applied).

| row | kind | RED on c781624a (fails at; left, right) | GREEN (architect) |
|---|---|---|---|
| `rv_import_later_result_format_keeps_backups` | new | FAIL :5505:9; left `Err(RF-G2 "This result comes from an older mr-sitting ...")`, right `Err(new RF-G4u)` | PASS |
| `rv_import_not_a_result_file` | new | FAIL :5529:5 "the approval file picked as the result"; left `Refused(RF-G2 text)`, right `Refused("Expected the complete offline result JSON file.")` | PASS |
| `rv_import_unknown_state_keeps_backups` | changed (const `RF_G4U`) | FAIL :5472:5; left old RF-G4u, right new RF-G4u | PASS |
| `rv_import_later_receipt_format_keeps_backups` | changed (const) | FAIL :5487:9; left old RF-G4u, right new | PASS |
| `rv_import_unknown_state_on_an_si7b_item_keeps_backups` | changed (const) | FAIL :5643:9; left old RF-G4u, right new | PASS |
| `rv_import_refuses_v1_result` | guard | PASS (must stay PASS) | PASS; plant (v1 branch dropped, `-1` gets RF-G4u) FAILs it at :5301:5 |
| `rv_import_check_order` | guard | PASS (must stay PASS) | PASS; same plant FAILs it at :5798:5 ("2 tests run: 0 passed, 2 failed") |

Expected GREEN after `src.diff` + `tests.diff` (architect): the 7 rows "7 tests run: 7 passed"; `-p refugium-view` 1457/1457 passed (1 slow, 3 skipped);
`-p mr-gui` 877/877 (1 slow, 23 skipped); `cargo clippy --locked -p refugium-view --all-targets -- -D warnings` exit 0; `cargo fmt --check -p refugium-view` exit 0.

## 3. Tests that change

Only the test const `RF_G4U` (`w2_sitting.rs:5455`, now the new text; its doc comment also changes) and the two new rows above. The read-refusal pin at
`w2_sitting_wiring.rs:1659` is a non-JSON file and is unchanged.

## 4. Build gate

From the coordinator's `scripts/build-gate.sh` with rw's section of `scripts/build-gate.conf` (`[refugium-wallet]`, `receipt = full`; rw cargo runs inside
`nix develop .# -c cargo ...` through the conf's own commands):

`bash C/scripts/build-gate.sh <worktree> c781624a --rows 'test(/^(rv_import_later_result_format_keeps_backups|rv_import_not_a_result_file|rv_import_unknown_state_keeps_backups|rv_import_later_receipt_format_keeps_backups|rv_import_unknown_state_on_an_si7b_item_keeps_backups|rv_import_refuses_v1_result|rv_import_check_order)$/)' --rows-expect 7`

Mutation step: the gate runs it (conf `mutation_args = --copy-vcs=true`); survivors are for the grader. Cargo env per `C/briefs/cargo-env-standard-1124.md`,
`--locked`, never `--release`. The coordinator's companion (spec, TSV) is gated separately with `plan-gate-backup-workflow.sh cov` (section 1).

## 5. Review class

`C/scripts/review-class.sh <worktree> c781624a`, run on a temporary commit of both diffs (then reset), rc 0:

```
B funds path (2 files):
  crates/refugium-view/src/create/sitting.rs
  crates/refugium-view/src/create/sitting/offline.rs
D tests/docs/evidence (1 files):
  crates/refugium-view/tests/w2_sitting.rs
---
REVIEW: s1 Opus design/threat slice with executed probes; s2 Sonnet tests-can-fail against mutation-gate survivors.
```

Diffstat: 3 files, 95 insertions, 14 deletions. The architect's track note: one FIX doc and one Opus review session, covering the refugium-view source and tests (rw)
and the coordinator spec/TSV companion.

## 6. WORDING_REVIEW row (mnemonic-refugium `design/WORDING_REVIEW.md`; direct-pushed after the PR merges)

- **RWLF-W1** (rw import refusal RF-G4u, `check_sitting_receipt` and `import_offline` in `crates/refugium-view/src/create/sitting/offline.rs`; source: coordinator
  `agent-reports/architect-rw-later-formats-1214.md` Q1 and Q3, third sentence Brian 2026-12-14 (typed); supersedes RW4-W1's text; status: PROPOSED): > "This result
  was written by a newer mr-sitting than this Refugium Wallet reads, so it is not taken. Keep every plate and paper of that sitting, and the result file. Keep
  mr-sitting's last screen open, or the recovery sheet, to compare the result check. Update Refugium Wallet, then import the same result file."

"Expected the complete offline result JSON file." now shows in more cases, wording unchanged: no row. RF-G2's text is unchanged: no row.

## 7. Journey drivers

`git -C <rw> grep -n -F "<text>" origin/main -- scripts ci` (run at c781624a): 0 hits for each of "older mr-sitting", "newer mr-sitting", "Update Refugium Wallet",
"import the same result file", "Expected the complete offline result JSON file", "refugium-offline-result", "RF-G2", "RF-G4u", "RF_G4U", "restore-sheet shows",
"last screen", "Destroy every plate". Drivers present under `scripts/`: `offline-sitting-journey.py`, `offline_sitting_gui.py`, `visible_wallet_journey.py`,
`test_offline_sitting_journey.py`, `creator-sheet-drill.sh`, `recovery-drill.sh`, `regtest.sh`; `ci/fresh-recovery/`. Expected driver result: unchanged, no helper
re-pin and no drill owed (the architect: `offline-sitting-journey.py` reads only "Result check for the desktop", :251, :576, :755; no mr change).

## 8. Proposed FOLLOWUPS lines (listed only; not appended in this PR; direct-pushed by the coordinator after the merge)

Source `/scratch/cache/arch-rwlf/followups-proposed.md`, `python3 C/scripts/followups-lint.py` rc 0. `closed@0000000` is a placeholder for the merge sha. Line 1 files
`rw-rfg2-newer-outer-format` (never filed) and line 2 closes it after the merge. Lines 3-5 close at the merge; line 6 goes to mr; line 7 is F-1.

- [rw-rfg2-newer-outer-format] status=open grade=I kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-fixdoc-rw4-1214.md#minor--nit refs=rw-rfg4-unknown-state repo=rw :: A result whose outer format is a later refugium-offline-result-N, or a JSON file with no result format (the approval picked as the result), gets RF-G2 "older mr-sitting ... Destroy every plate" (offline.rs:1360-1364 @c781624a); I under grade-daybreak-rw-1214's RW-13 rule; ruled by architect-rw-later-formats-1214 Q1 (RF-G4u, or the kept read refusal).
- [rw-rfg2-newer-outer-format] status=closed@0000000 grade=I kind=ux owner=none filed=2026-12-14 repo=rw :: A later refugium-offline-result-N gets RF-G4u and a file with no result format gets "Expected the complete offline result JSON file.", never RF-G2 (2026-12-14: closed by the rw later-formats FIX; sha = its merge).
- [rw-rfg4u-result-check-after-update] status=closed@0000000 grade=M kind=ux owner=none filed=2026-12-14 repo=rw :: RF-G4u now says "Keep mr-sitting's last screen open, or the recovery sheet, to compare the result check." before the update step (2026-12-14: Brian's sentence, closed by the rw later-formats FIX; the no-sheet residue is rw-result-check-note-unwired).
- [rw-import-offline-doc-rfg4u] status=closed@0000000 grade=N kind=docs owner=none filed=2026-12-14 repo=rw :: import_offline's doc comment names RF-G4u for a later result format and after RF-G4 in the receipt checks (2026-12-14: closed by the rw later-formats FIX).
- [bw-receipt-later-format-integrity-fields] status=closed@0000000 grade=M kind=docs owner=none filed=2026-12-14 :: BW 4.4 now says a later receipt format keeps the RF-G4/RF-G5 fields with their -1 meaning, and 4.3 sends any other change to a later result format (2026-12-14: closed by the coordinator spec companion of the rw later-formats FIX; sha = that coordinator commit).
- [mr-later-result-format-contract] status=open grade=M kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/architect-rw-later-formats-1214.md#q2 refs=bw-receipt-later-format-integrity-fields repo=mr :: A later mr-sitting keeps BW 4.4's receipt fields (core_sha256, inventory_sha256, network, test_network_skip, wallet_check, made_by, items no shorter than the inventory) with their -1 meaning when it writes refugium-sitting-receipt-N; a change that cannot keep them, or that changes core, writes refugium-offline-result-N instead, and only once the Refugium Wallets in use carry the rw later-formats FIX (an older one gives RF-G2's destroy advice for it); a later refugium-sitting-receipt-N or item state only once they carry rw-4 (refugium-wallet 55abcd9d; an older one, such as mr-gui 22b3b5b9, gives RF-G4's destroy advice for it).
- [rw-result-check-note-unwired] status=open grade=I kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/architect-rw-later-formats-1214.md#f-1 refs=rw-rfg4u-result-check-after-update repo=rw :: The note under the result check (crates/mr-gui/ui/round/create.slint:2684 @c781624a) is the pre-spec literal: it names "mr-sitting restore-sheet", which exits 64 without --network and --photo, and gives no route for a sitting with no sheet; spec 3.3.1/E-9's text is built as CreateModel::compare_note (offline.rs:1146) but has no caller in mr-gui. Wire compare_note(<plan network>) into that note.

## 9. Builder notes

- Apply: `git -C <wt> apply /scratch/cache/arch-rwlf/src.diff /scratch/cache/arch-rwlf/tests.diff` (rc 0 on the base). Copy both into the PR description's evidence, not into
  the repo.
- One wording point in `tests.diff` for the builder to leave to review: the doc comment above the test const `RF_G4U` calls Brian's sentence the "fourth sentence";
  the ruling (Q3) and the `src.diff` doc comment call it the third (it is the third of the text's four sentences). Reported to the coordinator; do not change it
  without a ruling.
- Cargo per `C/briefs/cargo-env-standard-1124.md`; `cargo clean` and remove the worktree at the end of the pipeline (not handed on unless the brief says so).
