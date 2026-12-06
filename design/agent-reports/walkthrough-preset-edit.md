# Editing spending paths created by a preset

Reviewed wallet `59e4825a` and the catalog in mnemonic-refugium `c592759d6`. Brian and Liz need an Edit button on each existing path. Opening and closing the editor must preserve the exact wallet, including the descriptor wrapper, all locks and seat assignments.

## Current behavior

`create.slint` hides Edit for catalog refuges, `CreateModel::open_editor` rejects them, and `Plane::path_mut` filters them out. Underneath, `menu::derive::template` remaps the immutable codec template onto the actual seat indices. Removing the first two guards alone leaves the model immutable. Removing all three can make an edit visible while the descriptor continues using the original terms. Clearing the catalog marker instead would invoke a different compiler which always emits `wsh`, uses `or_i` and may use `multi`. The catalog also contains Taproot variants, `or_d` disjunctions and quorum `thresh` fragments.

The catalog deadline is an absolute Origin height of 1,260,000. `Path::after_value`, `nb_refusal` and `nb_phrase` special-case that constant. The generic editor offers blocks *after mint* and UTC dates. Passing the absolute value through that field would misstate the time basis. The relative primary heir on the three-of-five wallet instead starts with `older(65535)` on each deposit.

## Implementation design

1. Keep the catalog identity and immutable legacy-draft validation. Open an editor for each catalog row. Offer only controls the catalog compiler can honor, with their time basis visible. The solo owner has no threshold to change. To support editing that row, allow a real change such as a deposit wait and preserve its unconditional default. Quorum thresholds and the heir’s absolute deadline or relative deposit wait are natural editable terms. A required heir delay must stay enforced. Keep Add/Remove separate from the requested edit of an existing path.
2. Represent the edits as validated typed overrides. Apply them to the original wrapper, branch tree, key operators and final seat mapping. A single source of terms should drive the row summary, shape export, guard checks and approval. Use a named `preset` declaration only for the original terms and identity seat mapping. For an edit or remapping, emit the exact explicit template. Compile through the actual codec before approval. An owner-wait change may require a typed Miniscript expression on the WSH left arm to preserve the enclosing combinator’s type. Verify WSH and Taproot separately.
3. Preserve each refusal/invalidation on an actual change. Incomplete or invalid fields must block export even if their parse returns `None`. Reuse `plane_changed` for invalidating wallet approvals and seat-key bindings. The unchanged editor open/close should leave the plan intact. If editable values are persisted, introduce an explicit customized draft representation. Prior drafts claiming an exact named policy must continue to refuse altered thresholds. On reload derive the template and run range checks again.

## Evidence and acceptance

Ran the existing locally built model test executable with filter `shared_sitting_tests`. All three passed, including the existing all-six catalog-equality and combined seat remapping checks. This establishes the starting behavior, not a test of new edits.

For the change, open and close Edit on all six presets and compare descriptor template and shape declaration byte-for-byte. Change the Origin height for owner-heir and its Taproot counterpart and assert the expected `after` value at two different tip heights. Verify changing a threshold or wait changes only the intended branch, survives draft reload, and invalidates the earlier handback. Exercise unchanged and edited paths together in a combined preset with non-identity indices. For supported owner waits, mint the changed policy in both wrappers through the codec. Verify a cleared/malformed delay or a no-lock heir cannot export. Retain the negative draft tampering test for exact catalog declarations.
