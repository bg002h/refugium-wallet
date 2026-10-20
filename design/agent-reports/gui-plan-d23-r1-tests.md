r1-tests: 0C/10I/13M/2N

# GUI plan draft 9 (lane D23), review r1, slice `tests`

Reviewer: Opus, medium effort. Read-only on `plan/ui-create-restore` at e6cff97 (base
54d35b3). Scope: the coverage table and every RED row against spec draft 23's §4.2.1
checks table and "Replies after Connect" R0 to R11, Reconnecting and Give-up, "One Core
job at a time", §12.1 step 5 (S5-1 to S5-5), step 6 and the run-state table E1 to E28,
rulings (A)/(B), §12.2, §12.3, Create steps 1 to 5 (§8.3) and Restore steps 1 to 5.

## What was run (machine checks)

- `python3 scripts/plan-d23-coverage.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md --check`:
  `ok: 266 tests, D23-0 7, D23-1 17, D23-2 55, D23-3 48, D23-4 23, D23-5 52, D23-6 25,
  D23-7 33, D23-8 6`. (`--check` must come after the path; as the first argument the
  script crashes with FileNotFoundError: the plan prints it in the right order.)
- No plan test name collides with an existing function name in `crates/` (script over
  the D23 section; 0 hits).
- mr built from `git archive 922027fe` with `cargo build --locked -p mr-cli`
  (`CARGO_TARGET_DIR=/scratch/code/shibboleth/review-gui-plan-r1-tests-target/t`,
  removed afterwards). Run with the API spec §8.2/§8.3 values (`REC0`, `REC1`, `CARD`,
  `PLATE0`, `PLATE1`, `SC0`, `SC1`, tip 324700 / 1790985704), all `--network signet`:
  - UI §8.3 example (`owner-heir`, `--preset none`, `creator=creator:B`,
    `heir1=heir:P`, `B,P`, `--no-other-cards-on-these-paths`): exit 0, `set id:
    c28a084c0fcb06a1`, `card digest: 7cd98b1f15bf0b1b`; the `seat N: letter X typed, not
    checked against a seed` lines; `kit ` at line 60 and `closing checklist:` at 157.
    `api_create_spec_example_card`, `create_step4_typed_letter_amber`, `create_step5_*`
    are reachable as written.
  - No keys: `mr: create needs a key for every seat: … typed @0 at m/270028'/1'/0',
    typed @1 at m/270028'/1'/1'; …` (`create_step3_path_line` reachable).
  - `REC1`'s record at seat @0 and `REC0`'s at @1: `mr: seat @0: record 1 is at
    m/270028'/1'/1', not at this seat's path m/270028'/1'/0'; …` (JC-3 reachable).
  - verify without seat checks: last line `verify: passed, but seats @0, @1 are only
    filled: …` (S5-2 reachable); plates reversed and unbound with seat checks: `verify:
    passed` (JR-6); `--digest 688C769B7ED82CEE`: `set id: `, `card digest: ` and `card
    digest: matches` lines; `--digest 2137a84b584e5429`: the set-id refusal (JR-4);
    `--digest 0000000000000000`: "this is not that engraving"; `CARD` in capitals passes
    (JR-1); a mistyped card: the checksum text and `mr repair` (S5-5).
  - **One plate missing** (`--keys @0=PLATE0`, both seat checks): **verify** exits 1,
    `mr: seat @1, letter P: no seed and no plate given: …`; export would print `card 1:
    seat @1 (…) is missing: …` then `mr: nothing to export: …` (exit 1), but export is
    never reached (finding I-5).
  - **Seat map `B,B`** with `REC0` and `REC1`: `mr: seat @0 and seat @1 are two different
    seeds with letter B: make a new seed …` (no `--same-seed`, and `--same-seed` does not
    change it); with a record whose master fingerprint repeats seat @0's:
    `mr: heir heir1's kit would hold every seat: …` (finding I-6).
- `python3`: `float("0.00150000")*1e8` and `float("20999999.97690000")*1e8` are both
  exact, under `round` and under truncation; `0.29`, `1.15`, `0.57` truncate to
  28999999, 114999999, 56999999 (finding I-7).
