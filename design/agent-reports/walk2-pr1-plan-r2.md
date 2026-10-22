r2: 0C/4I/3M/1N

# Walk-2 PR 1 plan review r2 (`design/PLAN_walk2_pr1.md` + D24-E32, head 553e163)

- Reviewer: independent, Opus, medium effort. Worktree `rw-plan-walk2-pr1-r2` (detached
  at 553e163). Brief: coordinator `briefs/walk2-pr1-plan-r2.md` with
  `review-brief-template.md`.
- Scope: the whole plan and D24-E32, with the r1 fold `fddd353..4009d6c` read line by
  line, against the tree the plan builds on (48d9f8b code, Slint 1.18.1 registry source).
- Tags: [e3e9ed2] = the plan's first draft; [4009d6c] = the r1 fold (Opus, high).

## Machine checks run

- `bash scripts/plan-gate-walk2-pr1.sh`: exit 0. `plan-walk2-pr1-check: 60 passed, 0
  failed`; `plan-gate-walk2-pr1: 21 passed, 0 failed`; all nine red proofs and the
  broken-filter proof pass; code-docs ok (197 code files, 310 docs files); run-decision
  68 passed. Matches the authors' numbers (docs count 309 to 310: this branch's reports).
- `i-slint-backend-testing` 1.18.1 has `init_no_event_loop` (lib.rs L37) and
  `mock_elapsed_time(Duration)` (lib.rs L86), as the test seams say.
- Read against the code: `node_screen.rs` (the `start` / `connect_ended` flow the I-1
  fold rewires), `node.rs` (`begin`, `finish_connect`, `cookie_note`), `restore_round.rs`
  L129-137 (`RestoreBridge.opened` only calls `RestoreModel::open`) and L253-256
  (Restore's inputs are refused while any job runs), `RestoreModel::open` (Synced gives
  step 2, nothing else changes), `round_screens.rs` L1603-1990 (the G4 tests), L3123-3210
  (`mr_panel_widget_lines`), `parts.slint` (`SelectableText`, `PanelLines`, `MrPanel`,
  `RoundPage`).

## r1 Importants: closure

- I-1 closed: "Names" (mr-gui) gives `resolve_default(remembered)`, the copy-then-closure
  in `start`, `install` and `set_cookie_paths`; S4c's GREEN names it. No other caller
  resolves the default (grep: `node_screen.rs` L85-173 only; the refugium-view tests pass
  their own closures).
- I-2 closed: S4a/S4b/S4c build plain elements with the D24-E32 look; S5a converts them.
- I-3 closed: G4's rule and the S4a row give the second loop's rewrite; the helpers
  exist (L318, L332, L343, L1527, L1538).
- I-4 closed, one residue (M-1 below): the Windows seam and each row's gating.
- I-5 closed for the first-run line (but see I-1 below: the same row still cannot see a
  note or the job line).
- I-6 closed: `save_remembered` at every Synced; rows and mutant agree.
- I-7 closed: harness in S5a RED, guard rows listed, each with a build mutant; the
  Flickable and FocusScope mutants are the corrected ones.

## Important

### I-1 [e3e9ed2; its states rewritten by 4009d6c, the gap kept] `node_form_selectable_blocks` never shows a field note or the job line, so its build mutant cannot fail

