r3: 0C/0I/1M/0N

# Walk-2 PR 1 plan review r3, fold-scoped (`git diff 8367bf0..3fa0e10`, PR #49)

- Reviewer: independent, Opus, medium effort. Worktree `rw-plan-walk2-pr1-r3` (detached
  at 3fa0e10). Brief: coordinator `briefs/walk2-pr1-plan-r3.md`.
- Scope: only the brief's two questions. Everything else was settled by r1 and r2.
- Fold under review: 8d55252 and b1a6e0b (Opus, high), record
  `walk2-pr1-plan-r2-fold.md` at 3fa0e10.

## Machine checks run

- `nix develop .# -c bash scripts/plan-gate-walk2-pr1.sh` at 3fa0e10, clean tree: exit 0,
  `plan-gate-walk2-pr1: 29 passed, 0 failed`; checker `64 passed, 0 failed`; code-docs ok
  (197 code files, 312 docs files); run-decision 69 passed; all 17 checker red proofs and
  the broken-filter proof pass; filters match 1, 0, 0, 3, 0, 0, 0, 4. This matches the
  fold record.
- The "witnesses" part can fail. Its eight red proofs each exit 1 and print their line:
  i1/i2/i3/elapsed reverted (a state cut from Expected strands its map line),
  catches-unwitnessed, build-unwitnessed, g11-row-missing (the `G\d+` fix: a G11 table
  row dropped is seen) and i4-row-unfiltered. I also read `check_witnesses`. It
  anchors each map line's mutant in the Catches cell or the Build-mutants text, and its
  state in Expected. It requires a witness for each top-level Catches item (or a modelled
  tag), and k Build-only witnesses for a row named k times. The shortest anchors in the
  TSV are 15 and 20 characters, so no fragment covers everything by accident.
- CI file change (b1a6e0b): the map is added to `ci/run-decision.sh` CODE_DOCS and to
  both of ci.yml's path filters, as the coverage map is. The PR #49 description says
  "CI files changed", naming b1a6e0b.

## Question 1: r2 I-1 to I-4 closure, and the fold's own text

- I-1 closed. The row's Synced state edits Cookie file to `/other` and then holds a
  Connect. Checked against the code: `node.slint` L130 shows the cookie note
  `if NodeBridge.cookie-note != ""`, and L142 shows the job line `if
  NodeBridge.job-running`. `ScriptedCore::hold` (`fake.rs` L130) holds the next call, and
  the fake's cookie check passes with no `Step::Cookie` in front, so the held Connect
  reaches its first RPC. Spec §4.2.1 shows the Connected line "While the node state is
  Synced", and `begin` keeps Synced. The list shows the latest path as a row "while the
  list holds a path other than the field's text" (spec L1033). The new Build mutant
  (the job line as a `SelectableText`) is witnessed.
- I-2 closed. The case now runs: Restore step 1's Continue is always enabled
  (`continue_enabled`, `1..=3 => true`), and the card is typed before any job, so
  `inputs_gate` is on. `start_up_connect` can run after install. `RestoreModel::open`
  gives step 2 while Synced, so the `opened()` mutant gives step 2 against the row's
  step 3. The Catches text now says what `opened` does.
- I-3 closed. Tip old now presses "Show details", and the challenge line is placed
  below "Hide details" and every part above it. The moved-challenge mutant fails.
- I-4 closed. `mr_panel_widget_lines` (L3123-3210) finds its top line by
  `find_by_accessible_label(.., "mr: no --keys")` filtered on the type. That works
  because the fold's "Names" sets `SelectableNotice`'s `TextInput` `accessible-label` to
  its text (the panel's own input is labelled with the joined text, so it does not
  match). `walk1_i1_panel_text_and_icons` (L3434): filtering the read-only inputs on
  `accessible_value == copy_all()` leaves exactly the panel's input. Its icon loop only
  looks inside the bands, so the top notice's icon above them changes nothing. G9, G10
  and G11's tables agree with the tree (the gate). The coverage map's two added row names
  are rows of S5b's table and filter.
- The class sweep's rewritten rows. `round_screens_selectable_blocks`'s new
  `held_run(Held::Rescan)` window: `held_run` (L2107) waits for `ELAPSED_0` and holds
  `rescanblockchain` in phase Rescan (`watch.rs`: `amber` true, `elapsed` set from
  `long_start`). So "step 6's amber line and its elapsed-time lines show" holds, and
  (elapsed-block) can fail. The other rewrites (`node_screen_keeps_focused_block_in_view`'s
  scroll assertion, the dropped "a block per line", the moved guard-row note, the Build
  mutants restricted to shown rows) add no case that cannot be built.
- No new Critical or Important in the fold's text.

## Question 2: the seed-rule refusal under a Node form field

### M-1 [e3e9ed2 / spec §5.5 text, pre-existing] §5.5's Node form "exactly" list omits the seed-rule refusal that the inventory makes a block

On the Node form, Port and Cookie file are `GuardedField`s (`node.slint` L112, L124).
Their seed-rule refusal is `parts.slint:127` (`if root.message != "": ActionNotice`). The
inventory makes it S `field-refusal`, from §5.5's "every refusal", and the r2 fold's rule
converts it in S5b's GREEN. §5.5's "On the Node form … the selectable blocks are
exactly" list names only "Port's refusal". That is the range refusal `Port: from 1 to
65535.`, a `Note` at `node.slint` L118. So the built form has one block that the
"exactly" list does not name, and no row shows it.

Grade, by the likelihood test: Minor.
- (1) Nothing gives a wrong result. The field is refused and cleared either way; the
  only question is whether the refusal's text can be selected, and the build's answer
  (selectable) is the one §5.5's general rule and Brian's ruling ("text on screen must
  be selectable") give.
- (2) No printed command fails.
- (3) Seeing the gap needs a holder who types or pastes seed-like words into Port or
  Cookie file, and who then tries to select the refusal. Each is unusual. The plan
  already decides the build (the inventory row and the I-4 rule), so the implementer has
  nothing to choose. At most a STOP at S5b, if it reads the spec's "exactly" over the
  inventory.

Fix text, if Brian wants it later (deferred-minor):
- Spec §5.5, after "Port's refusal,": insert "a field's seed-rule refusal (§4.6.1),".
- Plan S5a `node_form_selectable_blocks`: add to the U1 state "and seed-like words
  typed into Cookie file (its seed-rule refusal shows)". Add that refusal to the
  "exactly" list as `field-refusal`, "(a block from S5b's GREEN; at S5a a plain
  `ActionNotice`)". Or leave the row alone, and add the Node screen with that refusal
  to S5b's `round_screens_selectable_blocks` table.

## Fold accounting

Of this round's 0 C / 0 I / 1 M / 0 N, none come from the r2 fold 8d55252 / b1a6e0b
(Opus, high). M-1 predates it (the plan's first draft e3e9ed2 and the spec's §5.5
text), and the fold author routed it here.
