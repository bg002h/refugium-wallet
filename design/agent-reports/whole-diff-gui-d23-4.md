wd-d23-4: 0C/0I/3M/3N

# Whole-diff adversarial review: GUI lane D23, phase D23-4 (PR #31)

Reviewer: Opus, medium effort, independent of the implementer and the STOP
decider. Head e53afc0, base origin/main 618eb222, read-only in
`/scratch/code/shibboleth/rw-build-d23-4`. Builds, tests and mutations ran
on a scratch clone (`review-d23-4-copy`) with its own target dir
(`review-d23-4-target`), both under `/scratch/code/shibboleth/` and removed
at the end. Every cargo command ran through `nix develop .#`.

**The question:** does this diff build exactly what D23-4 requires, by the
spec, and could any test or gate in it pass when it should fail?
**Answer:** yes, it builds what D23-4 requires. I found no test that cannot
fail. Every mutation I ran was caught, and so was every Catches cell the
implementer and the decider ran. There are three Minors and three Nits,
below.

## What was run

| Check | Command / action | Result |
|---|---|---|
| Phase rows + neighbours at head | `cargo nextest run --locked --workspace --no-fail-fast -E '(binary(restore_check)) \| (binary(node_screen) & test(=node_states_6_7_9_reach_other_screens)) \| (binary(restore_behaviour)) \| (binary(behaviour))'` | `Starting 41 tests across 4 binaries`; `41 tests run: 41 passed, 6 skipped` |
| RED honesty | checkout 6135751; `cargo build --locked --tests -p refugium-view -p mr-gui --keep-going` | exit 101; E0432 unresolved `refugium_view::restore` and `mr_gui::ui::RestoreBridge`, E0599 no `Route::Restore` (both enums); all of `restore_check`, `restore_behaviour`, `node_screen`, `behaviour` and mr-gui lib test fail to compile. The RED commit holds only tests plus `shell.rs`'s `routes_round_trip` line |
| RED to GREEN test diff | `git diff 6135751 f442e1a -- crates/*/tests` | no assertion weakened. The rail check got stronger (bare title became `"Step <n>, <title>, "` label prefix); one recorder assertion was added; the rest is clippy/fmt |
| Row names | test fns vs plan D23-4 tables; `plan-d23-coverage.py --filters D23-4` | all 25 planned names exist exactly; "default 25" |
| Pins | `git diff --stat` | no `Cargo.toml`/`Cargo.lock`/vendor change in the phase; nothing to pin |
| STOP 1's mr runs (re-run) | `mr 0.1.0-dev (922027fe)`, `mr verify CARD --network signet --keys "@0=PLATE0" "@1=<p>"` ± `--seat-check SC0 --seat-check SC1`, p = FOREIGN1, OTHER1 | FOREIGN1: exit 1 "mr: the seating rule fails: plate 2 at seat @1's path m/270028'/1'/1' carries fingerprint 9a6a2580, but the card declares 5d388376 …" both ways. OTHER1: "verify: passed, but seats @0, @1 are only filled: …" without, "mr: seat @1: plate 2 has sc:2048-1dbe-…, not `--seat-check` value 2 …" with. All four match the decision record |

### Mutations (scratch clone, each applied, run, reverted)

| # | Mutation | Caught by |
|---|---|---|
| A | `call_panel` uses `LegendContext::Default` instead of `Restore` | `check_missing_plate_refused_at_verify` FAIL |
| B | `after_seat_label` accepts `@=` (the `end == 0` guard removed) | `restore_plate_entries` FAIL |
| D | `state_of`: `last == VERIFY_PASSED` becomes `last.starts_with(VERIFY_PASSED)` (S5-2 shown as S5-1) | `check_s5_2_not_every_seat_tied`, `check_plate_of_another_wallet` FAIL |
| G | `shell.slint` start button no longer calls `RestoreBridge.opened()` (Restore never skips step 1) | `restore_screens_render_model` FAIL (line 126, step 2 expected) |

Run by the implementer or decider, and not re-run here: results kept across
E18/E25, Check gated on Synced only, export at the session tip, a tip read
before verify, and the four STOP-row mutations.

### One mutation each row catches (by inspection, beyond the runs above)