Location: S5a row `node_form_selectable_blocks` (Expected: '"Not used until you press
Connect." and the running job's line are plain `Text`'; Catches: "a field note or the job
line made a block"); S5a Build mutants: "the cookie note a `SelectableText`
(`node_form_selectable_blocks`)".

Failure: the four states are Not connected, U1 at the start-up try, Synced with Show
details open, and Tip old. `Node::cookie_note` / `port_note` show only while Synced and
the field differs from the latest Connect's (`node.rs` `differs_note`: `(Synced,
Some(l)) if differs(l)`); in the Synced state the field is the Connect's own path, so no
note shows in any state. The job line shows only while a job runs (`NodeForm`'s `if
NodeBridge.job-running`); no state holds a job. So the named mutant passes the row, and
the implementer protocol makes that a certain STOP at S5a's GREEN ("a build mutant that
does not fail its row"); the Catches cell is never exercised.

Fix text (the row's Expected, replacing "Synced with Show details open;"): "Synced with
Show details open, then Cookie file edited to `/other` (the note "Not used until you
press Connect." shows under it, and the latest Connect's path shows as a remembered row)
and then a Connect started and held (its first reply not released: the running job's
line shows, the state is still Synced, so the Connected line and the challenge line
still show);". The Catches cell and the mutant are unchanged; add to S5a's Build mutants
"the running job's line a `SelectableText` (`node_form_selectable_blocks`)".

### I-2 [e3e9ed2] `continue_after_synced_connect`'s Restore case cannot catch the `RestoreBridge.opened()` mutant, and its setup order is refused

Location: S4b row `continue_after_synced_connect` ("the start-up try held, Restore step 2
opened with the card typed, the try ends Node not reachable → … pressed: Restore step 2,
the card kept"; Catches "a Continue that calls `RestoreBridge.opened()` (Restore back at
step 2 with the card cleared)"); S4b Build mutants ("Continue to Restore through
`RestoreBridge.opened()`"); reading R-6.

Failure: `RestoreBridge.opened` runs only `RestoreModel::open` (`restore_round.rs`
L129-137), which sets the step to 2 when the node is Synced and touches no entry. After
the Synced Retry, the mutant therefore gives "Restore step 2, the card kept", exactly what
the row expects: the mutant passes, a certain STOP at S4b's GREEN, and the Catches text
("the card cleared") is not what `opened` does. Separately, "the start-up try held, Restore
step 2 opened with the card typed" cannot be done in that order: while any job runs
Restore's inputs are refused (`editable` → `inputs_gate`, `refugium-view` `restore/mod.rs` L314-318: `Gate::off`
while `job_line()` is some), so a card typed during the held try is dropped.

Fix text (the row's Restore case, replacing it): "no start-up try yet: "Open a setup from
its plates" (Restore step 1, Not connected), Continue, the card typed at step 2, Continue
to step 3; then the start-up try started and held, released giving Node not reachable
(U2) → Node screen → Retry, Synced → "Continue to Open a setup from its plates"; pressed:
Restore step 3, the card kept". Catches, replacing the `opened()` clause: "a Continue
that calls `RestoreBridge.opened()` (Restore back at step 2: `RestoreModel::open` gives
step 2 while Synced)". R-6 unchanged (it holds: from step 3 on, `opened` resets the
step).

### I-3 [e3e9ed2] `node_form_order` never shows the challenge line, so its build mutant cannot fail

Location: S4a row `node_form_order` (Tip old: "the same, then the state's text; Retry;
Show details"; Catches "today's order (the challenge above Connect; no network line)");
S4a Build mutants: "the challenge back above Connect (`node_form_order`)".

Failure: the challenge line shows only after "Show details" is pressed (closed at start,
§4.2.1 "Layout"), and the row never presses it nor lists the line among its parts. On
the GREEN build the network line exists, so the mutant (the challenge line moved above
Connect, gated or not) leaves every listed part in order: it passes the row, a certain
STOP at S4a's GREEN.

Fix text (append to the Tip old case): "; then "Show details" pressed: the challenge line
"Signet challenge: …" below "Hide details", and below every part above it". Mutant
unchanged.

### I-4 [e3e9ed2] `mr_panel_widget_lines` breaks when the panel's top lines become blocks, and no rule covers it

Location: "Existing tests it contradicts" (no line for it); inventory row parts.slint:306
(S: `panel-top`, amber notice); `crates/mr-gui/tests/round_screens.rs` L3123-3210.

Failure: the test finds the `mr: no --keys` line as an element of type `Text`
(`.find(|e| e.type_name().as_deref() == Some("Text"))`, L3196) inside a box of type
`ActionNotice` (`boxes("ActionNotice")`, L3194). Built as the inventory says,
`MrPanel`'s `for t in root.view.top: ActionNotice` becomes `SelectableNotice` (a
read-only `TextInput`), so both lookups fail. It is not in the greps, not in the
"expected to pass unchanged" list, and not a `has_label` case: the implementer meets an
existing test outside the list that fails (a STOP) or rewrites it unguided. The plan also
does not say which step converts the shared parts' notices (`MrPanel`'s top lines,
`GuardedField`'s refusal, parts.slint:127, :306): S5a builds the parts, S5b the screens,
and converting them at S5a adds Tab stops before S5b's G8 rewrite.

Fix text (add to "Rules for what the greps cannot list"): "`mr_panel_widget_lines`
(`round_screens.rs`): in S5b's RED commit its `mr: no --keys` lookup takes
`type_name() == Some("TextInput")` and its notice boxes come from
`boxes("SelectableNotice")` in place of `"ActionNotice"`; its icon, band and
above-the-lines assertions are unchanged. The shared parts' amber notices (`MrPanel`'s
top lines, `GuardedField`'s refusal) become `SelectableNotice` in S5b's GREEN, not S5a's;
S5a converts only the Node form's and the status bar's texts."

## Minor

- M-1 [4009d6c] `cookie_read_failure_kinds`: "The two `from_raw_os_error(21)` / `(13)` cases with their literal texts are `#[cfg(unix)]`" names two of three raw-errno cases; `(13)`, not a folder → `PermissionDenied` is in neither list (on Windows 13 is `ERROR_INVALID_DATA`, kind `Other`). The seam's general rule ("a case built on a Unix errno … is `#[cfg(unix)]`") decides it; say "the three". Fails closed: Windows CI red before the PR leaves draft (conditions: the implementer follows the row over the seam).
- M-2 [4009d6c] `SelectableHarness`'s layout is not placed: `selectable_text_tab_leaves_block` needs a button just before and just after the first `SelectableText`, the drag and wheel rows need the blocks inside the `RoundPage`; "Names" lists only the components and properties. Any placement passes the rows; name it.
- M-3 [e3e9ed2] `continue_pressed` "navigates there, and then calls that screen's own opener", the reverse of every opener in the UI (`BalanceBridge.opened()` then `navigate`, balance.slint L217, L226, L283; restore.slint L342); `start_read` does not read the route, so either order works. Say "calls the opener, then navigates", as the app does.

