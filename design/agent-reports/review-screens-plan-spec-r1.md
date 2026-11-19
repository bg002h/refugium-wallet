**⚠** r1: 0C/9I/14M/4N

# Review r1: design/SPEC_screens_plan.md (rw spec/screens-plan @ a421d42)

Reviewer: Claude Opus 5.5 (claude-opus-5-5), 2026-11-18. Read-only; brief
coordinator/briefs/review-screens-plan-spec-r1.md. Scope: `git diff 331d9c501..HEAD --
design/SPEC_screens_plan.md design/FOLLOWUPS.md scripts/spec-gate-screens-plan.sh`, against rw @331d9c50,
mr @3815bb4e and the save-load spec. Gate PASS taken as given (not re-run, per brief).

Fold attribution key: d76f450 = Opus spec author (claude-opus-5-5); ddffe6f = Sonnet judgement fold
(claude-sonnet-5-5, medium); 2e97a8d = transcription of the Opus architect's patched copy (claude-opus-5-5,
medium). Round 1: no previous fix round, so 0 findings come from a previous round's fix commit.

## Findings

### I-1 [fold 2e97a8d; base text d76f450] "d(k) has no value" (fallback) and "d(k) unknown (refused)" (T-WS-19) are one observable: the GUI cannot tell them apart

- Where: SP-10 L148 ("`api::first_receivable_epoch` at `min_lead` 180 returns no epoch"), SP-8 table L129
  ("d(k) unknown (first_receivable_epoch refused): T-WS-19"), SP-21 STOP-3 ruling L482, SP-20
  `scp_send_change_fallback` L455 ("fake first_receivable_epoch: no epoch at min_lead 180").
- Evidence: `api::first_receivable_epoch` returns `Outcome<Option<u64>>`, `None` "when it refused; it refuses ...
  when no epoch is receivable" (mr:crates/mr-codec/src/api.rs@3815bb4e:L292-305). The body maps the evaluator's
  `None` to `Err(Error::NoReceivableEpoch)` (mr:crates/mr-codec/src/app/address.rs@3815bb4e:L318-320), so "no
  epoch" arrives as `Err(Failure { code: 1, message, .. })`, the same shape as a chain, card, shape, tip or
  `TipLeadOverflow` refusal (`Failure` has only `code`, `message`, `keep`: app/common.rs@3815bb4e:L10-21).
  The only discriminator is the message text ("no epoch of this set is receivable at this tip: every deadline is
  past or within --min-lead", error.rs@3815bb4e:L4381-4386), and SP-18 item 2 and the STOP-3 ruling forbid
  reading refusal text.
- Failure: Sonnet must choose. (a) Every refusal = "no value": a tip or chain refusal shows T-SD-10 "Every epoch
  of <R> has opened to your heirs or opens within 180 days" (false) and offers an accept_deadline hand-out of
  the From epoch; a wrong card on a funds-safety screen. (b) Only NoReceivableEpoch = "no value": needs the
  forbidden text match, and then Send's behaviour on any other refusal is unwritten (the Change rule needs a
  c it cannot compute; the fallback is excluded). The TRACE row's fake "no epoch" has no defined shape.
- Fix (SP-2, new bullet after "The first unopened epoch o(k)"): "**d(k) refused and d(k) none.**
  `api::first_receivable_epoch` gives d(k) `None` both when no epoch qualifies and when mr refuses for any other
  reason (api.rs L292-305). Refugium Wallet tells them apart by the failure's message only for this one call:
  d(k) is **none** when `result` is `Err(f)` with `f.message` equal to `mr_codec::Error::NoReceivableEpoch`'s
  Display text (taken from the error at build time, never copied as a literal); any other `Err` is
  **refused**. Send with d(k) refused stops Build with mr's refusal and no hand-out (as SP-10's last
  sentence). The change fallback (SP-10) applies only when d(k) is none." Replace SP-18 item 2's "never from
  parsing a refusal text" with "never from parsing a refusal text, except d(k)'s none test of SP-2". Add to
  `scp_send_change_fallback`: "the fake answers `Err` with `NoReceivableEpoch`'s message", and a new row
  `scp_send_change_d_refused`: "fake first_receivable_epoch at min_lead 180 answers `Err` with another message
  (a TipLeadOverflow text): Build stops with that text in mr's panel, sends no AddressRequest, shows no
  T-SD-09 block". (Alternative fix if the text match is unacceptable: an mr-codec change that exposes the
  error kind, which then joins SP-23's mr dependency.)

