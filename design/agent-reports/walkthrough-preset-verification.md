# Preset spending-path editor verification

Six tests passed in nextest run `8790c35c-82cd-4252-8d5a-b8e61dc51820`. The checks used the current wallet working tree, with debug assertions enabled. Three regression tests were added to `crates/refugium-view/tests/create_menu.rs`.

- Opening and closing Edit preserved the exact template and shapes file for every catalog preset. Changing the heir deadline used the same absolute Origin height at two different tips. Editing a threshold, relative heir wait, or solo owner delay produced the expected explicit template and preserved its descriptor wrapper. The real codec minted both owner-delay variants using public signet fixture keys.
- Custom terms survived a draft round trip. Out-of-range catalog overrides, disagreement with stored path fields, edits through a closed editor, malformed heights, zero heir waits, and thresholds outside the number of signers were refused. Changing a WSH heir deadline in a combined wallet retained the remapped seat indices and the neighboring Taproot policy.
- Changing the heir deadline invalidated an already issued offline approval, closed the Check and mint rail entry, and refused to accept the original preview again. Source review found that the earlier implementation retained the approval. The implementation now invalidates pending approvals on model changes.

The reviewed UI has separate Apply and close and Cancel actions. The callback checks both the active step and the particular refuge’s file-edit lock. I checked those controls in source. The six tests exercise the model and codec, not physical mouse or keyboard input.

Reproduce with `cargo nextest run --locked -p refugium-view --lib --test create_menu -E 'test(walkthrough_catalog_) | test(shared_sitting_tests)'`. This filter covers the three added tests and three pre-existing preset tests. The broader suite separately reported a former Step 5 rail expectation that needs to be reconciled with the new sitting gate.
