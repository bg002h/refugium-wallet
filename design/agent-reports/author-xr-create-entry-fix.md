# Author report: FIX_xr_create_entry_shapes (xr fix stream, FIX-rw-2 + FIX-rw-3)

Brief: coordinator `briefs/xr-fix-rw-23-author.md` (with `briefs/xr-fix-rw-common.md`).
Base 569889ab4b47530f2957b480206b6ed9c376c5d8; branch `fix/xr-create-entry-shapes`.
Dev tree (not the branch): /scratch/cache/xr-create-entry-dev; logs /scratch/cache/xr-create-entry-logs.

## Running notes

- RED on base + rows (no production change), `create_menu`, `-E 'test(/^xr_/)'`: `7 tests run: 0 passed, 7 failed`
  (red1.txt). Reasons: A2 `left: [HotColdSeed]`; round trip `left: [None, None, None, None]`;
  switch `left: Some("B,F,P,G")`; draft `seat_map Some("B,F,P,G"), step 2 gate Gate { enabled: true, reason: None }`;
  B mint `left: (1, true)` "job text None"; B path line "mr: create needs a template, or --template-preset NAME";
  B2 `left: ["refugium-shapes-<pid>-0.txt"]`.
- GREEN with the amended A patch, A2 edit, B patch, B2 edit: `7 tests run: 7 passed` (green1.txt).
- The A rows are adapted into `create_menu.rs`, reusing its `add_path`, `letters`, `creator_seed`,
  `emerg`, `heir_seed`, `G4_TIP` (the rows' `TIP`, same value) and `NOW` (same value); one
  `xr_s7_bmo_vault` helper replaces the two copies of the Build my own Vault setup. The A2 row
  inverts the reviewer's evidence assertion (it pinned the bug) and adds a second half (tick in
  Build my own, switch, request `hot_cold_seed` false) so the request filter has a row.
- The B2 row (`xr_s10_shapes_write_fails_after_create_leaves_no_file`, mine) runs itself in a
  child under `/bin/sh -c "trap '' XFSZ; ulimit -f 0 && exec ..."` with TMPDIR a fresh empty
  directory: `create_new` succeeds and the first write fails with EFBIG. `#[cfg(unix)]`.
