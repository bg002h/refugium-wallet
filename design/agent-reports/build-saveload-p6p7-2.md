**⚠ Both groups built and pushed, but `green-group P6` and `green-group P7` each end with one FAIL: `checker --after <G>` on `GONE SL-E14` (SPEC_ui still holds "and stores nothing but the scan record", which the plan assigns to P4). Needs a controller decision; I did not edit SPEC_ui or the plan.**

# build-saveload-p6p7-2 report

Restart after the earlier builder's STOP. Worktree /scratch/cache/build-saveload-p6p7/wt, branch build/saveload-p6p7, started at 375062d4df5de882a048421065ed010239caed4b (architect names folded). Draft PR: bg002h/refugium-wallet#100.

## Log (appended as I go)

- RED P6 committed and pushed (bd92c4cf): `red P6` printed `ok RED P6-save_file: 2 rows run, all fail`, `ok RED P6-save_load_behaviour: 1 rows run, all fail`, `RESULT: 0 failure(s)`. Failures read: the two view rows panic at the stubs' `unimplemented!("P6")`; the gui row fails at its `T25 is on screen` expectation (no line), not at a compile or setup error.
- GREEN P6 first cut written: `synced_component`, `SaveDialog::synced_warning`, slint `save-to-warning` and `synced-line`, bridge wiring. Test-setup fix at GREEN: Save does not create a missing folder (the rows' first run failed with "No such file or directory"), so rows `sl6_synced_warning` and `slp6_gui_t25_on_screen` create their `Dropbox` folder first.
- GREEN P6 committed and pushed (b86d5d87). `green-group P6` printed: GREEN P6-save_file 2 pass; P6-save_load_behaviour 1 pass; the CHANGE tests of behaviour (1), keyboard (1), round_screens (3), create_round_behaviour (3) pass; **`FAIL checker --after P6: GONE SL-E14 still present in design/SPEC_ui_refugium_wallet.md after P6`**, RESULT: 1 failure(s). See "Gate problem" below.
- Mutation gate P6 (`MUTATION_GATE_OUT=/scratch/cache/build-saveload-p6p7/mg-P6`, base 34b9b5eb, `-f` model.rs and texts.rs): 9 mutants, 9 caught, 0 missed, 0 timeout, 0 unviable. No survivors, no equivalents.
- D-11 pair checked with zxcvbn 3.1.1 in a scratch crate (offline): `correcthorse` 2, `horsestaple9` 3, `\u{e9}Q7#vK9!pZ2` 4, `QQ7#vK9!pZ2x` 4, `abcd1234` 0, empty 0, `correct horse` 3 (the other rows' PW is therefore not weak).
- RED P7 committed and pushed (1cf1551a): `red P7` printed `ok RED P7-save_file: 2 rows run, all fail`, `ok RED P7-save_load_behaviour: 1 rows run, all fail`, `RESULT: 0 failure(s)`. Failures read: view rows at the stubs' `unimplemented!("P7")`; gui row at its `T26 is on screen at the dialog's opening` expectation.
- `bash scripts/deny.sh`: outside `nix develop` it fails with "no such command: deny" (cargo-deny is only in the devShell); inside `nix develop .# -c bash scripts/deny.sh` after adding zxcvbn it ends `advisories ok, bans ok, sources ok`, rc 0. Cargo.lock gained exactly zxcvbn, fancy-regex, bit-set 0.8.0, bit-vec 0.8.0, itertools, time, time-core, deranged, num-conv and powerfmt (the plan's list); no existing version moved (the only removed lines are dependency names re-written with a version suffix because bit-set/bit-vec now exist twice).
- GREEN P7 committed and pushed (d8baf3b7): `green-group P7` printed GREEN P7-save_file 2 pass, P7-save_load_behaviour 1 pass, the four CHANGE groups pass, and again **`FAIL checker --after P7: GONE SL-E14 ...`** (the only failure; the SL-E2 GONE line and `CRATE P7 zxcvbn` pass). FOLLOWUPS `saveload-crates` set to `closed (GREEN P7)` with a "P7 part closed" line.
- Mutation gate P7 (`mg-P7`, same base and files): 22 mutants (includes P6's, since the base is 34b9b5eb), 22 caught, 0 missed, 0 timeout, 0 unviable. No survivors, no equivalents.
- origin/main moved (rw#94, rw#96 merged; rw#97 still OPEN, its head is now c8b37897, not the 34b9b5eb this branch carries). Merged origin/main as its own commit (8724791a), clean, no conflicts, pushed. Reran: `green-group P7` (same result: all rows and CHANGE tests ok, only the SL-E14 FAIL), `static` (`RESULT: 0 failure(s)`, rc 0), fmt, clippy --workspace --all-targets --locked -D warnings (rc 0), ci/code-docs-check.sh ok (264 code files). I did not rerun the full workspace nextest after the merge (it ran before it: 950 passed, rc 0); CI on the head covers that.
- Local CI before the merge: fmt ok; clippy -D warnings rc 0; `nix develop .# -c cargo nextest run --workspace --locked -j 8` 950 passed (1 slow), 16 skipped; ci/code-docs-check.sh ok; `RUSTDOCFLAGS=-D warnings cargo doc --no-deps --document-private-items --workspace` fails as it does at base (97 errors across refugium-node, refugium-view, mr-gui; FOLLOWUP w14s4-rw-doc-baseline) but none in a file this change touched (grep of the error locations for saveload/model.rs, saveload/texts.rs, save_load.rs, save_dialog.slint: none). I did not run the base's count for a per-crate ratchet.

## Gate problem (the one open item)

`green-group <G>` runs `checker --after <G>`, which checks the GONE quotes of every group up to G. The plan gives `ERRATA SL-E14 P4` and `GONE SL-E14 design/SPEC_ui_refugium_wallet.md and stores nothing but the scan record`, so the checker fails for P6 and P7 until P4 has edited SPEC_ui. P4 (and P5) are not built on this branch (P3 is on another). Nothing in P6 or P7 touches SPEC_ui or can satisfy this. Every other line of both gates is ok. Question for the controller: accept the SL-E14 FAIL as expected until P4 lands (it clears when P4's edit is merged), or have P4's SPEC_ui edit brought in. I took neither course.

## What was built

- `saveload/texts.rs`: `T25`, `T26`, `T27` appended after `T29` in the spec's words; module doc updated; `slp1_texts_match_spec`'s list gained the three (the Names block's one earlier-row change).
- `saveload/model.rs`: `pub fn synced_component(&str) -> Option<&str>`, `SaveDialog::synced_warning`, `pub fn weak_password(&str) -> bool`, `SaveDialog::weak_warning(&self, mr_codec::api::Network) -> Option<&'static str>`, exactly the signatures in "Names for P6 and P7". `refugium-view/Cargo.toml` + `Cargo.lock`: `zxcvbn = { version = "3.1.1", default-features = false }`.
- mr-gui: `SaveLoadBridge` callbacks `save-to-warning` and `password-warning`, wired in `save_load::wire` through a probe `SaveDialog` (the latter with `refugium_view::create::run::NETWORK`); `SlSaveDialog` gets `synced-line` right under "Save to" and `weak-line` right under "Password again" (above T3), both amber, body-min, word-wrap.
- Rows (names as the plan's TRACE rows): `sl6_synced_warning`, `slp6_sync_component_list`, `sl7_weak_password`, `slp7_weak_rule` in `crates/refugium-view/tests/save_file.rs`; `slp6_gui_t25_on_screen`, `slp7_gui_t26_on_screen` in `crates/mr-gui/tests/save_load_behaviour.rs` (with a small `item` helper).
- FOLLOWUPS `saveload-crates` closed (P7 part). No other entry names P6 or P7.

## Notes for the reviewer

- Row details beyond the plan's cells, all derived from SL-E25 / SL-E26 and the Names block, none chosen: SL-E25's "nothing trimmed" is tested with `/a/ Dropbox/w.dat` and `/a/Dropbox /w.dat` (both none); `OneDrive-Work` and `OneDrive -` (no trailing space) are none; `Mobile Documentſ` is none (ASCII case only). `slp7_weak_rule` also fixes "Password again is not checked" in `sl7_weak_password`.
- The gui rows' "under" checks compare the y of text items (T25 between the "Save to" field and the "Password" label; T26 between the "Password again" label and T3).
- Save does not create a missing folder, so the two rows that save under `Dropbox/` create it first.
- Not covered locally: the Windows job, xvfb and regtest jobs (a draft PR skips Windows; I did not dispatch `ci.yml`); the rows only use `Path::join` so the separator-splitting is exercised with both `/` and `\` literals on every platform.
- Papercut filed: `bash scripts/deny.sh` outside `nix develop` fails with "no such command: deny".
- No model ids, secrets or email written. No `.github/` edit by me (the merge brought main's own).

Counts: 0 Critical, 1 Important (the SL-E14 gate FAIL for P6/P7, needs a decision), 0 Minor; 5 commits pushed (RED P6, GREEN P6, RED P7, GREEN P7, merge of origin/main), PR 100 (draft).
