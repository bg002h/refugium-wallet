# Preset survivor hardening (head 8a5e83d, pushed to build/preset-multi-role)

Tests only; no production code touched. Logs: /scratch/cache/preset-harden-logs/.

## create/mod.rs:2239:38 `||` -> `&&` in toggle_kit_letter (HARD): killed
Test `survivor_toggle_kit_letter_guard` (crates/refugium-view/tests/create_round.rs). Pins SPEC §PM-1
("Each set is a label and today's A to P ticks"; one set per ticked seat-holding role): a letter outside
A to P, and a letter for a role the row does not tick, change nothing.
GREEN on 53a45fb tree (green1.txt: PASS). RED with the scratch edit (red1.txt: FAIL); edit reverted.

## create_round.rs:1476:46 `==` -> `!=` in rows (mr-gui): killed
This is `.position(|r| *r == role)` that sets CrSet.role, so a screen would send the wrong role index back.
Test `survivor_row_sets_carry_their_role_index` (crates/mr-gui/tests/create_round_behaviour.rs), pins §PM-1
(sets in order Creator, Co-signer, Heir, each with its own ticked letters). GREEN (green1.txt), RED with the
scratch edit (red2.txt); edit reverted.

## Gates
- nextest --workspace --locked -j 8: 836 passed, 15 skipped (full.txt); clippy --all-targets -D warnings: 0; fmt: clean.
- `plan-preset-gate.sh green` in `nix develop .#` (FOLLOWUPS=design/FOLLOWUPS.md): RESULT 0 failure(s), rc 0 (gate-nix2.txt).
  Outside the nix shell it failed only clippy-windows (no mingw) and deny-self-test (no cargo-deny): environment, not code.
  The static S6 DISP failure from the build report no longer shows (0 failures).
- Mutation re-run, fresh out dir /scratch/cache/mutation-gate/preset-harden, 8a5e83d1 vs e791435e:
  caught 3, MISSED 0, timeout 0, unviable 0. The `--missed-from` selection had one AMBIGUOUS row (the 1476 mutant also
  matched its sibling 1470:42 `==`->`!=`); both siblings and the 2239 mutant are in caught.txt.

Counts: 0 Critical, 0 Important, 0 Minor; killed 2, equivalent 0, STOP 0.
