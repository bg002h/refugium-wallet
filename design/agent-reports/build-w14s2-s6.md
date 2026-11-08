# Build report W14S2 S6 kits (uncommitted)

S0: done, gate s0 RESULT: 0 failure(s) (log /scratch/cache/build-w14s2-s6-logs/gate-s0.out).

G0 (c216b1f): row passes on base; heir-half and co-signer-half mutants each fail (outputs in the commit message).
G1 RED 84ab084, GREEN: view 3 of 3 pass, gui s4c_bmo_step5_mint_button_mints passes; mutants: Preset arrays also renamed (fails), intro left as step 5's (fails).
G2 RED 3fd4f6d, GREEN: view package 477 of 477 pass (log green-g2.txt); s4/s5/s6 spec gates 0 failures (g2-s*-gate.txt); SPEC_ui bullet added (+3 lines), S4 spec cites 5115->5118 and 5140->5143 re-pointed; FOLLOWUPS s6-no-card-line-executor-kit and s6-spec-r2-m1 closed. Mutants (g2-mutants.txt), each killed by at least one of the two rows: role word on every title; two-kit no-card form with one executor kit; "Helper" role word; demote on any plain card; check only a plain helper card; match any role. One test fix of my own new row (notes[1] to any note) before GREEN.
G3 RED 218ae4b, GREEN: view package 478 of 478 pass before a clippy-only refactor (collapsed if, doc comment), create_menu 89 of 89 after; mutants (g3-mutants.txt) all killed by s6_emergency_plate_line: line whenever the Creator has an emergency key; E and M swapped; line left out of spoken.
G4 RED a09c120, GREEN: view 479 of 479; mutant (closing line on the Preset entry too) killed; the drawn order (after end note, before Saved to) is G7's.
G5 RED a96a1c1, GREEN: view 480 of 480; mutants killed: label tied to the Preset entry; saved flag before the write; label cleared by a same-card Mint. (c) per-kit save leg is G6's.
G6 RED 85768cd, GREEN: view 481 of 481; mutants (g6-mutants.txt) all killed: role mapped to cosigner; state keyed by token alone; state before write; replace question skipped; trailing line break missing. Leg (e) plain-card bytes: a plain card's text is its notes by the same code (kit_save_text reads KitCard.notes); the model cannot be fed a plain card, so it is not run through the model.

## G7 (RED 2269016, GREEN 561b9e7)
RED: s6_kit_page_on_screen failed at `no element labelled "Save this kit's notes"` after "Backup kits" was asserted.
GREEN: row passes; mr-gui nextest 250 passed 15 skipped (screenshots unchanged). Mutants all killed (1 test run: 0 passed, 1 failed): per-kit button to open-save; saved line above buttons row; closing line above end note; K3 line on every card; reason line on a card. fmt, clippy clean. FOLLOWUPS s6-r3-i1 closed.
Note: the fixture builder is named `s6_minted` (FOLLOWUPS text said `fm01c_on_screen`; a helper name, not a TRACE row).

## Finish (fresh builder)

Report committed 73e9082; draft PR #88 opened ("W14S2 S6: kits", body from logs/pr-body.md plus per-job local CI results).

### CI run 42475984620 diagnosis
The two attempts failed differently, not both at link time.
- Attempt 1 (runner refugium-wallet-ci-linux-2, target dir /home/runner/cargo-target-5): nextest 811/811 passed, doctests passed, then the clippy step failed with E0599/E0061 in refugium-view tests (`set_role` not found; `toggle_kit_letter` "takes 3 arguments but 2 supplied"). The diagnostic's "method defined here" points at `/home/runner/cargo-target-5/unwrap-plant/crates/refugium-view/src/create/mod.rs:2220` (the 3-argument form is the preset-multi-role branch's API, not this branch's).
- Attempt 2 (runner refugium-wallet-ci-linux, /home/runner/cargo-target-4): link failure, undefined symbols from libmr_gui-7d94b1aeb266643a (hidden symbols of std/core drop glue and slint_generated*), the same class: a stale crate artefact from a different tree reused as fresh.
Cause: scripts/check-unwrap-deny.sh copies the tree to $CARGO_TARGET_DIR/unwrap-plant and runs cargo clippy there with the same CARGO_TARGET_DIR. Cargo hashes a path crate by its workspace-relative path, so the plant's artefacts (of whatever branch's CI ran the deny job on that runner) carry the same hash as the real crates and a later build of this branch reuses them. Not a defect of this branch's code.
Reproduction (local, fresh target dir): run the unmodified script from the preset-multi-role checkout (CARGO_TARGET_DIR=T), then `cargo clippy --locked --workspace --all-targets -- -D warnings` on this branch with the same T: exit 101, 143 error lines, create_menu 61 errors and create_round 70 errors (the counts in CI attempt 1). Same sequence with the fixed plant target dir: exit 0, 0 errors. Logs: /scratch/cache/build-w14s2-s6-logs/repro4.log (bad), repro8.log (good).
Caveat: in my repro the unfixed script's last step (the unplanted run in the real tree) also ran in the shared dir; for the fixed run I removed that line from a temp copy, as it builds the checked-out tree (the same tree CI then builds), which is not the contamination.

### Fix (repo change, test first)
- RED commit: scripts/check-unwrap-deny-plant-target-test.sh (stub cargo records CARGO_TARGET_DIR per call) fails: 3 planted calls not in <shared>/unwrap-plant-target.
- GREEN commit: check-unwrap-deny.sh runs the plants with CARGO_TARGET_DIR=<target>/unwrap-plant-target. Test passes; --static-only and --self-test pass.
- Not done, needs a decision: the new test is not wired into .github/workflows/ci.yml (brief: no .github edits). Proposed: add `bash scripts/check-unwrap-deny-plant-target-test.sh` after line 383 of the "deny, codec check, unwrap deny" job.
- Runner state: caches in cargo-target-4/5/... (and probably others) already hold poisoned artefacts of the plant tree. Merged-fix CI may still hit them once. Proposed clean-up (needs Brian's go, I changed nothing): on each Linux runner, remove `/home/runner/cargo-target-N/unwrap-plant` and `/home/runner/cargo-target-N/debug/.fingerprint/{mr-gui,refugium-view,refugium-node}-*` plus matching `debug/deps/*{mr_gui,refugium_view,refugium_node}-*` and `debug/incremental/{mr_gui,refugium_view,refugium_node}-*`; or simply delete each cargo-target-N/debug.
- Other open risk: the same script's CI neighbours (saveload-p1 and preset-multi-role runs failed on tests, not link; not investigated).

Findings: 0 Critical, 0 Important, 1 Minor (new test not wired into CI).
