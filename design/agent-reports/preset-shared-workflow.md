# Presets in the shared sitting workflow

Wallet commit `d9efebb57b19c13a45a4f0b387228c26c2bbeb86` routes a fresh preset card through People and roles, Refuges, and the shared offline sitting. Continuing from the card creates its signers in first-use order, assigns B onward, and sets each seed to grow from root 1. The creator can edit names, roles, seed sources, and letters. Signer removal requires removing the refuge that depends on that person. The spending terms of a named refuge come from mr's preset catalog.

The first screen supports selecting multiple policies before continuing. Shared quorum signers and heirs retain their identities across policies. Reopening the chosen card preserves subsequent edits. Selecting a different starting preset initializes a new configuration. Existing manual-preset drafts retain their manual route and seat assignments. New preset drafts use schema 4 so older readers reject them.

## Evidence

- All 309 tests in the refugium-view library, create_menu, and create_round targets passed. The new cases check all six WSH and Taproot catalog templates, absolute and relative locks, default seed ownership, and persistence of name, role, source, and letter edits. They also cover a four-policy mixed seat mapping, rejection of a draft with an altered threshold, and reopening a legacy preset draft.
- The mixed-policy mint test calls the real mr codec with public test records. An owner/heir Taproot refuge and a 2-of-3/heir WSH refuge mint together and register two and four signer seats respectively. The fixed public records exercise the editable seed-source path.
- Three selected Slint integration tests passed. The fresh setup test presses the displayed 2-of-3 card, opens People and roles, exports a real plan, checks B–E, their roles and derivation seats, and presses Continue to mr-sitting. A recording helper receives that plan path. The two companion cases cover legacy preset rows and the Build my own helper launch. These runs use a scripted Core, a test display backend and a stub terminal/helper. They do not exercise a physical camera, terminal screen, hardware wallet, or funded transaction.
- `cargo clippy --locked --offline -p refugium-view --lib -- -D warnings` passed.

Run the model coverage with `cargo nextest run --locked --offline -p refugium-view --lib --test create_menu --test create_round`. Run the GUI cases with `cargo nextest run --locked --offline -p mr-gui --test gui_tests -E 'test(w2_wire_preset_reaches_sitting) | test(w2_wire_export_spawns) | test(h11_gui_preset_fills_the_rows)'`.
