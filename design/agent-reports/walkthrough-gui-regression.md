# GUI regression checks for Seeds and keys

31 targeted GUI and model tests passed in nextest run `1cfc4d19-8bff-486e-8c0a-57a8646c0d99`. The change touches tests only. All three existing page-key scrolling tests passed without edits.

A planned sitting now has a visible **Export the plan and start the sitting** action and no pre-handback sibling-card checkbox. Tests exercise each seed's letter controls; a sitting-owned seat has no key-entry field. In a mixed-source wallet, only the externally supplied seat displays its key-entry control. Attempting to open Check and mint from the unapproved sitting is refused.

The tests separately exercise the record-only workflow, including entering its mint summary and using either mouse or keyboard to operate the sibling-card checkbox at both tested window heights. The assertions for keyboard focus and for scrolling above the action bar are intact.

The model's step-four heading list remains a section inventory used by the GUI. The test checks the actual headings and controls shown on screen for the wallet-sitting branch.

Reproduce with `cargo nextest run --locked -p mr-gui -p refugium-view --test gui_tests --test create_menu -E 'test(create_menu_behaviour::) | test(page_keys_create::) | test(s2_bmo_rail_gates_pages_and_bar)'`.