### I-2 [pre-existing d76f450] With d(k) none or refused, every rule except Send's change is undecided

- Where: SP-2 L68 (kinds "from o and d only"), SP-8 L118 (notes by kind), L132 (Move forward target), SP-9
  L136 (one-refuge skip "opens wallet (0, d(0))"), SP-11 L155 (target d(k)), L161-162 (T-AC-19, T-AC-20 name
  <D>), SP-14 T-WS-06 ("Move these coins forward before then").
- Failure scenario (d none is real: it is exactly the state the STOP-3 fallback was written for; mr says
  "every deadline is past or within --min-lead"): on wallet (k, e) with o = 1 and d none, epoch 1 is
  "o <= e < d" with d undefined; Sonnet must decide whether it is inside the lead (note T-WS-06, which tells
  the holder to Move forward) or nothing. Move forward's target "wallet (k, d(k)) when e < d(k)" has no value,
  yet the table turns it on ("as Send, and the target epoch exists"). Refresh's block prints T-AC-19 "move them
  forward to <D>" and the button T-AC-20 "Move forward to <D> instead" with no <D>. A one-refuge Refugium's
  header "Receive" "opens wallet (0, d(0))" with no d(0). Each is a wrong or empty card, or an advice text
  ("move them forward") that sends the holder to an action with no target.
- Fix (SP-2, after the kinds bullet): "**With d(k) none or refused** (SP-2 above): an epoch e is open when o has
  no value or e < o, else inside the lead (d none means every epoch from o on opens within the lead). Move
  forward is off on every wallet of refuge k with T-WS-19 and mr's panel; T-WS-06's last sentence, T-AC-19 and
  T-AC-20 are not shown; Receive is off with T-WS-19 (SP-8). A one-refuge Refugium whose d(0) is none or
  refused shows the picker with its one row greyed (T-WS-19), not wallet (0, d(0))." Add TRACE row
  `scp_no_deposit_epoch_kinds`: "fakes d none (NoReceivableEpoch), o = 1: wallet (0, 0) shows T-WS-04/T-WS-05;
  wallet (0, 1) shows T-WS-06 without its last sentence; Move forward off with T-WS-19 on both; refresh of
  (0, 0) shows T-AC-17, T-AC-18, the field and no T-AC-19/T-AC-20; one refuge: header Receive shows the picker
  with one greyed row."

### I-3 [pre-existing d76f450] No job computes o(k) and d(k) for the dashboard, wallet screens and Refresh/Move, and the tip each uses is unstated

- Where: SP-2 L66-67 ("the read's tip"), SP-7 L108 ("A Recheck balance read is the built Balance read,
  unchanged ...: same calls"), SP-8 L118, L129-132, SP-9 L136, SP-11 L155, L161-165.
- Evidence: the built Balance read makes no mr-codec call for the epoch (`git grep first_receivable 331d9c50`
  is empty in rw); rw's CLAUDE.md hazard: an mr-codec `api` call must run on a worker thread with the codec's
  stack, so o and d cannot be computed at render. SP-7 forbids adding calls to the read; only Send (SP-10 L147,
  "d read by Build after its tip call") names a job and a tip.
- Failure: Sonnet must choose where 2 x K calls per read live (in the read job, despite SP-7; a new job; per
  wallet-screen open), whether the picker, notes and Move target use the read's tip or Continue's, and whether
  Move forward's target and Refresh's accept_deadline are re-derived at Continue. Choices differ in what the
  holder sees: with a read-time d and a Continue-time tip after the tip crossed a deadline, a refresh of an
  "inside the lead" epoch that is now open runs with accept_deadline true after the holder ticked T-AC-28
  ("can spend this from <HEIGHT>, <DAYS TO DATE> from now"), a weaker statement than the truth.
- Fix (SP-7, replace "same calls, same conditions" sentence's end): "same calls and conditions, plus, after its
  last call and inside the same job, for each refuge k in shape order, `api::first_receivable_epoch` at
  `min_lead` 180 (d(k)) and at `min_lead` 0 (o(k)) with the read's tip (`getblockchaininfo`'s blocks and
  mediantime); the read ends with amounts only after both. Every screen uses these values until the next read."
  And SP-11 "Continue" (append): "Continue's Build job first reads the tip and calls o(k) and d(k) again with
  it; when e's kind or Move forward's target differs from step 1's, Build stops before any hand-out, step 1 is
  drawn again for the new values with its acknowledgement cleared, and T-AC-33 shows under the buttons." with
  a new text "T-AC-33 | step 1, the chain moved | The chain moved since you opened this screen; check what
  changes and confirm again." Add TRACE `scp_epoch_reads_in_read_job` (the read job's calls end with 2K
  FirstReceivableEpochRequests, min_lead 180 then 0) and `scp_continue_rereads_kind` (fake o moves from 1 to
  2 between step 1 and Continue on a refresh of (0, 1): no AddressRequest, the typed-sentence block shows,
  T-AC-33 shows).

