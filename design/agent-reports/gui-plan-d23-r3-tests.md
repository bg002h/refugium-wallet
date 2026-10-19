r3-tests: 0C/4I/12M/1N

# GUI plan draft 9 (lane D23), review r3, slice `tests`

Reviewer: Opus, medium effort. Read-only on `plan/ui-create-restore` at 0a932c2 (base
54d35b3). Scope: the coverage table and every RED row against spec draft 23's §4.2.1
checks table, "Replies after Connect" R0 to R11, Reconnecting, Give-up and "One Core
job at a time", §12.1 steps 1 to 6 and the table "Step 6's run state, per wallet N"
(E1 to E28; the brief's "E1-E26" is read as the whole table), rulings (A)/(B), §12.2,
§12.3 and §8.3 steps 1 to 5.

## What was run

| Command (as the plan or its gate prints it) | Result |
|---|---|
| `python3 scripts/plan-d23-coverage.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md --check` | `ok: 274 tests, D23-0 7, D23-1 17, D23-2 54, D23-3 50, D23-4 25, D23-5 54, D23-6 28, D23-7 33, D23-8 6` |
| `… --filters D23-6` | prints the `binary(balance) & (test(=…) …)` command (26) and the regtest line (2) |
| mr-cli from `git archive 922027fe`, `cargo build --locked -p mr-cli`, `CARGO_TARGET_DIR=/scratch/code/shibboleth/review-gui-plan-r3-tests-target` | built; target and source dirs removed with `rm -r` |
| `mr --network signet create` with §8.3's example (owner-heir, REC0, REC1, B,P, tip) | exit 0; `set id: c28a084c0fcb06a1`, `card digest: 7cd98b1f15bf0b1b`, card string as §8.3; stdout lines 31-32 `seat 0: letter B typed, not checked against a seed …` (so `create_step4_typed_letter_amber` reads stdout, as it says); first `kit ` line `kit creator (creator):`, then `closing checklist:` with indented lines (`create_step5_kits`, `create_step5_closing_checklist` have their input) |
| `mr verify` on `CARD` in capitals, and grouped by 4 with spaces, capitals too | `verify: passed` each (`restore_card_capitals_and_spaces`, JR-1) |
| `mr verify … --digest 688c769b7ed82cee` | `card digest: matches` in stdout (`check_set_id_and_digest_lines`) |
| `mr export` on the restore set at the tip | exit 0; 17 members, member (0, 15) and (0, 16) labelled `row: keep open (open: not for receiving)` and `@1 from height 1 (any time, an open row)` (so `receive_open_rows_never` and From's ` any time` test have real input: that part does not end ` any time`) |
| `mr address` epoch 0 slot 0 index 0 | `tb1qpa9tgj…tfsw2n`; stderr `warning: key @0 alone spends now` and the trailer `before the first deposit to this shape, check this address on a signer's screen` (`receive_address_ready`) |
| `Outcome`/`Report`/`Failure` at 922027fe | `Outcome { pub report, pub result }`, `Report: Default` with pub `out`/`warnings`/`notes`/`trailer`, `Failure { pub code, pub message, pub keep }`: the hand-built `Outcome`s of `check_s5_3`, `check_s5_4`, `outcome_other_code_as_2` and `create_step4_code0_no_card_as_2` can be written |
| f64 truncation, Python (IEEE double, as Rust's `f64`) | `trunc(float('0.29')*1e8)` 28999999, `1.15` 114999999, `0.00000029` 28 (the amount rows' claims hold); `trunc(float('1.15')*1000)` **1150**, `1.001` 1000, `2.01` 2009 (I-1) |

r2's C/I in this slice against the fold record (ceb7fe8): I-1 (`balance_rescan`'s refresh
at E13), I-2 (`receive_shown_only_when`, D23-E13) and I-3 (the close question tied to
the saved card) are fixed as the record says. r1's I-1 to I-6, I-9 and I-10 stay fixed;
r1's I-7 is fixed for amounts but not for the fee rate (I-1 below).

## Important

### I-1 [pre-existing, 074e187] `send_fee_field`'s f64 case cannot fail: 1.15 reads as 1150 thousandths through `f64` too

Location: D23-7 `send_fee_field`: "typed `1.15` holds 1,150 thousandths of a sat/vB and
is sent as `"1.150"` (not `"1.149"`)"; r1 fold record, tests I-7.

`1.15_f64 * 1000.0` is exactly `1150.0` (run: `float('1.15')*1000` → `1150.0`), so an
implementation that parses the fee through `f64` and truncates gives 1150 and
`"1.150"`, and passes. No other value in the row (`0.5`, `5000`, `1.2345`, `1,5`,
`007`, `7`, `1.5`) is off through `f64` either. So §12.3 "Amounts" ("The fee rate is held
as an integer number of thousandths of a sat/vB, read from the matched text") has no
failing case, and r1 I-7's fix does not do what it says for the fee. Failure: typed
`1.001` sends `"1.000"`, typed `2.01` sends `"2.009"` (5,907 of the 1,001,000 texts
`0.000` to `1000.999` are off by one thousandth under truncation). The fee Core uses is
lower than typed: a wrong value, small.

Fix: in `send_fee_field`, replace "typed `1.15` holds 1,150 thousandths of a sat/vB and is
sent as `"1.150"` (not `"1.149"`)" with "typed `1.001` holds 1,001 thousandths and is sent
as `"1.001"`, and typed `2.01` holds 2,010 and is sent as `"2.010"` (an `f64` read
truncated gives 1,000 and 2,009)".

### I-2 [pre-existing] Rescan is tested disabled only while a job holds the lock, not while N is not Watching (E15's Before)

Location: D23-6 `balance_rescan` ("Rescan is disabled while any other job holds the lock
(a run, a Check, Reconnecting, a Connect; each case named)"); D23-5 `run_e15_rescan`.

Row E15's Before is "N Watching or 'Watching, earlier scan', no run in progress, no
Rescan running, no Check running and not Reconnecting". Kept results survive Import
failed (E14), Core refused (E22) and Wallet unusable (E9), and §12.2's Balance screen
then shows that state's text in place of amounts (PMD-7o), but nothing says its
Rescan is disabled, and neither row has a case for N's state. An implementation that
enables Rescan whenever no job holds the lock passes both rows. Failure: N's import
ends Core refused (R8 to `importdescriptors`, so some descriptors were never added) or
Import failed; the holder, on Balance, presses Rescan; `rescanblockchain` ends without
an error, so E13 sets "N scanned", clears "N import unfinished" and makes N Watching.
Balance then shows amounts that leave out the descriptors that were never imported,
with no amber text, and Receive (`receive_smallest_unused_index`) may hand out a used
address. With a Wallet unusable N (a foreign wallet) the same path shows that wallet's
amounts as this setup's. That is a wrong result; the path needs Balance reached while
N is not Watching (the spec's navigation does not prevent it) and a failed run.

Fix: append to `balance_rescan`'s Expected: "; Rescan is disabled, and pressing it makes
no call, while N is in any state other than Watching and Watching, earlier scan (Import
failed, Core refused, Wallet unusable, Scanning, a run waiting at item 3's screen, no
kept results; each case named)". Append to `run_e15_rescan`'s Pins: "; a Rescan event
whose Before is not E15's (N not Watching or Watching, earlier scan) changes no column
and requests no call".

### I-3 [pre-existing] No row pins that Reconnecting's own checks are classified by the checks table, so Give-up can be reset forever

Location: D23-2 `reconnecting_reruns_checks_every_5s`, `giveup_after_10_minutes`; the
`reply_r*` rows.

§4.2.1 excludes "the checks 1 to 9 that a Connect … or Reconnecting itself runs (the
table above classifies those)" from "Replies after Connect", and Give-up counts 10
minutes "of Reconnecting starting". The `reply_r*` rows test replies after Connect;
`check_node_error_at_connect` tests Connect's own checks; nothing tests Reconnecting's.
`giveup_after_10_minutes` lets the failing check be any check. An implementation with
one classifier for every call routes check 2's no reply (R4), check 2a's -28 (R2) or
check 3's 401 (R1) during Reconnecting to "Reconnecting starts", which restarts the
10-minute clock; with a content failure (check 6 or 7) in the Give-up test, it passes.
Failure: the spec's own journey "stops Bitcoin Core and does not start it again" (§12.1,
"after 6": R4, then Give-up after 10 minutes). Core stopped means check 2 gets no reply
on every pass, so Give-up never shows: the holder sees "Reconnecting…" forever, without
Give-up's advice ("Start it with `-signet`, then press Retry") or its Retry. This is the
typical path after Core stops, so the likelihood test does not apply (one condition).

Fix: append to `giveup_after_10_minutes`'s Expected: "; cases (each named): the failing
check is check 2 with no reply (connection refused), check 2a with -28, and check 3
with HTTP 401, which rows R4, R2 and R1 would classify after Connect: each is
classified by the checks table (the status bar shows that check's state name),
Reconnecting is not started again, and Give-up comes 10 minutes after the first reply
of row R1 to R4, not after the last check".

### I-4 [pre-existing] Send's From sum and inputs have no case with an output on the member's change chain

Location: D23-7 `send_from_list`, `send_call_arguments`, `send_everything`;
`regtest_send_psbt_member_inputs_only` ("fund member (0, 0), build, save").

§12.2 counts "each output … for the member whose receive or change descriptor is among
its `parent_descs`", and §12.3 builds from "every output of the From member with 1 or
more confirmations (`listunspent` with `minconf` 1, matched by `parent_descs`)". Every
fixture the rows name funds the receive chain only. An implementation matching From's
outputs against the receive descriptor alone passes every Send row and both Send
regtest rows. Failure: every PSBT Refugium builds pays change to member (0, 0)'s change
chain (SND-10). Once the holder signs and broadcasts one (outside Refugium, the
purpose of the PSBT), the change sits there. The next Send from member (0, 0) either
leaves it out of From's sum and the inputs ("Send everything" then sends less than
Balance shows for that member, and a member whose only funds are change gets "No
member has confirmed funds yet."), or counts it in the sum but not in the inputs (an
Amount up to the sum is accepted and Core refuses: Not built). The first is a wrong
result on the path after the first spend.

Fix: append to `send_from_list`'s Expected: "; a 1-confirmation output whose
`parent_descs` hold only the member's change descriptor (the `WatchDescriptor` after
its receive one) is counted in that member's confirmed sum"; to `send_call_arguments`'s:
"; that output is among `inputs`"; to `send_everything`'s: "; Amount includes it". In
`regtest_send_psbt_member_inputs_only`, also fund member (0, 0)'s change address at
index 0 and assert that output is among the PSBT's inputs.

## Minor

- M-1 [pre-existing] Node screen Port: §4.2.1 says "number, default 38332"; a text that
  is not a number from 1 to 65535 has no decided text or state, and no row. Fails
  closed (no node at that port, or STOP). Conditions: a typed non-number, and no
  implementer STOP.
- M-2 [pre-existing] Advice lens: "Line <n> is not a card string …" and "Entry <n> is …"
  after PMD-7e drops blank lines and empty entries: whether `<n>` counts the dropped
  ones is undecided; one reading points the holder at the wrong line. Fails closed (the
  value is refused). Conditions: a blank line before a bad line.
- M-3 [pre-existing] §8.3 Tokens "numbered in the order the rows were added": after a
  row is removed, whether the later tokens renumber is undecided, and
  `create_step2_role_values` has no removal case. No wrong card (tokens are consistent
  either way); a STOP.
- M-4 [pre-existing] Row E24: R10's Retry runs checks 1 to 10 and is not row E25, so it
  clears no facts and no kept results. No row asserts that (`run_e25_connect` has
  Connect and a check state's Retry only). An implementation routing it through Connect
  forces Check, Watch and a 5a amber state: more rescans, fails closed. Fix: a case in
  `run_e24_r9_r10_no_run`.
- M-5 [pre-existing] PMD-7i covers `-tr` only; Advanced with `classic` to Guided changes
  the slot table to `none` (Guided's `preset`), a step 1 change that clears every key
  field. No case. Keys stay valid at the same seat paths, so nothing is wrong.
- M-6 [pre-existing] `create_keys_kept_on_other_step2_change` lists name, heir card mode
  and the sibling answer; a participant's role or kit letters ("any other step 2
  change") are not cases. Over-clearing fails closed.
- M-7 [pre-existing] Advice lens: Wallet unusable's "rename or unload it in Bitcoin
  Core" (`watch_item4_wallet_unusable` pins the text). After `unloadwallet`, item 3's
  `listwalletdir` still lists N and Refugium loads the same wallet again: Wallet
  unusable again. Only renaming resolves it. Fails closed. Conditions: a foreign wallet
  named `watch-<8 hex of the set id>`. Spec text, draft 24.
- M-8 [pre-existing] `reply_r4_http_503` says HTTP 503 is R4; R4 is "an HTTP 503 reply
  whose body is not a JSON-RPC reply", and body-first classification applies at any
  status. No case for a 503 with a JSON-RPC error body (classified by the body). Fails
  toward Reconnecting (rescan).
- M-9 [pre-existing] `send_amount_field` and `send_fee_field` have no case for
  surrounding spaces ("with leading and trailing spaces removed"): `" 0.001 "` accepted.
  Without the trim it is refused (fails closed).
- M-10 [pre-existing] `receive_api_address_request` and `send_change_address` say
  "other fields default" but, unlike `restore_request_fields_exhaustive` and
  `create_request_fields_exhaustive`, do not destructure `AddressRequest` exhaustively
  (`shape`, `guards`, `accept_stub_mismatch`, `accept_unconfirmed_seeds`, `min_deposit`,
  `compromised`, `chain`, `kits_updated` at 922027fe).
- M-11 [pre-existing] Check 10 "runs only while a watch wallet is open"; no row asserts
  no `getwalletinfo` before step 6 (during Create or Restore steps 1 to 5). Extra calls
  only.
- M-12 [pre-existing] Seed rule: "the prefix `ms1`" in either case (codex32 strings may
  be upper case, `MS1…`) is undecided; `seed_rule_ms1_refused` has lower case only.
  Secret-handling class, never C or I.

## Nit

- N-1 [pre-existing] Run what you print: `watch_each_session_current_tip` ("a new
  session reruns steps 5 and 6 at the current tip") and `create_step4_mint_twice` test
  a model restart and mr's determinism, not GUI behaviour; say the first builds two
  models with different scripted tips and asserts the second export's `height`.

## Case table (rules in this slice, beyond the coverage table)

| Rule | Cases | Pinned by |
|---|---|---|
| §12.3 fee "never through f64" | value off through `f64` | none (I-1) |
| E15 Before | N Watching / earlier scan; N Import failed, Core refused, Wallet unusable, Scanning, item 3 | first two only (I-2) |
| Reconnecting's own checks | content failure; no reply; -28; 401 | content only, by the implementer's choice (I-3) |
| From/inputs per member | receive-chain output; change-chain output | receive only (I-4) |
| E24 R10's Retry | facts and kept results unchanged | none (M-4) |
| Every E-row alternative | as `restore_run.rs`'s preamble lists | covered |
| R0 to R11, CHK-1 to CHK-NE, S5-1 to S5-5, BAL, RCV, SND, JC, JR, JS | coverage table | covered (`--check` ok) |

## Re-grade of deferred minors whose text the r2 fold changed

- `gui-plan-d23-r2-deferred-minors` tests M-8 (check 10 before each refresh;
  `balance_refresh` was extended by the fold): still Minor. A cached check 10 shows
  amounts only during a scan of N started outside Refugium.
- `gui-plan-d23-r1-deferred-minors` tests M-6 (Receive item 4's "no value with code 0";
  §12.2 Receive's paragraph changed by D23-E13, item 4 not): still Minor, fails closed.
- `ui-spec-d23-r3-deferred-minors` send M-2 (check 10 triggers for Send): with D23-E13,
  Receive now follows Balance's states but Send does not; still Minor in grade (the
  spec decides Send's states), and see the design line.
- r2 tests M-1 and M-3 and build M-5 are done by the fold's placement moves, as their
  FOLLOWUPS lines say (`balance_refresh`, `send_change_address`, the shared field).
- No other open deferred minor in this slice had its text changed by ceb7fe8.

## Design concern (ungraded)

Send's enablement still follows check 10, Reconnecting and kept results only. Balance
(PMD-7o, 7p) and now Receive (D23-E13) show nothing while N is not Watching or between
Rescan passes, but Send's From sums and "Send everything" use the same partial
`listunspent` in those states.
