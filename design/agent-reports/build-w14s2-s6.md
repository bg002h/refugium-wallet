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