- `restore_card_line_mr1`: a case-sensitive `starts_with("mr1")` (its `Mr1`/upper-case cases).
- `restore_card_capitals_and_spaces`: lower-casing or removing spaces from card values ("passed as typed").
- `restore_blank_lines`: refusing an empty line or entry, or sending it.
- `restore_digest_field`: accepting 15 or 17 digits, or hyphens.
- `restore_digest_sent_without_spaces`: sending the digest with its spaces.
- `restore_digest_empty_allowed`: `Some("")` for an empty digest.
- `restore_set_id_in_digest`: a field that refuses the set id itself (it asserts no refusal, then mr's text).
- `restore_plate_entries`: B above; normalising a plate's case.
- `restore_seat_check_entries`: stripping `--seat-check` before the backticks.
- `restore_request_fields_exhaustive`: any non-default extra field (it destructures exhaustively).
- `check_s5_1_checked`: Watch disabled on Checked.
- `check_s5_2_not_every_seat_tied`: D.
- `check_s5_3_nothing_to_watch`: treating empty descriptors as Checked.
- `check_s5_4_export_refused`: panel order swapped (export's first).
- `check_missing_plate_refused_at_verify`: A; running export after verify code 1.
- `check_s5_5_verify_refused`: no `mr repair` legend.
- `check_set_id_and_digest_lines`: taking the last `card digest: ` line ("card digest: matches") instead of the first.
- `check_wrong_digest`: rewording mr's lead line.
- `check_plates_unbound_any_order`: sorting or binding the plates before sending.
- `check_plate_of_another_wallet`: D.
- `check_export_after_verify_only`: the export at height 100.
- `check_waits_for_synced`: the gate on Synced only.
- `check_waits_when_not_reachable`: the epoch being ignored.
- `restore_screens_render_model`: G.
- `node_states_6_7_9_reach_other_screens`: `RestoreModel::open` always at step 2 (the test expects step 1 when not Synced), or Check gated without the node state.
- `restore_fields_take_seed_rule`: `GuardedText::edit` keeping the text.
- `stop_*` rows: the decider's mutations.

## Mandatory checks

1. **Spec vs code.** These match §12.1 and §4.1.1 text for text:
   - the step rail and its six titles;
   - steps 2 to 4's labels;
   - "What each field accepts": the whitespace rule, the seed rule (via the shared `GuardedField`/`GuardedText`), `mr1` either case, empty values dropped, the digest's 16 hex digits sent without spaces, the plate, record and other refusals verbatim, backtick and `--seat-check ` stripping, then `seatcheck::parse`, with Continue disabled on `Err`;
   - the request defaults (exhaustive destructure);
   - Check as a job: `api::verify`, then, only on code 0, `getblockchaininfo` held to R14, then `api::export` at that read;
   - S5-1 to S5-5 with their texts, verify's panel first, "Set id"/"Card digest" from the first lines, and Restore's legend lines;
   - E4's working text, E18/E25 through `Node::results_epoch`, E24/E34 through `interrupted` (their rows are D23-5's per the plan's E24/E34 coverage), and the job line on Check, inputs and Watch.
2. **RED/GREEN honesty:** see the table. All 25 rows by exact name, failing to compile at RED for the missing module or route, passing at GREEN.
3. **False PASS:** none found. Mutations A, B, D and G were all caught; per-row list above. See M-3 for the one surface no test reaches.
4. **Pins:** none set by this phase.
5. **Advice lens.** Every new text is §12.1's verbatim, and followed literally none leads to a wrong card, a wrong seat binding or an unrunnable command:
   - the key-record refusal's "`kit mk1 plate for seat @<i>`". mr 922027fe's `create` prints `kit mk1 plate for seat @0: \`mk encode …\``, so the line exists. That it is not under "notes:" is the deferred r4 restore M1, spec text, unchanged.
   - "Line <n> …" and "Entry <n> …", numbered per STOP 2 A: the number points at the field's own line or entry.
   - "Check waits for a synced node (Node: <state>)."
6. **Readings.**
   - 1 to 5, 7 and 9 agree with §12.1, §4.2.1's jobs rule and rows E1 to E4, E24 and E34.
   - 8 is spec text kept verbatim.
   - 6 fails closed; see N-1 for its text.
7. **STOP decisions.**
   - STOP 1 BOUND: the quoted step-5 table rows decide what Refugium shows (state by mr's code and last line), and the mr runs are real (re-run above). JR-7's text is the defect, filed.
   - STOP 2 A, 3(i) A and 3(ii) A are each fail-closed: a refused value is never sent, and Check is disabled. Their rows can fail (decider's mutations).
   - No decision makes Restore show a state mr did not give: step 5's state comes only from `state_of` over mr's code, last line and descriptors.
8. **Additions.**
   - `restore_fields_take_seed_rule` is correct and needed: it covers FOLLOWUPS tests M-9's D23-4 part, on all four fields, and holds no secret beyond the public test words.
   - `Node::results_epoch` is correct and needed for E18 from a non-Check job and for E25: it moves on a Connect's ticket being taken (after the lock is taken) and on any job's NotReachable end. Moving again at a Connect's own NotReachable end is harmless (E25 already cleared). `check_waits_when_not_reachable` exercises both paths.

## Critical / Important

None.

## Minor

- M-1 [build] Step 3 opens with no Plate entry (`RestoreModel::new` has `plates: []`), so the holder sees only "Add another" until they press it. §12.1's step table reads "'Plate': one entry per mk1 plate, 'Add another' for more". Fails closed (Check is disabled until a value is given). Step 4's empty start is allowed ("none is allowed").
- M-2 [build] `restore_round::start_check`: on a worker spawn failure the call is abandoned (the lock is given back), but `RestoreModel::checking` stays `true`, so step 5 shows "mr is working. This can take a minute." until the next Check press. Needs an OS thread-spawn failure; nothing is sent or shown wrongly besides the stale working line.
- M-3 [build] `restore_screens_render_model` renders step 5 only in Checked. No mr-gui test reads `s5-lead`, `watch-reason` or the interrupted block (grep of `crates/mr-gui/tests`), so dropping `for l in RestoreBridge.s5-lead` from `restore.slint` would pass every test. The model side is fully pinned in `restore_check.rs`, and the panel's own amber top line still shows the `mr: ` line.

## Nit

- N-1 [build] Reading 6's fail-closed path (verify code 0 with an unknown last line, unreachable at 922027fe) shows §4.1.1's usage text, "Refugium built a request that mr refuses as a usage error …", for a call mr accepted, and export's panel is shown too.
- N-2 [plan] `check_s5_4_export_refused`'s Expected says the code-1 `mr: ` line is "in `report`". The test builds it as `result: Err(Failure::fail(..))` with an empty report. The panel's text is the same.
- N-3 [build] `Inputs::export_request`: `u32::try_from(tip.blocks/mediantime).ok()` would silently send `None` on overflow rather than refuse. Unreachable on signet (and for `mediantime` until 2106).

## Deferred minors re-graded (text the phase touched)

r1 restore M2, r2 restore M6, r3 restore M1 and r4 restore M1: spec text, frozen at draft 24, which the build shows verbatim. None is now C or I.
