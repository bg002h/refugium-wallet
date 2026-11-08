# Author report: Preset multi-role spec

Spec: design/SPEC_preset_multi_role.md (commit 706c636, branch spec/preset-multi-role).
Gate: scripts/preset-spec-gate.sh. Brief: coordinator briefs/author-preset-multi-role-spec.md.

## Gate output

Final run on 706c636 (`bash scripts/preset-spec-gate.sh`), rc 0:

```
cites 40, walk texts 4, tests 10, mr rows 12, texts 6, failures 0
```

First run (RED), rc 1, before the cite line numbers were corrected:

```
FAIL cite coord:…architect-preset-multi-role-redo.md:58-58 anchor "Fold: none…" not there
FAIL cite SPEC_ui:4512 card…
FAIL cite SPEC_ui:4570-4571 `owner-heir` | @0 | Owner
FAIL cite SPEC_ui:4554-4556 (as its spoken description…)
FAIL cite SPEC_ui:5046-5047 <role> Creator…
FAIL cite SPEC_ui:4808 a row's number is fixed…
FAIL cite s5:25 It does not change the preset entry
FAIL cite s5:617 preset entry keeps today's letters
FAIL 1 [TBD placeholders left
cites 37, walk texts 4, tests 10, mr rows 12, texts 6, failures 9
```

Self-test (`--self-test`), rc 0:

```
self-test cite: caught (FAIL cite crates/refugium-view/src/create/texts.rs:109-109: anchor "const HEIR_ANYTIME
self-test coordcite: caught (FAIL cite coord:coordinator/agent-reports/s6-walk-notes.md:4-4: anchor "two kits 
self-test walktext: caught (FAIL walk text Q3: not in the walk notes line 5; in no ```text block of the spec)
self-test walkblock: caught (FAIL walk text Q3: in no ```text block of the spec)
self-test test: caught (FAIL test refugium-view create_round::no_such_test_pm: not found)
self-test mrexit: caught (FAIL row PM-02: exit 0, expected 1 (output in /tmp/pmgate-vvoynifp))
self-test mrkit: caught (FAIL row PM-01: kit lines ['kit creator (creator):', 'kit cosigner1 (co-signer):', 'k
self-test mrerr: caught (FAIL row PM-07: err not printed: 'mr: two `--role` values for bob as heir' (output in
self-test wording: caught (FAIL text PT-1: not listed in PM-11)
self-test holder: caught (FAIL 1 [TBD placeholders left)
```

Other gates run on this branch:
- scripts/s4-spec-gate.sh: cites 26, mr rows 34, failures 0 (after the S4 pointer edits).
- scripts/s5-spec-gate.sh: failures 0 (after the S5 pointer edits).
- ci/code-docs-check.sh: `code-docs check: ok (242 code files, 411 docs files, 26 listed as code)`.
- run-decision test: 80 passed.
- No Rust or test file changed, so the cargo CI jobs were not run.

mr: the installed mr is 0.1.0-alpha.1 (93643997). Its kits.rs is identical to the
architect's e329ab29. Two extra probes were run and are in the spec as rows:
- PM-11: heir1=heir:M,F,G, exit 1, "mr: heir heir1's kit spends today…(@1 + @2)".
- PM-12: Co-signer+Executor, heir-card executor:cosigner1, exit 0.

## Rulings vs spec

| Ruling | Where in the spec |
|---|---|
| R1 (Creator holds no other role; a role with no seat is disabled; a preset change unticks it) | §PM-1, PT-1; §PM-2 |
| R2 (one tick set per seat-holding role; a letter is disabled in the row's other sets) | §PM-1, PT-2 |
| R3 (row shape, labels; a new set starts empty; an untick clears its set) | §PM-1, PT-3; §PM-2 |
| R4 (gate: Creator item; letters per role; kit named in K2 form; heir union) | §PM-3, PT-4, PT-5; §PM-4 |
| R5 (one `role` value per ticked role, one token) | §PM-5 |
| R6 (counts and names) | §PM-6 |
| R7 (pointers; build shape) | PE-9; §PM-12 |
| R8 (two-role kit lines) | closed, no action |
| Q2 (item 4 is Build my own's sentence) | §PM-6, AT-ITEM4, PE-6 |
| O1-O6 | §PM-0 scope; O3 in §PM-6 and §PM-12; O4 as FOLLOWUP preset-mr-heir-check-per-kit |
| O7 (s6-emergency-key-own-kit) | still open, owner unchanged |
| Walk Q1, Q3, Q6, Q7 | §PM-3 item 5; PT-1 and the Q3 text; §PM-4; §PM-7 (closes s4-build-s2-1..5) |
| K2 | §PM-6, WT-K2 (closes s4-wd-s1-m1-kit-titles-two-roles) |

Errata PE-1 to PE-9 (§PM-9) each quote the text, give the ruling, and give Brian's
words or the architect's.

Refusal question (§PM-8): of mr's role and heir-card refusals, a Preset request can
reach only PM-09:

> mr: `--heir-card` value 1: the executor names no helper role and no executor role
> without letters …

Every other refusal is either pre-empted by a gate item or one the GUI cannot send.

The drafted texts are PT-1 to PT-6. They are listed in §PM-11 and go to FOLLOWUP
`preset-wording-review`. design/WORDING_REVIEW.md does not exist on this branch, so
the FOLLOWUP holds the list.

## STOPs

- STOP-1: what an heir's card mode becomes after Heir is unticked and ticked again.
  - (a) Keep the mode (today's code). Recommended.
  - (b) Reset it to Sealed.
  - The build waits on this ruling.
- STOP-2: the 18 group A S4 spec Minors, which architect s4-close Q1 gave to this
  phase's spec but this brief does not list.
  - (a) Fold them into this spec.
  - (b) Re-home them to the next S4 spec fold. Recommended.

## Findings

- Minor: the executor-refusal quote in SPEC_ui is stale against mr 93643997.
  Filed as FOLLOWUP `preset-spec-ui-executor-quote` (deferred-minor).
- Minor: O4. mr's heir check runs per kit, not per name, so probe A mints.
  Filed as FOLLOWUP `preset-mr-heir-check-per-kit`. The mr FOLLOWUPS line the
  architect proposed is for the controller to file.
- Nit: the architect report cites walk-note lines wrongly. The s6 "L13" text is at
  L4, and the s5 "L43" text is at L25. Filed as FOLLOWUP `preset-architect-walk-cites`.

## Not covered

- Everything §PM-14 lists:
  - screen layout and spoken texts;
  - whether a rule is wise;
  - the GUI's own gate, which is unbuilt;
  - the 580-run heir table, which was not re-run;
  - FOLLOWUPS closures;
  - cites written without `(at …)`;
  - the new tests, which do not exist yet;
  - the S6 kits spec;
  - the toolkit manual.
- The Rust CI jobs were not run locally (no code changed).
- Owed by the controller, because it is in another repo: the coordinator catalog
  row for scripts/preset-spec-gate.sh, in
  coordinator/scripts/catalog/refugium-wallet.tsv.

Counts: Critical 0, Important 0, Minor 2, Nit 1; STOPs 2
