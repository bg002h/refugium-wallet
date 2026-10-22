# Walk-2 PR 2 spec, r1 fold

- Input: `design/agent-reports/walk2-pr2-spec-r1.md` (0 C / 4 I / 7 M / 2 N, persisted at 82048cc).
- Fold commit: 09df3d7 (`spec: walk-2 PR 2 r1 fold (0 C / 4 I)`). Author: Opus, high effort.
- Artifact: `design/SPEC_ui_refugium_wallet.md` §8.3 and its D24-E23 erratum line; `design/FOLLOWUPS.md`.
  `SPEC_framework_slint.md` unchanged (no finding touches it).

## Findings

- I-1 folded, fact re-verified (mr1 §7 `create` L27459 at 922027fe: "on these origin paths, whatever its
  keys (under the path convention, every card with a seat of the same number at the same round"). Step 1's
  intro now reads "Pick one shape for this setup. In this version a setup has one shape, and Refugium can make
  it only while you have no other Refugium card: another card puts its keys on the same paths (step 3, "Other
  Refugium cards")." Departs from r1's fix text ("Refugium can make one setup for you"), which an owner who
  already holds a Refugium card could read as an invitation; the new text never invites one. P-6 updated
  (wording stays PROVISIONAL under P-6).
- I-2 folded, fact re-verified: `kits.rs` L274-278 (`RoleLettersMandatory`), `inputs` sends
  `heir1=heir:`; run at mr 922027fe, `heir1=heir:` and `cosigner1=cosigner:` each exit 1 with "mr: role
  … lists no seed: its letters are mandatory (`…:LETTERS`)". r1's fix text adopted as written (gate
  condition, text "Tick the seeds <row title> keeps, or remove them.", order no row / role / seeds / seat /
  letter, "last four texts" with places, journey row). Advice lens: removing a Creator row is safe, since mr
  needs no creator role (`--role heir1=heir:B,P` alone reaches the path line, run). D24-E23's summary line
  and FOLLOWUPS P-8 and `walk2-pr2-build-impact` item 5 ("five texts") updated.
- I-3 folded, fact re-verified (`step_open(3)` = `step_open(2) && step2_complete()`, create/mod.rs L897-905).
  r1's fix text adopted verbatim for the journey row's last cell. No build impact (the row now agrees with
  the rail rule).
- I-4 folded, fact re-verified (`step1_changed` resizes seats and clears every key, L471-475). r1's fix
  text adopted with two decisions of mine (new PROVISIONAL P-8b): the step 1 text reads "A change at step 1
  cleared every key record at step 3: paste each again there." (not "A change to the shape": the slot table
  is also a step 1 change, "Key fields after a change"), and a later step 1 change replaces a step 2 text
  with the step 1 text (r1 decided only the other order). P-8's quoted texts and build-impact item 5 updated.
- M-1 to M-7, N-1, N-2 and the design concern: not folded; filed as `walk2-pr2-spec-r1-deferred-minors`
  (`deferred-minor`, ownerless).

## New PROVISIONAL items

- P-8b (owed-to-brian, `walk2-fix-provisional`): the cleared-keys notice's step 1 wording and the
  step-2-then-step-1 rule above. Named P-8b, not P-22, because the framework addendum's §10 already has a
  P-22 (r2 N-1 of PR 1 flagged the same clash for P-18).

## Machine checks (run once in the worktree at 09df3d7's tree)

- `python3 design/agent-reports/ui-spec-create-restore-cite-check.py`: exit 0, `mr citations: 53, misses:
  0`, `rpc misses: 0`.
- `bash ci/code-docs-check.sh`: `code-docs check: ok (201 code files, 321 docs files, 15 listed as code)`.
- `bash ci/run-decision-test.sh`: `run-decision tests: 69 passed, 0 failed`.
- `nix develop .# -c cargo nextest run --locked --workspace --all-targets --no-fail-fast`: exit 0, `597
  tests run: 597 passed (1 slow), 9 skipped`; the spec-reading `wizard_texts` tests pass
  (`spec_texts_are_verbatim` among them). Log:
  `/scratch/code/shibboleth/rw-spec-walk2-pr2-fold-logs/nextest.log`.
- mr probes (`mr 0.1.0-dev (922027fe)`, signet, tip 324700 / 1790985704, attested): owner-heir
  `--role creator=creator:B,P --role heir1=heir: --seat-map B,P`: exit 1, "mr: role heir1=heir lists no
  seed: its letters are mandatory (`heir1=heir:LETTERS`)"; the same with `cosigner1=cosigner:`: "mr: role
  cosigner1=cosigner lists no seed: …"; `--role heir1=heir:B,P` alone: the path line ("create needs a key
  for every seat: … typed @0 at m/270028'/1'/0', typed @1 at m/270028'/1'/1'; …").
- Not run (as the brief says): the frozen D23 and PR 1 plan gates, red on main too. No Slint probe was
  needed (the fold adds no Slint property).

## Not covered

No gate script: the fold prints no command or code block. The new texts are not yet in code, so no test
pins them; the build's RED rows will.