### I-4 [fold 2e97a8d] Note budget scope: "of a file" or "this Refugium"? Undecided, and the T21 claim depends on it

- Where: SP-12 L175 ("All note records of a file together stay within 131,072 bytes"; "The budget counts every
  note this Refugium holds, written to the file or not yet"), SP-17 E11 L383, SP-20 `scp_saved_note_budget`.
- Evidence: a save file holds several items (design/SPEC_gui_save_load_v0.md L62 phase 3 "Several items in one
  file", SL-9), all in slot 0's one 1,048,368-byte body (L81-82).
- Failure: per-Refugium accounting lets three Refugium items of one file hold 3 x 131,072 bytes of notes, and the
  "917,296 bytes ... stay for everything else" and "stops notes from making ... T21 refuse" claims are false;
  per-file accounting needs the open item to count other items' 0x000B records it does not show, which the spec
  never says. Sonnet must pick one.
- Fix (SP-12, replace the sentence "The budget counts every note this Refugium holds, written to the file or not
  yet."): "The budget counts every note record in the file: the open Refugium's notes as its wallet screens hold
  them (written or not yet), plus the kind-0x000B records of every other item of the file as the file holds
  them." E11: "the 131,072-byte budget for all note records of the file, across its items". Add to
  `scp_saved_note_budget`: "a second item of the same file holding 100,000 bytes of note records leaves 31,072
  bytes for the open Refugium's notes".

### I-5 [pre-existing d76f450] Base is stale: rw#136 (9bcadeb, merged 14 minutes before d76f450) adds a third rw wait-text site, step-6 "Continue" tests and a plain-conditions line the spec never covers

- Where: SP-0 L7 ("Base: refugium-wallet `331d9c50` (origin/main, PR #135)"), SP-23 L507 ("rw sites that change:
  `dashboard/format.rs` `wait_text` ... and `balance/title.rs`"), SP-19 L423, SP-10 L145 (From card), SP-8.
- Evidence: `git log -1 --format=%ci 9bcadeb` 2026-11-18 21:26 (Merge PR #136); d76f450 21:40. origin/main adds
  `crates/refugium-view/src/balance/plain.rs` (W3e, Brian 2026-11-17 "Plain words + details"): Balance rows and
  Send From items show `plain_conditions`, whose block waits are its own conversion, `BLOCK_SECONDS: i128 = 540`
  into `mr_codec::hot::days_text` ("about 30 days after each deposit", plain.rs L15, L58-84). origin/main tests
  added after 331d9c50 press step 6's "Continue" and wait for "Balance's read" (send_behaviour.rs, scroll.rs per
  `git diff 331d9c50 origin/main -- crates/*/tests`). UI spec gained §12.1 step 5 and Balance row text (72 lines).
- Failure: built from this spec on main, the I1 ruling ("every wait shows blocks and a day range ... in mr and
  rw") is unmet on every Balance-row and Send-From plain line (a wait in a third format); SP-19 misses the new
  tests, so the RED commit is incomplete; whether the wallet screen and T-SD-03's From card keep W3e's plain line
  is undecided.
- Fix: rebase the spec onto origin/main 9bcadeb (re-run the gate; every rw cite becomes `@9bcadeb`), add
  `balance/plain.rs` `after_deposit` to SP-23's rw sites ("returns `wait_text(n)` for a block lock"), add the
  new step-6 and Balance-route tests to SP-19 (candidates by `git grep -n -E '"Continue"|Route::Balance|RoundReceive'
  9bcadeb -- 'crates/*/tests/*'`, run: 76 hits in 11 files, among them scroll.rs:157, :332 and
  send_behaviour.rs:258, :376, :487, which SP-19 lacks; wizard "Continue" hits are not step 6's), and state in SP-8 item 1 and SP-10 whether the wallet header and From card show
  `plain_conditions` (a product point: STOP if no ruling covers it).

### I-6 [pre-existing d76f450; P1 part ddffe6f] A wait wallet's N is undefined for two relative-wait parts and for a seconds wait, so <OLDEST WHEN>, <OPEN WHEN> and T-WS-08's test have no rule

- Where: SP-2 L69 ("Its **wait** N is that part's block count"), SP-8 item 4 L120 (open height
  "(blocks - c + 1) + N"), SP-14 T-WS-07, T-WS-13 and L310 (<OLDEST WHEN>, <OPEN WHEN>).
- Evidence: mr's label joins one part per spending path, each lock of a path as "each UTXO's confirmation + N
  blocks" or "... + S seconds" (mr:crates/mr-codec/src/export.rs@3815bb4e:L951-958; label built at
  app/export.rs@3815bb4e:L2526-2531). mr's own corpus carries cards with two different relative waits on two
  paths, e.g. `wsh(or_d(pk(@0),or_i(and_v(v:pk(@1),older(144)),and_v(v:pk(@2),older(288)))))`
  (corpus_m5.rs@3815bb4e:L79), any of which Build my own or a Restore of an mr-made card can carry. P1 (a)
  fixes only <WAIT>'s text for a seconds wait; it gives no open height.
- Failure: with waits of 144 and 288 blocks "that part" is either; taking 288 shows each deposit opening to the
  heirs 144 blocks later than the truth (T-WS-07, T-WS-13: a wrong wait, the heir can spend earlier than shown).
  With a seconds wait, (blocks - c + 1) + N has no N, so T-WS-07/T-WS-13 cannot be drawn and Sonnet invents
  either a conversion (forbidden by UI §5.4) or a blank.
- Fix (SP-2, replace "Its **wait** N is that part's block count"): "Its **wait** N is the smallest block count
  among the label's parts that contain `each UTXO's confirmation + ` and a block count (the heir's earliest
  relative path). A wait wallet whose relative parts are all seconds waits has no N: its <WAIT> is P1's
  "N days" text of the smallest seconds wait, T-WS-07, T-WS-08 and T-WS-13's "opens to your heirs at ..."
  are not shown (each deposit row reads `<AMOUNT>`), and T-WS-11 still shows." Add TRACE
  `scp_wait_is_shortest_part` (label with 144- and 288-block parts: <WAIT> is `wait_text(144)`; a confirmed
  coin with c = 10 at blocks 1,000 shows `when(1,135)`) and `scp_seconds_wait_has_no_open_height`.

### I-7 [pre-existing d76f450] A card with no epoch axis but an absolute lock: o = d = 0 always, so a past or near deadline shows no warning and every hand-out is refused

- Where: SP-2 L66-68 (kinds "from o and d only"), SP-8 L118 (notes), L129-132, SP-10 L147.
- Evidence: `try_first_receivable_epoch` returns `Ok(Some(0))` for any card without a delta, whatever the tip and
  lead (mr:crates/mr-codec/src/eval.rs@3815bb4e:L968-971), while the hand-out's deadline guard checks every
  absolute lock of the member, axis or not (guard.rs@3815bb4e:L2342-2390 `deadline_verdict`, called from
  handout.rs@3815bb4e:L147-183). mr allows a card with no delta ("with one slot and no delta this card describes
  one wallet", app/create.rs@3815bb4e:L4193); a Build-my-own template like
  `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))` with no delta is one.
- Failure: at a tip past 1,260,000, wallet (k, 0) is "takes deposits": no T-WS-04 "Your heirs can spend these
  coins now" note (a wrong card: the heir can spend now and the screen says nothing); Receive is on and every
  press is refused by mr ("already past", with mr's CLI-only "override: --accept-deadline" line); Send's change
  c = max(0, 0) = 0 is refused, so no Send with change can be built; Refresh has no acknowledgement block and
  its accept_deadline-false hand-out is refused; Move forward is off (T-AC-08). The holder is told nothing true
  about why.
- Fix: a product point, so a STOP in SP-21: "STOP-6 A card with no epoch axis whose member carries an absolute
  lock. mr gives o = d = 0 at every tip (eval.rs L968-971) but refuses the hand-out once the lock is within
  `--min-lead` or past. (a) Its kind is read from mr: Refugium Wallet asks `api::address` for wallet (k, 0)'s
  index 0 with `min_lead` 180 and `accept_deadline` false as part of the read, and treats a refusal whose
  guardrail is the deadline guard as open/inside the lead (needs an mr API that names the guard, SP-23);
  (b) Refugium Wallet shows such a card's wallet with a fixed amber note 'This wallet's date lock is fixed:
  Refugium Wallet cannot tell whether your heirs can spend now. Its date is <EPOCH WHEN>.' and leaves the
  hand-outs to mr's refusals; (c) out of v1: Restore refuses a no-axis card with an absolute lock."
  Add TRACE `scp_no_axis_absolute_lock` for whichever is ruled.

### I-8 [pre-existing d76f450] No TRACE row runs Refresh/Move forward's PSBT call, the one new funds path

- Where: SP-11 L153, L165 (inputs "every confirmed output of wallet (k, e)", `outputs` [{target: inputs'
  sum}], `subtractFeeFromOutputs` [0], no `changeAddress`, no `getaddressinfo`, hidden variants and unconfirmed
  outputs never move), SP-20 (no row names `walletcreatefundedpsbt`).
- Failure: a build that passes every SP-20 row can spend hidden variants' coins or an unconfirmed output, add a
  change output, or send the inputs' sum without fee subtraction; the rows check only the hand-out's
  AddressRequest and the acknowledgement. Missing case on the path that moves all of a wallet's coins.
- Fix (SP-20, new row): "`scp_action_psbt_call` | SP-11 | refresh of wallet (0, 2) holding confirmed outputs
  A, B, an unconfirmed C and a variant (2, 1) output V: the `walletcreatefundedpsbt` call has inputs exactly
  {A, B}, outputs `[{<target>: A+B}]`, options `subtractFeeFromOutputs` [0] and no `changeAddress`, no
  `getaddressinfo` call follows; step 1 shows T-AC-09 with C's amount; Move forward of the same wallet gives
  the same call with wallet (0, 3)'s address".

### I-9 [pre-existing d76f450] Row R14's "Press <button>" names a button that is not on the screen for a Receive read and for Refresh/Move's Build; the mapping is undecided

- Where: SP-7 L110 ("The job button of a Balance read in row R14's texts becomes T-RB-01 (Q-10, Q-11)"), SP-17 E6
  L378 (lists "Recheck balance, Show the next address, Build PSBT, Continue"), SP-11 L165 (Continue "runs one
  Build job"), SP-19 (job-button tests).
- Evidence: one `JobKind::button()` per kind: `BalanceRead | ReceiveRead => Some("Refresh")`, `Build =>
  Some("Build PSBT")` (crates/refugium-node/src/job.rs@331d9c50:L103-112); it fills every R14 text, e.g.
  "Your node is still syncing (block {blocks} of {headers}). Press {button} when it has caught up." and "Check
  its connection to peers, then press {button}." (checks.rs@331d9c50:L91-100).
- Failure (advice lens): a Syncing reply to Refresh the wait's Continue says "Press Build PSBT when it has
  caught up" on a screen whose button is "Continue"; a Syncing reply to T-RH-02's Receive read says "Press
  Recheck balance" (if ReceiveRead follows BalanceRead, as Q-10 groups them) though the button pressed was "Show
  the next address", or "Press Show the next address" when the Receive read was SP-7's second job of a
  Recheck balance press. E6 lists the names but no rule maps job to name, so Sonnet chooses.
- Fix (SP-7, replace the sentence "The job button of a Balance read in row R14's texts becomes T-RB-01 (Q-10,
  Q-11), so the Syncing text reads T-RB-05."): "Row R14's {button} is the button the holder pressed to start
  the job: a Balance read, and a Receive read that a Recheck balance press started (SP-7), name T-RB-01; a
  Receive read that T-RH-02 started names T-RH-02; a Build started by Send's Build names "Build PSBT"; a Build
  started by Continue (SP-11) names "Continue". The job carries its starting button (`JobKind::button` gains
  that input)." Add to SP-19 the tests that pin today's "Refresh" job button and are missing:
  crates/refugium-node/tests/replies.rs:563-564, crates/refugium-view/tests/restore_run.rs:1302-1303, and the
  "Refresh" presses and finds at crates/mr-gui/tests/round_screens.rs:6024, :6074, :6095 (`git grep -n -E
  'Press Refresh|"Refresh"' 331d9c50 -- 'crates/*/tests/*'`, run: 16 hits; SP-19 lists 9 of them). Add TRACE
  `scp_r14_names_pressed_button` (Syncing reply to Continue of a refresh: "... Press Continue when it has caught
  up."; to T-RH-02: "... Press Show the next address when it has caught up.").

## Minor

- M-1 [pre-existing d76f450] SP-2 L66 "This is mr's current rule, `mr current --lead 180d`" is false in a window: `current` measures a lead at 540 s a block, `first_receivable_epoch` and the deadline guard at 600 s (`Lead::from_days`, guard.rs@3815bb4e:L104-110; mr's own note handout.rs@3815bb4e:L276-278 "so 'can be handed out' was false"). A deadline 25,920 to 28,799 blocks ahead is d for the GUI and skipped by `mr current --lead 180d`. GUI behaviour is consistent with the hand-out (Brian's "mr still hands out"), so only the claim and follow-up `screens-deposit-epoch-choice`'s reference are wrong. Fix: "It is the epoch `mr address` hands out at `--min-lead 180` without `--accept-deadline`; `mr current --lead 180d` agrees except for deadlines 25,920 to 28,799 blocks ahead, which `current` (540 s a block) skips." Also `mr current --lead 180d` as printed exits 2 (clap: missing `--height`, `--time`, `<mr1>`; run).
- M-2 [pre-existing d76f450] T-WS-19 in a picker row (SP-9 L136) says "mr refused, as shown below"; the picker shows no mr panel. Fix: picker rows use "<R>: Refugium Wallet cannot tell which epoch takes deposits; open the wallet to see mr's reason." (new T-RC-07). Fails closed (row greyed).
- M-3 [pre-existing d76f450] SP-7 L111 re-runs the Receive read "for the same wallet" after a Recheck balance press; when that read moves d(k) past e (rollover mid-session), SP-8 turns Receive off but SP-7 still runs a hand-out of epoch e, which mr refuses with CLI lines ("override: --accept-deadline", "take its epoch from `mr current ... --lead L --slot 0`"). Fails closed. Fix: "...the Receive read for the same wallet, only when e is still d(k) after the read; otherwise the section shows the off reason".
- M-4 [pre-existing d76f450] <DAYS TO DATE> = `wait_text(H - blocks)` reaches H = blocks (an epoch whose deadline is the tip is inside the lead: o counts `v >= tip`, guard.rs@3815bb4e:L2385 `v < now`), and SP-23 defines `blocks_wait_text` for N >= 1 only; `wait_text` takes u32 from an i64 difference. Fix: SP-23 adds "0 gives "0 blocks (now)"" or SP-2 "H - blocks, at least 1".
- M-5 [pre-existing d76f450] <AMOUNT> in T-PN-01..T-PN-03 and the record's "amount (u64, satoshis)" are undefined (Send: the Amount field, or the payee output with everything; refresh/move: inputs' sum or the output after the fee). Fix: "amount: the PSBT's payee output (Send) or its one output (refresh, move), after the fee".
- M-6 [pre-existing d76f450] SP-8 L132 "the target epoch (SP-11) exists" has no test (mr's `epoch_exists`, the kept export, or the default scan); the table's own "A target wallet missing from the export stops Continue with T-RH-06" shows the cases differ. Fails closed. Fix: "exists: the kept export lists wallet (k, t)'s receive descriptor; else off with T-RH-06".
- M-7 [pre-existing d76f450] Refresh's and Move forward's target is Receive's next unused address, the same one Receive here may have shown and the holder given to a payer (T-RB-06 promises it is "Shown until a payment to it arrives"); the refresh output then lands on it. Funds stay in the wallet; privacy and T-RB-06's promise break. Fix: the target takes the next unused index after the one Receive here last showed.
- M-8 [fold 2e97a8d] Kind 0x000B is also the example kind of the title-line architect's Restore "roles" record (coordinator agent-reports/architect-title-line-s1.md:110, "e.g. 0x000B"). Latent collision. Fix: FOLLOWUPS or the save-load kinds table reserves 0x000B for the note now (E11 owner) so the roles spec takes 0x000C.
- M-9 [pre-existing d76f450] SP-17 E5 misses UI spec text that still says Refresh after the build: @331d9c50 L1612-1615, L1831-1832 (jobs table "its Refresh"), L1837, L5946, L6029, L6060-6061 (the Shown-until text, Q-09's spec copy), L6125-6128 (`git show 331d9c50:design/SPEC_ui_refugium_wallet.md | grep -n Refresh`, run). Fix: E5 "every 'Refresh' of §4.2.1, §12.2 and §12.3 that names Balance's or Receive's read button reads 'Recheck balance'".
- M-10 [pre-existing d76f450] Rows that only pin text (check 4): `scp_texts_q18` asserts two constants and no screen; `scp_recheck_texts` pins the label and read line by constant. Fix: `scp_texts_q18` also presses Save on a fixture and finds T-SD-07 on screen.
- M-11 [pre-existing d76f450] Every SP-20 row uses refuge 0 (shape `None`); no row pins `shape` Some(k) on the Receive, change or target AddressRequest, or the "member (e, 0) ... shape k (id" lookup for k >= 1. Fix: add "refuge 1" variants to `scp_receive_hands_out_deposit_epoch` and `scp_send_change_in_deposit_epoch` (shape Some(1)).
- M-12 [pre-existing d76f450] T-FW-02 "The rail on the left" is false below 1200 px (SP-3: top bar); T-FW-04/-05/-07/-11 describe Plates, Signers, Settings and the tour as built while each shows T-NV-01. Fix: "The rail (a bar along the top in a narrow window) ..."; the content lines are Brian's STOP-2 (a) consequence, note only.
- M-13 [re-grade, FOLLOWUPS screens-plan-m2-time-axis-height-texts, 2e97a8d/a421d42] Stays Minor (time-axis card via Build my own or Restore, and an open or inside-the-lead epoch; the T-WS-04/T-AC-17 heading and the acknowledgement still show), but its Owed list is incomplete: T-WS-05 (<HEIGHT>) and T-WS-06 (<EPOCH WHEN>, <DAYS TO DATE>) have the same gap, and SP-8 item 4 has no card for a date wallet with coins and no epoch date (time-axis "from <date>" parts): neither T-WS-09 nor T-WS-10 applies. Fix: add those three to the entry.
- M-14 [re-grade, FOLLOWUPS screens-plan-m1-no-deadline-change-epoch, 40987f0] Stays Minor: anchor-only shapes lock nothing, so d = 1 against mr's 0 changes only which equivalent epoch receives; both hand-outs pass the guard. No change.

## Nit

- N-1 SP-14 T-AC-01 source "P14" names no input (no P14 in SP-0's inputs).
- N-2 SP-0 L8 "Text marked "STOP-n" is not built until Brian answers" while every STOP is ruled; say "No STOP is open".
- N-3 SP-2 "at least L after the tip" hides the 600 s a block of `Lead::from_days` (M-1); say "L = 25,920 blocks (180 days at 10 minutes, mr's `Lead::from_days`)".
- N-4 SP-19 L425 "a fake `first_receivable_epoch` answers d" gives no shape for the fake's answer (see I-1).

## Mandatory checks

1. Commands the spec prints or tells a holder to run (mr built at 3815bb4e in /scratch/cache/wt-mr-screens-gate,
   `--help` read): no T- text tells the holder to run a command. Spec-printed: SP-2 `mr current --lead 180d`
   (exits 2 as printed, reference only: M-1); SP-16 rows (gate-run with `--network testnet --height --time`,
   card and `--seeds`: `current --lead 180d`, `address --epoch E --slot 0 --index 0 [--accept-deadline]
   [--min-lead 180]`; clap accepts each: `--lead <L>` "a bare number is days", `--min-lead <L>`,
   `--accept-deadline` per `mr current --help`, `mr address --help`). Holder-visible CLI lines reach the GUI only
   through mr's panel verbatim ("override: --accept-deadline", "run `mr member` with `--for-spend`", "take its
   epoch from `mr current ... --lead L --slot 0`"), newly reachable by I-7 and M-3; built behaviour, logged there.
   Fix texts' commands run: the two `git grep`s of I-5 and I-9 and the `grep -n Refresh` of M-9.
2. Case tables.
   - SP-2 kind: e < o open; o <= e < d inside; e = d deposits; e > d later: decided when o, d have values.
     d none or refused: undecided (I-1, I-2). No-axis card with absolute lock: decided but wrong (I-7).
     Time-axis epoch: kinds decided, texts open (M-13). Two relative waits / seconds wait: N undecided (I-6).
   - SP-10 change: d value, e <= d -> d; e > d -> e; refusal of c -> stop (decided). d none, e open/inside ->
     fallback (decided, but not observable apart from refused: I-1). d refused (non-NoReceivableEpoch):
     undecided (I-1). Everything choice: no change, no block (decided). Kind flips between Builds: decided.
   - SP-11: target e < d -> d, e >= d -> e + 1, d none -> undecided (I-2); target missing from export -> T-RH-06
     but "exists" untested (M-6); block by kind: d none -> <D> undefined (I-2); stale kind at Continue (I-3).
   - SP-12: add, dismiss, coins moved, budget exactly full kept, over budget not kept (decided); budget scope
     across items undecided (I-4); <AMOUNT> undefined (M-5).
   - SP-13: every unbuilt target and its Close/Esc decided, consistent with SP-5 and the TRACE row.
3. Advice lens: T-WS-05/T-WS-06 "Move ... forward" with no target when d none (I-2) or with Move forward off on
   a no-axis card (I-7); R14 "Press Build PSBT"/"Press Recheck balance" naming an absent button (I-9);
   T-WS-19 "as shown below" in the picker (M-2); T-RB-06 "Shown until a payment ... arrives" vs the refresh
   target reusing it (M-7); T-SD-10 "Every epoch ... has opened or opens within 180 days" false on a
   non-NoReceivableEpoch refusal (I-1). T-AC-22 match rule checked: SP-20's "  i KNOW my heir   can spend this
   immediately " normalises to T-AC-22 lower-cased.
4. Text-pin rows: `scp_texts_q18` (M-10). Missing behaviour rows: I-8, M-11.
5. FOLLOWUPS re-grade: M1 stays Minor (M-14); M2 stays Minor, list incomplete (M-13).
6. External facts: Core `MAX_STANDARD_TX_WEIGHT{400'000}` (bitcoin/bitcoin master src/policy/policy.h:38,
   fetched raw); `walletcreatefundedpsbt` `add_inputs` "false when "inputs" are specified" and
   `subtractFeeFromOutputs` an options key (src/wallet/rpc/spend.cpp:1751, :1818). Input >= 165 WU: 41 non-witness
   bytes x 4 + 1 witness-count byte, so 2,424 inputs and 87,308 bytes hold; 37 + 7 + 36 x 2,424 = 87,308;
   1,048,368 - 131,072 = 917,296 (computed). Record header 7 bytes (format.rs@331d9c50 `RECORD_HEADER_LEN`).
   Kinds 0x0001-0x000A taken, `KNOWN_KINDS` as cited (file.rs@331d9c50:L712-722). mr facts: `api::first_receivable_epoch`
   (api.rs L292-305), `Lead::from_days` 600 s, `current` 540 s, horizon consent separate from accept_deadline
   (handout.rs L185-186, as SP-18 item 16 says).

Rulings carried faithfully: SEND CHANGE max(e, d) (SP-10); STOP-1 (a) + addendum (T-PN-06, budget); STOP-2 (a)
(T-NV-01/02); I1 "Both" (SP-23 form, E10); P1-P5; STOP-3 narrowing (but see I-1); STOP-4 (b)/(b); STOP-5 (a);
kind 0x000B in KNOWN_KINDS. RED rows printed by my fixes are new TRACE rows of a spec not yet built; they cannot
be run until the build (no production Rust in scope).

Design concern (ungraded): kinds are by epoch date only, so a wait wallet whose oldest coin's wait has already
elapsed (heir can spend now) shows no amber note on the wallet screen; and the 600 s lead lets the GUI's d open
to the heirs in about 162 days at 9-minute blocks, under the 180-day lead.

C / I / M / N: 0 / 9 / 14 / 4 (Claude Opus 5.5, claude-opus-5-5). From a previous round's fix commit: 0 (round 1).