- `Outcome<T>` at 922027fe has public fields `report: Report` (`Default`, public line
  vectors) and `result: Result<(u8, T), Failure>` (`Failure` with public `code` and
  `message`). So the rows that build an `Outcome` by hand (`outcome_other_code_as_2`,
  `create_step4_code0_no_card_as_2`, `check_s5_3_nothing_to_watch`) can be written.

## Important

### I-1 [author] D23-2 rows assert behaviour of models that D23-3 to D23-7 build, in a crate below them

Location: D23-2, `crates/refugium-node/tests/reconnect.rs`
`reconnecting_pauses_everything` ("Send disabled with fields kept; an unsaved PSBT
dropped; Mint, step 3's path line and Check wait") and `one_core_job_at_a_time` ("the
inputs the spec lists report disabled": Restore's Check, "Watch this setup", Try again,
step 6's Retry, §12.2's Rescan); `replies.rs` `reply_r5_wallet_already_loading` ("step 6
again from item 2 after 2 seconds"), `reply_r7_currently_rescanning` ("item 5's Scanning
state, then item 2"), `reply_r1_http_401` ("R1's text in place of amounts and
addresses"), `reply_r9_not_built` (Send's Not built state); `checks.rs`
`check_10_not_during_reconnecting_or_run` (a step 6 run); `crates/mr-gui/tests/
node_screen.rs` `node_states_6_7_9_reach_other_screens` ("Create's step 4 and Restore's
Check wait").

Failure: D23-2's GREEN needs Create on the real call (D23-3), Restore's Check (D23-4),
step 6 (D23-5), Rescan (D23-6) and Send (D23-7), none of which exists at D23-2. The crate
table puts these models in `refugium-view`, which depends on `refugium-node`, so a
`refugium-node` test reaches them only through a dev-dependency cycle on models not yet
written. The implementer must either STOP at D23-2 or decide alone what each row
asserts at D23-2. The protocol forbids the second ("never chooses behaviour"). If the
implementer narrows a row quietly, the view-level half has no owner: "Mint and step 3's
path line wait during Reconnecting" and "Restore's Check waits during Reconnecting"
have no other row (`create_step4_mint_disabled`, `create_step3_path_line_waits_for_synced`
and `check_waits_for_synced` say "not Synced", not Reconnecting).

Fix text (D23-2, under the `reconnect.rs` table): "D23-2's rows assert `refugium-node`'s
own output only: the classifier's row and action as a value (for R5 `RunAgainFromItem2
{ after: 2 s }`, for R7 `ScanningThenItem2`, for R9 `NotBuilt`, for R10 `NodeError`),
the paused flag that check 10, the poll and the refresh read, and `JobLock` refusing a
second job. Each view-level effect is a row of the phase that builds the view:
D23-3 `create_waits_while_reconnecting` (Reconnecting item 1: Mint and step 3's path
line wait; a Minted card stays, I-2); D23-4 `check_waits_while_reconnecting`; D23-5
`run_inputs_disabled_per_job` (JOB-1's input list, each job); D23-7
`send_reconnecting_drops_unsaved` (exists). `node_states_6_7_9_reach_other_screens`
moves to D23-4, after Create step 4 and Restore's Check exist." Then regenerate the
coverage table.

### I-2 [author] "A Minted card stays on screen" during Reconnecting has no test

Location: §4.2.1 Reconnecting item 1 ("Create's Mint and step 3's path line, and
Restore's Check, wait as for a node that is not Synced; a Minted card stays on screen").
No row pins the last clause. `reconnecting_pauses_everything` names Mint, the path line
and Check only. `create_change_after_minted` pins the opposite rule (an input change
clears the card).

Failure: the Minted card and its kit notes are "the only record of the setup this
round". An implementation that resets step 4 when the node stops being Synced
(Reconnecting is "as for a node that is not Synced") wipes the card from the screen
before it is saved. A Core restart after Mint is an ordinary event, and this outcome is
not a clean refusal, so the likelihood test does not apply.

Fix text (D23-3, `create_round.rs`): add
`| create_minted_kept_while_reconnecting | §4.2.1 Reconnecting item 1 | Minted, then a
reply of row R1: the card, "Set id", "Card digest", the panel and "Save as text file…"
stay; Mint waits; when Reconnecting ends the same card is still shown |`.

### I-3 [author] The run-state rows do not require every alternative of a row's Before and Event

Location: D23-5 `restore_run.rs` preamble ("each sets the row's Before, applies its
Event, and asserts … every column").

Several rows have Befores or Events with alternatives, and the decided outcome differs
between them. E2: run, Rescan or Check, with three different lines ("Bitcoin Core is
setting up …", "… is rescanning …", "mr is checking this setup. …"), plus step 1's
disabled fields and the item-3 screen case. E6: "Try again" (Import failed) or "Retry"
(Core refused). E13: a run's import, item 5b's pass, or a Rescan. E18: a run, a Rescan, a
Check or none, with the reply on a run's, a Rescan's, check 10's or another screen's
call (a Check "gives none"). E21: items 5b, 6 or 7, or a Rescan (a Rescan ends). E22 and
E23: run or Rescan. E24: R9 or R10, and the running-Check tip-read case. E25: Connect,
or a check state's Retry. E26: check 10, §12.2, §12.3 or Check's tip read.

Failure: "sets the row's Before" in the singular is met by one alternative. A test of
E2 with only a run never shows the Rescan or Check line, and a wrong or missing line
passes. Case-table requirement: each case with its own outcome needs a pinning
assertion.

Fix text (preamble): "Each test runs one case per alternative of its row's Before and
Event (the `or`s and lists in those cells), and names the case in each assertion
message; E2 has five cases (run, Rescan, Check, step 1 during each, the run at item 3's
screen), E18 four Befores × the four call sources, E13 three, E24 three, E25 two, E26
four, E6, E21, E22 and E23 as their cells list."

### I-4 [author] Receive's item-5a amber text has no test

Location: §12.2 Receive, first paragraph ("shows §12.1 item 5a's amber text while it
holds"); E10's "amber text on for N's Balance, Receive and Send". The plan's ids RCV-1 to
RCV-8 start at item 1, so the first paragraph has no id. `receive_hidden_while_check10_fails`
covers its check-10 half only. `balance_amber_earlier_scan` and `send_amber_earlier_scan`
cover the other two screens. `run_e10_earlier_scan` (D23-5) can assert the flag, but not
Receive's screen, which D23-6 builds.

Failure: in "Watching, earlier scan" the amber text is the only warning that "Receive
may hand out a used address". The index search (`getreceivedbyaddress` = 0) cannot see
payments that an unfinished scan missed. A Receive that omits the text hands out a
possibly used address with no warning, and no test fails.

Fix text (D23-6, `receive.rs`): add `| receive_amber_earlier_scan | §12.2 Receive, item
5a | while N's 5a amber holds, Receive shows the 5a text, in amber, above the address and
the panel; after row E13 on N it is gone; another wallet's amber does not show |`. Give
the paragraph an id (`RCV-0`) in the coverage script.

### I-5 [author] `check_s5_4_export_refused` produces S5-5 at 922027fe, so S5-4 has no reachable test

Location: D23-4 `check_s5_4_export_refused` ("one plate missing: export's 'seat @<i> (…)
is missing…' with the `--keys` and `--seeds` legends"); coverage S5-4 and JR-5.

Run at 922027fe: with `@0=PLATE0` only, `verify` exits 1 (`mr: seat @1, letter P: no seed
and no plate given: give seat @1's seed with `--seeds` or its mk1 plate with `--keys`; …`).
Step 5 runs export "only when its code is 0", so export never runs. The state is S5-5
(verify refused), not S5-4. The row's expected value is unreachable: the implementer
STOPs, or writes the test to whatever appears. S5-4 (verify 0, export 1 or 2) is pinned
by nothing. The tips tried (1, a far-future time, height 99,999,999) did not make export
refuse while verify passes. The spec's §12.1 example ("a missing plate, at export,
'seat @<i> (…) is missing …'") describes the same unreachable path.

Fix text: replace the row with two rows.
`| check_s5_4_export_refused | S5-4 | verify code 0 (the restore set), export a
constructed `Outcome` with code 1 and a `mr: ` line, then with code 2: §4.1.1's refusal
and usage states for export, verify's panel first, Continue disabled |` and
`| check_missing_plate_refused_at_verify | JR-5, S5-5 | `@0=PLATE0` only: verify code 1
with `mr: seat @1, letter P: no seed and no plate given: …`, the `--keys` and `--seeds`
legends, export not run |`. File a spec draft 24 erratum: §12.1's "a missing plate, at
export" example is verify's refusal at 922027fe.

### I-6 [author] `create_step4_consents`' fixture (seat map `B,B`) gets no `--same-seed` refusal

Location: D23-3 `create_step4_consents` ("a refusal whose `mr: ` line contains
`--same-seed` (seat map `B,B`): … re-runs with the field set and mints").

Run at 922027fe on the example's `owner-heir` with `REC0`/`REC1` and `B,B`: `mr: seat @0
and seat @1 are two different seeds with letter B: make a new seed …` (no
`--same-seed`, and setting it changes nothing). With a seat-@1 record that repeats seat
@0's master fingerprint: `mr: heir heir1's kit would hold every seat: …`. mr raises the
`--same-seed` refusal only for one seed on two seats inside a threshold fragment
(`error.rs:1808`, "inside one {fragment}"). That needs a `2of3-heir` or `3of5-2heirs`
fixture, with a record of one test wallet at two seat paths. The corpus has `REC0` and
`REC1` only. As written, the consent mechanism (detection, tick, re-run, mint) has no
reachable test, and FOLLOWUPS r1 create M-2's disposition ("Assigned") is not met.

Fix text: "`create_step4_consents`: preset `2of3-heir`, seats @0 and @1 both filled by
bacon (records at m/270028'/1'/0' and m/270028'/1'/1'), @2 by flag, @3 by zebra, derived
once from the public test wallets and committed as constants with their derivation
command; RED first shows that the `mr: ` line names `--same-seed`. If no fixture gives
that line, STOP." Add the same note for `create_step4_guided_consent_text`, which uses
"the same refusal".

### I-7 [author] `amounts_from_decimal_text` cannot fail when amounts are read through `f64`

Location: D23-6 `amounts_from_decimal_text` (BAL-2: "`0.00150000` is 150,000 sat and
`20999999.97690000` is 2,099,999,997,690,000 sat exactly").

Both values come out exact through `f64` (`float(s)*1e8`, by `round` and by truncation).
So the row passes for the implementation the rule forbids. The usual `f64` bug,
`(x * 1e8) as u64`, is off by one satoshi on `0.29` (28,999,999), `1.15` and `0.57`.
Those wrong amounts reach Confirmed, the members' sums, From's confirmed sum (Amount's
"at most") and "Send everything". This is an unfailable test for a behaviour rule, and a
missed bug gives wrong results. Typed amounts (§12.3 "Amounts") have the same gap:
`send_amount_strings` covers satoshis to text only.

Fix text: add to `amounts_from_decimal_text`: "`0.29000000` is 29,000,000 sat,
`1.15000000` is 115,000,000 sat and `0.00000029` is 29 sat (an `f64` truncation gives
28,999,999, 114,999,999 and 28)". Add to `send_amount_field`: "typed `0.29` holds
29,000,000 sat, and typed `1.15` as the fee rate holds 1,150 thousandths (sent
`"1.150"`)".

### I-8 [fold] Brian's PMD rulings contradict frozen spec text, and the lane says the spec wins

Location: lane intro ("Where this lane and the spec disagree, the spec wins and this lane
is the defect") against "the build follows them" (the rulings) and the rows the fold
inlined:
- 7c, `default_cookie_paths` (`%APPDATA%` first): spec §4.2.1's Cookie file row, which
  the same fold edited for PMD-5, still reads "Windows `%LOCALAPPDATA%\…`, then
  `%APPDATA%\…`".
- 7e, `restore_blank_lines` (dropped): §12.1 "What each field accepts" refuses every
  card line that does not begin `mr1`, and "any other entry".
- 7k, `reply_r4_http_503`: R4 is "no HTTP reply". An HTTP 503 with a non-JSON-RPC body
  is R8 or R10 by "the first row that matches decides".
- 7l, `watch_poll_replies`: the item-6 poll is one of step 6's calls, so R8 applies to it.
- 7o and 7p, `balance_amounts_while_watching` and `balance_no_amounts_during_rescan`:
  §12.2's first paragraph and row E26 show amounts whenever Synced, check 10 passes and
  kept results exist, between Rescan passes too.

Failure: for each of these rows the implementer holds two binding texts that disagree.
The protocol's STOP covers "where the spec is silent or contradicts itself", not plan
against spec, and "never picks an option". The phases STOP on settled points, or the
build follows the spec and the rows go red. The fold handled PMD-5 with a spec edit and
did not handle these.

Fix text (lane intro, after "the spec wins"): "Except Brian's rulings PMD-1 to PMD-7
(2026-10-19, 'D23 rulings'), which bind over the frozen spec text where they differ:
7c (§4.2.1 Cookie file row), 7e (§12.1 'What each field accepts'), 7k (row R4), 7l (rows
R8 and R10 for item 6's poll), 7o and 7p (§12.2 Balance's first paragraph, row E26). Each
is a spec draft 24 erratum (FOLLOWUPS `ui-spec-d23-pmd-errata`)." Alternatively, make
the 7c edit in the spec's Cookie file row, as was done for PMD-5.

### I-9 [author] "Save as text file…" has no default name, so PMD-4's dialog is undecided for it

Location: PMD-4 ("a path field with the default name in the home directory, 'Save', and
the replace question") and `create_step4_save_text_file`. The spec gives a default name
only for the PSBT (`unsigned.psbt`, §12.3). §8.3 says only "to a path the holder picks".
The row does not test the replace question either, though `send_save_binary` does.

Failure: the D23-3 implementer meets a point that neither spec nor plan decides (the
field's initial text) and must STOP. If it picks a name instead, nothing pins it.

Fix text (PMD-4, needs Brian's word): "'Save as text file…': default name
`kit-notes.txt` (recommendation; the alternative is the home directory with no name)."
In `create_step4_save_text_file`: "default name per PMD-4; asks before replacing; the
close question then counts the card as saved".

### I-10 [author] The phase-close exact-name filter matches 0 for the `mr_gui::…` rows

Location: "D23 gates": "`cargo nextest run --locked -E 'test(/^<name>$/)'` per row …
quotes the matched count against this lane's table … a short or empty count is a
FAIL"; rows `mr_gui::worker::mr_call_uses_stack_bytes`,
`mr_gui::receive_copy_clipboard_rule`, `mr_gui::xvfb::xvfb_round_restore_window`.

This repo has no `tests/all.rs`: each `tests/*.rs` file is its own binary, and nextest's
test name is the bare function name (binary id `mr-gui::worker`). `test(/^mr_gui::worker::
mr_call_uses_stack_bytes$/)` matches nothing, so the printed command reports a short
count at D23-1, D23-6 and D23-8 even when the tests exist and pass. RULES keeps a printed
command that fails as printed at C or I.

Fix text: list the rows as bare names, with their file in the Pins column
(`mr_call_uses_stack_bytes` (`crates/mr-gui/tests/worker.rs`)), and in the gates
paragraph: "rows outside the default binary are filtered as `-E 'binary(<file>) &
test(=<name>)'`".

## Minor

- M-1 The seed rule (§4.6.1, "every field") is pinned per field only on Create's key
  fields (`create_step3_seed_refused`). Restore's card, digest, plate and seat-check
  fields, Send's four fields (§12.3 "Every field takes §4.6.1's seed rule") and the Node
  screen's fields have no wiring test. This is a secret-handling class, so never C or I.
  Fix: one row per screen, `<screen>_fields_take_seed_rule`.
- M-2 `connect_timeout_is_10s` asserts a configured constant, not that the connect uses
  it. `no_read_timeout` (a 12-second reply) passes for any read timeout over 12 s. The
  effect is a delay or a spurious R4 (fails closed). Conditions: a loopback port that
  drops SYNs (firewall DROP on `lo`); for the read side, an implementer setting a
  read timeout over 12 s on a `TcpStream`, which has none by default. Fix: assert
  `stream.read_timeout() == Ok(None)` on the client's stream, and pass the connect
  timeout through a seam the test observes.
- M-3 FOLLOWUPS r4 send M-2 is "Assigned … `send_amount_field`, `send_fee_field`", but
  `send_fee_field` has no value past `u64`. The fee boundaries `1000.001` and `0.999`
  are absent too. Fix: add `99999999999999999999` and the two boundaries to the row.
- M-4 `create_step4_wrong_path_refusal` says "`REC1` given for seat @0". `REC1` is
  `@1=[…]`, so PMD-7h refuses it in seat @0's field ("This key is labelled for seat @1
  …") before mr runs. Fix: "`REC1`'s record without its `@1=` label".
- M-5 `check_plate_of_another_wallet` needs a plate of another wallet. The corpus has
  none (`mk encode` makes it). Fix: name the fixture and how it is made, or STOP.
- M-6 Receive item 4's "no value with code 0" case (Addresses disagree) has no row;
  `receive_addresses_disagree` uses a differing Core address only. It fails closed (no
  address shown). Fix: add a constructed `Outcome` with code 0 and `None`.
- M-7 `balance_getbalances_line`: when `getbalances` is less than the members' total,
  the difference is negative, and the spec holds amounts as `u64`. Neither spec nor row
  decides the sign or format. It is a check line only. Conditions: an output in
  `listunspent` minconf 0 that `getbalances` excludes (for example an immature or
  conflicted case), on this export's descriptors.
- M-8 Regtest rows that depend on a race (`regtest_restore_loading_and_loaded`'s -4 then
  -35, `regtest_rescan_during_import`, `regtest_restart_during_import`) give no way to
  widen the window. With a short import they flake or never reach the state. Fix: name
  the fixture that holds the window open (the spec's 36-descriptor wallet, or N blocks
  mined first) and a retry bound.
- M-9 `api_runs_on_stack_bytes_worker` (in `refugium-view`) tests "the helper the GUI will
  use", while the crate table puts the worker threads in `mr-gui`, which `refugium-view`
  cannot depend on. `mr_call_uses_stack_bytes` asserts a thread's stack size, which std
  does not expose. Fix: the spawn helper lives in `refugium-view` and takes its builder
  through a seam the test reads.
- M-10 Create step 1's Advanced mapping (`preset` = `"classic"` when chosen) is not
  asserted, and the consents `reorder_slot`, `lockup_slot` and `lockup_no_window` have
  no row (detection is the same substring rule, and fails closed). Fix: one assertion
  in `create_step1_advanced_choices`, and one `classic` row per consent when the
  implementer finds a fixture.
- M-11 Advice lens, check 1 (text changed by the fold): "Refugium cannot read the cookie
  file <path>. Start Bitcoin Core with `-signet`." On a node with `rpcpassword` set,
  Core writes no cookie, and the advice cannot resolve it this round (PMD-5, settled).
  It fails closed and names the path. Conditions: `rpcpassword` in bitcoin.conf, and no
  cookie at a path the holder can name. Fix (spec draft 24): add "Refugium signs in
  with Core's cookie file only in this version." to the text.
- M-12 Ruling (B) end to end: no row runs Check and "Watch this setup" after Reconnecting
  or Connect and asserts "Watching, earlier scan" with the amber text (the composition of
  E18/E25, E5 and E10). `regtest_restart_during_import` stops at the check-again text.
  Fix: extend it, re-watch on the restarted node, and assert 5a until a Rescan.
- M-13 `reply_first_matching_row` covers only R5's error on another call. R7's message on
  a call R7 does not list (for example `loadwallet` or item 5's `getwalletinfo`) has no
  case. Fix: add it (expected R8 for a step 6 call, R10 otherwise).

## Nit

- N-1 `api_export_restore_set_first_descriptor` "is §8.3's string": the API spec's §8.3
  (UI §8.3 has no descriptor). Say "API spec §8.3".
- N-2 The coverage table counts `watch_poll_replies` under R8, though it pins PMD-7l
  (such replies are ignored). `receive_open_rows_never` is vacuous while Receive hands
  out slot 0 only.

## Re-grade of deferred minors whose text the rulings fold changed

The fold changed §4.2.1's check 1 text, the Sign in with row and the Give-up paragraph.
r1 send M-2 (`rpcauth` wording) is closed by it, correctly. r4 send M-3 ("Change
connection…"), r5 restore M1 and r5 send M-1 (the Give-up text): still Minor. After
Give-up, Reconnecting has ended, so the Node screen's Connect (E25) is available to
change the port or the cookie path. None becomes C or I.

## Design concern (ungraded)

The coverage gate's id space covers the behaviour tables, the journeys and the plan's
own BAL/RCV/SND ids, but not the free-text rules: Reconnecting's items, Receive's first
paragraph and the Create step table. I-2 and I-4 were in those rules. Giving each such
paragraph an id would let `--check` see them.
