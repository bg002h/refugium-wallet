# Walk-2 PR 3 spec, r1 fold

- Input: `design/agent-reports/walk2-pr3-spec-r1.md` (0 C / 4 I / 5 M / 0 N, persisted at a23a473).
- Fold commit: 5a05525 (`spec: walk-2 PR 3 r1 fold (0 C / 4 I)`). Author: Opus, high effort.
- Artifact: `design/SPEC_ui_refugium_wallet.md` §8.3 and the PR 3 header (PROVISIONAL list, build impact);
  `design/FOLLOWUPS.md`; `scripts/spec-walk2-pr3-check.py`. `SPEC_framework_slint.md` unchanged (no finding
  touches it).

## Findings

- I-1 folded, fact re-verified (`refugium-view/src/create/keys.rs` `normalise` at af08994: any non-empty text
  the seed rule, the `@<k>=` label rule and the SLIP-132 check do not refuse gives `record()`, a bare xpub and
  `[FP]xpub` included). r1's fix text adopted for "What Mint makes" item 2's Key record column (fingerprint
  when the text after `[` up to the first `/` or `]` is 8 hex digits, lower-cased; "mk1 plate" for `mk1` in
  any case; "entered (mr reads it at Mint)" otherwise; "not yet" with no record). Item 5's Copy repeats the
  column, unchanged. Probe: mr 922027fe refuses `@0=[9A6A2580]tpub…` at Mint ("the record's xpub is at depth
  3, … export the key at m"), as "mr checks every record at Mint" says. FOLLOWUPS P-22's text updated.
- I-2 folded, fact re-verified (`run::Called` at af08994 carries no tip; the example Mint's kit notes carry
  `--height 324700 --time 1790985704`, the request's tip). r1's fix text adopted for Minted items 1 and 3 and
  the re-Mint bullet's list of what stays; I added "(the latest Mint that mr answered with a card, whose panel
  step 4 shows)" so a later Mint giving a card at a later tip is decided too (its panel, hence its tip, replace
  the earlier, as the existing replace rule does). Build impact 11.
- I-3 folded, fact re-verified (`ui/round/create.slint` `Step4` at af08994: `FirstWordChecks`, node opener,
  working line, job text, consents, Guided consent, then `has-shown`, so the consents stand above the refusal).
  r1's fix text adopted (order before Minted; row 4 "tick `--same-seed` above"). The Minted state's place of
  the node, working and job lines was left open: decided as P-24 below. Build impact 10.
- I-4 folded as r1's fix text: the re-Mint part lists "its lead [D24-E26], failure lines and code-1 reason
  line first", agreeing with build impact 5.
- M-1 to M-5 and the design concern (ungraded): not folded; filed as `walk2-pr3-spec-r1-deferred-minors`
  (`deferred-minor`, ownerless).

## New PROVISIONAL items

- P-24 (owed-to-brian, `walk2-fix-provisional`): on a Minted card, after the Minted section come the
  first-word checks, the node line, the working line and the job line, the consents and the Guided consent
  text, then "This Mint was refused". Reason: the review fixed only the order before Minted; the same order
  keeps row 4's "above" true in both states.

## Machine checks (run once on 5a05525's tree)

- `python3 scripts/spec-walk2-pr3-check.py`: exit 0, 125 `ok`, 0 `FAIL` (mr `0.1.0-dev (922027fe)`). Extended
  with 18 checks: the Key record cell rule on seven field texts, the example fingerprints in mr's Minted
  text, the request's tip in the kit notes, and eight spec texts for I-1 to I-4 plus "below" gone. RED: a
  spec copy with row 4's "below" restored gives exit 1, `FAIL spec text, I-3 row 4` and `FAIL spec text,
  row 4 no longer says 'below'`.
- `python3 design/agent-reports/ui-spec-create-restore-cite-check.py`: `mr citations: 52, misses: 0`,
  `rpc misses: 0`.
- `bash ci/code-docs-check.sh`: `code-docs check: ok (206 code files, 342 docs files, 18 listed as code)`.
- `bash ci/run-decision-test.sh`: `run-decision tests: 72 passed, 0 failed`.
- `nix develop .# -c cargo nextest run --locked --workspace --all-targets --no-fail-fast`: exit 0, `641 tests
  run: 641 passed (1 slow), 9 skipped`. Log: `/scratch/code/shibboleth/rw-spec-walk2-pr3-fold-logs/nextest.log`.
- No Slint probe was needed (the fold adds no Slint property).

## Not covered

The check script reads spec text and mr's output; it does not cover layout, rendering or the build (the new
texts are not yet in code; the build's RED rows will pin them).
