# Harden S6 survivors (tests only)

Legs added to the existing row test `s6_emergency_plate_line` (crates/refugium-view/tests/create_menu.rs), so no
new row name is chosen. They run the real `api::create` through a `CreateApi` wrapper (`Edited`) that edits mr's
stdout lines, then read `step5().cards`. Spec sentences pinned (design/SPEC_w14s2_s6_kits.md S6-4): "when, and
only when, that kit's `ms1 plates:` line lists both `seed <E>` and `seed <M>`" and "It shows on no other kit."
No STOP: the spec decides all five.

Legs: (1) creator ms1 line edited to `seed B` only; (2) edited to `seed G` (neither letter); (3) an earlier
non-plain `kit creator (co-signer):` kit (ms1 `seed B, seed F`, mk1 `seats @0`) inserted before the Creator's kit:
it gets no line, the Creator's kit gets S6-T4. All three pass on ad11f60.

Each mutant applied as a scratch edit to crates/refugium-view/src/create/mod.rs (restored after), run
`cargo nextest run --locked -p refugium-view --test create_menu -E 'test(=s6_emergency_plate_line)' -j 8`:

- 3918:26 `&&`->`||`: killed (s6_emergency_plate_line) FAIL, leg 1
- 3911:71 `&&`->`||`: killed (s6_emergency_plate_line) FAIL, leg 3
- 3916:71 `==`->`!=`: killed (s6_emergency_plate_line) FAIL, leg 2
- 3911:48 `&&`->`||`: killed (s6_emergency_plate_line) FAIL, leg 3
- 3916:61 `&&`->`||`: killed (s6_emergency_plate_line) FAIL, leg 1
Logs: /scratch/cache/s6-harden-logs/mut-*.log

Gates (logs in /scratch/cache/s6-harden-logs): fmt --check ok; clippy --workspace --all-targets -D warnings ok;
nextest --workspace --locked -j 8: 811 passed, 15 skipped; plan gate `green`: RESULT: 0 failure(s).
Commit 81536c0c (test file only), pushed. Re-run gate (--missed-from takes the prior out dir):
`mutation-gate 81536c0c vs a7fbb7ed: caught 11, MISSED 0, timeout 0, unviable 1 (pass 1 exit 0)`
(10 selected, ambiguity by -F matching 5 rows, plus 2 EXTRA kits.rs mutants the tool added; NOT FOUND 0).

Survivors: 5 killed, 0 equivalent, 0 STOP.
