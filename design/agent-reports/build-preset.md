**⚠ STOP at G2 (undecided name): no accessor for the classic pill's disabled state and reason.**

Question (one): `pm_s4_classic_needs_lock` must show "classic disabled with A2's reason" (SPEC PM-13 A2 / PM-10), but the model has only `set_refuge_classic(r, on)` and `refuge_classic(r) -> bool`; the plan's "Names" lists no accessor for the reason, and the mr-gui has no classic pill yet, so the text has nowhere to be read or shown. The plan (r3-m2) says this row has "no new items to stub", which cannot hold if the reason is asserted. Needed from the architect: the accessor's name and signature (proposal: `CreateModel::refuge_classic_reason(&self, r: RefugeId) -> Option<String>`, None when enabled), where the text constant lives (proposal: `CLASSIC_NEEDS_LOCK` in `create/menu/path.rs` or `texts.rs`), and whether `set_refuge_classic(r, true)` on a disabled pill is a silent no-op (proposal: yes, "a click is ignored"). Nothing else in G2 is undecided: A1/A4/A7/A11/A12 texts and conditions are fully in the S4 spec (A12: the emergency remedy only when the Creator has an emergency key and n == 17; the existing 18-seed leg of `gate_limit_legs` then loses the remedy).

State: G0, RED G1, GREEN G1 committed and pushed; G2 not started (tree clean).

# build-preset report (appended as I go)

PR #87 (draft), branch build/preset-multi-role, base a7fbb7ed.

- G0 done. Note: `plan-preset-gate.sh static` fails with 1 failure on this base: "deferred-minor with no disposition: s6-preset-kit-save" (FOLLOWUPS has the S6 entry already, but S6's code and the plan's two S6 DISP lines come in only with the S6 merge, per the plan). red/green-group modes do not run that check. Not touched; expected to clear when S6 is merged and DISP lines added.
- RED G1 committed: gate 'RED G1: 1 rows run, all fail' (pmp_texts_in_spec_ui: the pointer sentence is missing); create_texts_are_the_specs also fails (empty stubs).
- GREEN G1 committed: green-group G1 0 failures; create_step2_page_order pass. Spec gate cites into src files are re-pointed in each GREEN commit (python script).

Planted mutants at G1: none listed for G1 in the plan.
Counts: groups done 2 of 9 (G0, G1); STOP 1; Critical 0, Important 0.