- The draft row is tightened (deviation from the grader's text, same name): it loads the draft into
  the same model, which holds kept Preset seats, and asserts the ruled result (seats `[None; 4]`,
  step 2 gate off with "Choose the seed for Key 1 of 3."). The grader's row accepted the holder's
  own seats too, which the s7 OQ-1 ruling ("starts empty") does not. GREEN run: "after load and
  return: seat_map Some(",,,"), step 2 gate Gate { enabled: false, reason: Some("Choose the seed for Key 1 of 3.") }"
  (green2.txt), the grader's run 2 line exactly.
- A2 GREEN prints: "Preset entry, Guided, offers: []" and "Preset entry after a tick: offers [], request hot_cold_seed false".
- Full workspace nextest on the dev tree (all four fixes + rows, before fmt): `1056 tests run: 1054 passed (2 slow), 2 failed`;
  the 2 are SIGTERM, not assertion failures: `s4_refuges_gate_order` (54 s) and `round_no_call_on_mock_time` (172 s).
  Rerun alone: `2 tests run: 2 passed (2 slow)` at 232 s and 236 s wall; load average was 77-99 on 24 cores
  (other sessions). Neither test reaches the changed code paths (entry switch, consents, shapes file).

## Findings

- M-1 (Minor; inputs) Both cited patches fail `cargo fmt --all --check` (a CI linux step):
  `fix-s7-I1-amended.patch` splits `self.preset_kept = Some((std::mem::take(&mut self.seats), self.first_words.clone()));`
  over two lines, and `I-1-red-rows.patch` has two over-long lines (`assert!(!std::env::temp_dir().exists(), ...)`,
  `press(&mut m, ...)`). The FIX carries the rustfmt forms (same tokens; `cmp` of the assembled
  tree against the fmt'd dev tree: same for draft.rs, mod.rs, run.rs, create_menu.rs). The gate's PA1 plant matches the one-line form.
- M-2 (Minor; inputs) The report cites the S4-1 sentence at `SPEC_w14s2_s4_create.md:73`; at the base
  (and 5fb33a1b, the file is unchanged by #105) it is L74. The FIX cites L74.
- M-3 (Minor; inputs) The grader's draft row was weaker than its own ruling (see above); tightened.
- N-1 (Nit; handoff) The coordinator's script catalog (`scripts/catalog/refugium-wallet.tsv`) needs a row for
  `scripts/xr-create-entry-fix-gate.sh`; I do not edit the coordinator repo. Proposed row:
  `refugium-wallet	xr-create-entry-fix-gate.sh	scripts/xr-create-entry-fix-gate.sh	Gate of FIX_xr_create_entry_shapes.md (xr FIX-rw-2+3): red runs the seven RED rows on the base plus the row blocks and requires each to fail for its reason; proof builds every block, requires the rows to pass, seven plants to fail, the holder text in the spec delta to equal SHAPES_FILE_TEXT, then full CI (linux, policy, regtest clippy); self-test drops the B2 row's assertion and must FAIL. Does not cover xvfb, windows, regtest runs, G-13 (CI). Needs nix develop .#.	FIX=design/FIX_xr_create_entry_shapes.md [BASE=<sha>] scripts/xr-create-entry-fix-gate.sh red|proof|self-test|all`
- `s4_refuges_gate_order` is as slow on the base: the gate-red tree's binary (base + rows only),
  `--exact s4_refuges_gate_order`: real 4m24s, user 1m04s (load ~108). Proof tree under nextest: 260 s. Not a regression.

## Gate runs (`FIX=design/FIX_xr_create_entry_shapes.md nix develop .# -c bash scripts/xr-create-entry-fix-gate.sh <mode>`)

- red: `RESULT: 0 failure(s)` (all seven rows RED for their stated reasons; /scratch/cache/xr-create-entry-logs/gate-red.txt).
- proof: `RESULT: 0 failure(s)`, `proof rc=0`: 7 rows pass, text check "one text", seven plants (PA1, PA2, PA2O, PA2R,
  PBP, PBM, PB2) each fail their row, every CI step ok (fmt, nextest `1056 tests run: 1056 passed (5 slow), 16 skipped`,
  nextest sitting `331 tests run: 331 passed (3 slow), 15 skipped`, doc, clippy x4 incl. windows-gnu and test-regtest,
  deny self-test, codec-check + self-test, sitting-feature-check + self-test, unwrap-deny + plant test, run-decision-test,
  code-docs-check on the proof tree and on this checkout) (gate-proof.txt).
- self-test: `FAIL B2 (broken row): ...`, `RESULT: 1 failure(s)`, exit 1, as intended (gate-self.txt).
- The blocks in the committed FIX equal the blocks the proof run extracted (`diff -r`: identical).

## Decisions taken as code or test design (not product points)

- A2's filter sits in `consent_offers` and in `inputs()`'s Preset branch (so the Mint's recorded consents, run.rs:295,
  are filtered too and a preset card's Save never waits on the tick). The tick stays in `consents`, so Build my own has it
  again on return: this follows from the report's fix text ("filtered", not cleared); the row asserts it.
- The S2 spec sentence quotes the text in double quotes (the reviewer's draft had '<SHAPES_FILE_TEXT>'; the text holds an
  apostrophe, and the spec quotes holder texts in double quotes).
- The B2 row is `#[cfg(unix)]` (said in the gate's "does NOT cover").

No STOP: nothing here is undecided by the report, the brief or the spec.

Counts: Critical 0, Important 0, Minor 3, Nit 1.