## Nit

- N-1 [4009d6c] "PROVISIONAL items" still says "Built as the spec writes them (FOLLOWUPS `walk2-fix-provisional`, owed-to-brian)" for P-1 and P-3, which the fold's FOLLOWUPS edit marks ratified 2026-10-22.

## D24-E32

No finding. Its items agree with §4.2.1 and §5.5 as marked (checked (1) to (5), (12),
(15), (19), (20) against the body text and the code they rest on). No PROVISIONAL choice
gives a wrong result: (1) keeps the place only on a second navigate to the open Node
screen; (2) moves no focus off the Node screen; (3)'s `str::lines` reading drops at most a
path. Taste is Brian's.

## Fold accounting

Of this round's 0 C / 4 I / 3 M / 1 N, 0 I come from the fold 4009d6c (Opus, high); I-1's
states were rewritten by it, keeping a gap that was already in e3e9ed2. M-1, M-2 and N-1
come from 4009d6c; M-3 is pre-existing.

## Deferred minors in touched text (re-graded)

The fold changed the implementer protocol and S5a's RED (text of r1 M-5) and S4b's
opening (near r1 M-3): `walk2-pr1-plan-r1-deferred-minors` M-5 (compile-failing REDs)
still yields the same GREEN whichever way it is read, and M-3 (focus after a Retry off
the Node screen) is untouched; both stay Minor. M-1, M-2, M-4 and N-1's text did not
change. No spec text changed, so no spec deferred minor is re-graded. None is now C or I.
