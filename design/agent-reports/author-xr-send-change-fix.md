# Author report: FIX_xr_send_change_refuge (s10 C-1, Send's change stays in its refuge)

Brief: coordinator `briefs/xr-fix-rw-1-author.md` (+ `briefs/xr-fix-rw-common.md`). Base
569889ab4b47530f2957b480206b6ed9c376c5d8. Branch `fix/xr-send-change-refuge`. Logs under
`/scratch/cache/xr-fix-rw-1-logs/`.

## Progress log

- Grader's `C-1-fix.patch` applies at the base (`git apply --check` ok). Kept as written; two doc
  comments updated (`BuildCall.change`, `change_request`) so they no longer say "member (0, 0)'s
  R" alone. Regenerated in a/b form as block D.
- Decided from the code: every member label mr writes at the pin ends `; shape k (id ...)`
  (mr-codec 32dab04 `app/export.rs:2533-2540`, "Plan D9 (c): the shape's display id ends the
  head"), so the no-shape-part case occurs only in constructed fixtures; it fails closed at the
  existing No member (0, 0) state (row `send_change_no_shape_part`).
- Fast row is possible without Core: `tests/send.rs` `watching_set` takes a constructed kept list,
  `Recording` records `AddressRequest.shape`, the scripted Core records `deriveaddresses` params.
  RED on base (`fast-red-1.txt`): `2 tests run: 0 passed, 2 failed`, the two stated messages.
- Regtest row RED on base (`reg-red-1.txt`): change `bcrt1q3mry4g...` (Everyday) vs
  `bcrt1q6crat9cs...` (Vault). GREEN with block D (`reg-green-1.txt`): 1 passed.
- fmt and clippy (regtest features, all targets) clean on base + all blocks.
- Plants on base + all blocks (`plant-{shape,pick,none}.txt`): PSHAPE (request without `shape`)
  and PPICK (pick ignores the shape) each fail the fast row (`1 passed, 1 failed`) and the regtest
  row (Review absent: "Refugium (mr) and Bitcoin Core derived different addresses for member
  (0, 0), index 0. ..."); PNONE (the `shape.is_some()` guard removed) fails
  `send_change_no_shape_part` case "member (0, 0) without one".

## Findings (for the coordinator)

- **M-1 (spec assembly, S1).** The s10 "Fix text (spec)" replaces a phrase that ends "Build's
  tip"; its replacement ends with two more sentences ("On a card with one shape ... after R.
  Change never leaves the From member's refuge."). Substituted literally, the passage's existing
  tail "(its first call; no second tip read); an "Addresses disagree" ... (*pending* MD23-15)."
  would follow "refuge." and dangle. The FIX keeps that tail attached to "Build's tip" and puts the
  two sentences after "(*pending* MD23-15).". No word is new; only the order. Confirm or rule.
- **M-2 (MD23-15 placement, S2).** "On a card with two or more shapes, member (0, 0) here is the
  From member's own shape's." is placed at the end of the MD23-15 item (after "...which this
  round's Receive member is."). The report says only "gains". Confirm or rule.
- **M-3 (spec silent on the shape-less label).** S1's "whose label's last `; ` part (`shape k (id
  ...)`) equals the From member's", read literally, would let two labels with no shape part match
  on some other last part. The code (`shape_of` + the `shape.is_some()` guard) and row
  `send_change_no_shape_part` follow the grading report (no shape part -> No member (0, 0)). mr at
  the pin always writes the part, so a holder cannot reach it. No spec sentence was added (a new
  wording would be a STOP); the coverage map traces it to the report's ruling.
- **N-1 (track).** The grading report lists FIX-rw-1 as "full track" (OQ-1 open then); the brief
  says small-fix now that Brian ruled. The FIX says small fix.
- **N-2 (names).** The two fast rows' names are mine (`send_change_stays_in_its_refuge`,
  `send_change_no_shape_part`); the regtest row's is the brief's. Code names, not holder-visible.
- **N-3 (outside this FIX, recorded in its section 11).** On a card with several seatings, each
  seating's member (0, 0) of shape k carries the same `shape k` part; Build takes the first, as
  Receive does. The Addresses-disagree text names "member (0, 0)" but not its shape.

## Gate runs

- `all` (`/scratch/cache/xr-fix-rw-1-logs/gate2.log`): `RESULT: 0 failure(s)`. Every RED row
  failed on the RED tree for its stated reason (RED-1 `2 tests run: 0 passed, 2 failed`; RED-2
  `1 test run: 0 passed, 1 failed`, change at Everyday `bcrt1q3mry4g...`; RED-3 `regtest: FAIL ...
  regtest_send_change_stays_in_its_refuge`, `nextest exited 100`); proof tree: RED-1 `2 passed`,
  RED-2 `1 passed`, `regtest: Core 310100: 17 of 17 rows passed`, `regtest: Core 260000: 3 of 3
  rows passed`; PSHAPE, PPICK, PNONE each fail as section 7 states; CI: fmt, nextest
  `1051 tests run: 1051 passed`, nextest sitting `331 tests run: 331 passed`, doc, four clippy runs,
  both test-regtest checks, deny/codec/sitting/unwrap-deny (and self-tests), run-decision-test,
  code-docs-check: all ok.
- An earlier `all` run (gate1) went red on a gate bug (an extra `)` after the shape label in four
  expected strings); fixed in the script, rerun as gate2.
- `self-test` (`gate3.log`): `FAIL PSHAPE fast (broken row): ...`, `RESULT: 1 failure(s)`, exit 1:
  the expected red.
- Not covered (script header): windows job, xvfb job, G-13; spec and FOLLOWUPS prose.
- Owed to the coordinator: a row for `scripts/xr-send-change-fix-gate.sh` in coordinator
  `scripts/catalog/refugium-wallet.tsv` (another repo; a row is added to this repo's
  `scripts/README.md`).

Critical: 0, Important: 0, Minor: 3, Nit: 3
