wd-d23-3: 0C/3I/3M/2N

# Whole-diff adversarial review: GUI lane D23, phase D23-3 (PR #26, build/d23-3)

Reviewer: Opus, medium effort, independent of the implementer and of the STOP
decision agent. Head 7e00b4bc, base origin/main 6d39a039. Read-only in the
worktree; builds, mutations and probes ran on a scratch clone at 7e00b4bc
(`CARGO_TARGET_DIR=/scratch/code/shibboleth/review-d23-3-target`), both
removed afterwards.

## Machine checks run

- Baseline at 7e00b4bc: `cargo nextest run --locked -p refugium-view -p mr-gui
  -E 'binary(create_round) | binary(create_round_behaviour)'`: 63 run, 63
  passed (50 planned rows, 8 `stop_*` model rows, 3 planned GUI rows, the
  added `node_screen_gated_during_mint`, `stop_8_inputs_disabled_during_mint`).
- Row names: all 53 plan row names (extracted from the D23-3 tables) are
  present by exact function name at RED 2d03fcf and at 7e00b4b. RED adds
  only tests (plus the `routes_round_trip` list line and the dev-dependency);
  `refugium_view::create` does not exist at RED, so every row fails to
  compile there. RED-to-head test diff: only the `CreateRequest` destructure
  by reference with derefs, one dropped `as_deref`, and the GUI window height
  (2400 to 40000); no assertion weakened.
- Mutations (scratch copy, each reverted):
  - A, the path line drawn whatever the node state (both `Synced` guards
    removed): only `create_waits_when_not_synced` fails;
    `create_step3_path_line_waits_for_synced` PASSES (finding I-1).
  - B, the consent recorded before Mint's gate (STOP 1 option B):
    `stop_1_tick_waits_when_not_synced` and `create_consent_tick_is_a_mint`
    fail.
  - C, "Save as text file…" writing the refusal panel's lines when one shows:
    `create_remint_failure_keeps_card` fails.
  - D, a failed re-Mint (R10/R14) clearing the card:
    `create_remint_failure_keeps_card` and `stop_3_refused_panel_goes` fail.
  - E (GUI), the bridge accepting a preset change during a Mint, and the close
    request never asking: `stop_8_inputs_disabled_during_mint`,
    `create_print_button` and `create_close_question_unsaved` fail.
- Probes (scratch tests, not committed): close requested on the Node screen
  with an unsaved Minted card (I-2); step 3 open while Not connected, then a
  Connect giving Synced (I-3).
- Pins: mr-codec stays at 922027fe (Cargo.lock source rev); the only lock
  change is `serde_json` (1.0.151, already in the graph) as a refugium-view
  dev-dependency. No crate new to the graph.
- Goldens: opened `shell-start@1x` and `shell-start-narrow@1x`: the start
  screen with "Create a setup", "Open a setup from its plates", "Connect to
  your node", status bar "Not connected"; nothing else moved.

## Critical

None.

## Important

### I-1 [build] `create_step3_path_line_waits_for_synced` passes on the wrong implementation its row names

Location: `crates/refugium-view/tests/create_round.rs`,
`create_step3_path_line_waits_for_synced`.

The plan row's Catches cell is "a path line drawn at the session tip whatever
the node state (shown while Node not reachable)". The test reaches Node not
reachable by a Connect that fails check 1 (no cookie), and Syncing by a
Connect that ends Syncing; in both the node has no session tip, so a model
that drops the `Synced` guards in `CreateModel::path_call` and `path_line`
still makes no call (`session_tip()?` is `None`) and still shows the waiting
text (no `path` result). Run (mutation A): the row passes; only
`create_waits_when_not_synced` catches it. The row's own named mutant
survives it, so it cannot fail on the behaviour it is listed to pin.

Fix: reach the row's Node not reachable case from a Synced node with a
session tip (a Synced Connect, then a row R1 or R13 reply to a fake Balance
read, as `balance_read_fails` does), open step 3 there and assert the waiting
text and no `api::create` call; keep the other two cases. Re-run mutation A
and show this row failing.

### I-2 [build] The close question is not shown when Refugium is closed from any screen but Create's

Location: `crates/mr-gui/ui/round/create.slint` (`if CreateBridge.close-asking:
Modal` inside `CreateScreen`); `crates/mr-gui/src/create_round.rs`
(`on_close_requested`); `crates/mr-gui/ui/shell.slint` (`CreateScreen` exists
only while `route == create-setup`).

Failure: Mint a card, do not save it, leave Create (the header's back to the
start screen, or "Connect to your node" to look at the node), then close the
window. `on_close_requested` returns `KeepWindowShown` and sets
`close_asking`, but the modal lives in `CreateScreen`, which is not in the
tree, so nothing is shown: the window simply does not close, every time,
with no text. Probe on the testing backend: after `invoke_navigate(Node)` and
`CloseRequested`, `is_visible() == true` and the label "Close Refugium? The
card is not saved anywhere." is absent. §8.3: "Closing Refugium with a Minted
card not saved asks …" is unmet on every other route, and the holder gets a
dead close button rather than a refusal that names the problem (likelihood
test condition 1 fails; one ordinary step, leaving Create, reaches it).

Fix: show the close question at the window level (a modal in `AppWindow`, as
the footer is), or navigate to `Route::CreateSetup` before raising it. Add a
row: Minted, not saved, route Node (and Start), close requested: the question
with "Close" and "Go back" shows; "Close" closes.

### I-3 [build] Step 3's "shows once your node is synced" never shows after the node becomes Synced

Location: `crates/mr-gui/src/create_round.rs` (the path line call starts only
in `on_open_step` when `n == 3`; `node.on_change` only redraws);
`CreateModel::path_line` (Synced with no result gives `path_waits("Synced")`,
build reading 9).

Failure (probe): open Create while Not connected (or Syncing), fill steps 1
and 2, open step 3: "The path for each seat's key shows once your node is
synced (Node: Not connected)." Connect (Synced). Step 3 now reads "… shows
once your node is synced (Node: Synced)." and stays so: no path call is made,
and the rail does not let the holder re-open the current step (`visitable:
r.open && !r.current`); only going to step 2 and pressing Continue recovers.
Following the screen's advice literally (get the node synced) never gives the
path, and without the path no seat's key can be exported, so Create stalls
at its first real step. This is FOLLOWUPS `ui-spec-d24-r1-create-balance-send`
M-3, re-graded: the build now meets it on the ordinary first-run path (Refugium
starts Not connected or Syncing; waiting is what the text says to do), so
the likelihood test's condition 3 fails, and the text is a promise the build
does not keep (advice lens). The spec's call list ("when step 3 opens, and
again after any change to steps 1 or 2") does not name this moment, so the
implementer built the literal and recorded it as a reading rather than a STOP.

Fix: a STOP decision (the deferred M-3's own text proposes it): also make the
path line call when the node state becomes Synced while step 3 is shown (and
when Create's route is entered at step 3 with no result); in
`create_round.rs`, from the `node.on_change` listener, call
`start_path_call` when `current_step() == 3`, the node is Synced and the
model has no path result for the current generation. Row: the probe above,
asserting `path_state == 1` and the `--keys` legend after the Connect.

## Minor

- M-1 [build] A step 1 to 3 change leaves a Mint's earlier refusal (`shown`,
  no card) and a job's reply text (`job_text`) on step 4, and `begin_mint`
  does not clear `job_text`, so an R10/R14 text stays beside "Refugium is
  minting the card." during the next Mint; the stale refusal also keeps its
  consent tick offered for the changed setup (mr still judges every Mint:
  fails closed).
- M-2 [build] `step2_complete` is true with no participant rows at all
  (`all` over an empty list), so step 2's Continue opens step 3 with no
  role; mr's refusal shows as the path line's other result (fails closed).
- M-3 [build] The bridge's `toggle-consent` untick path is not refused while
  a Mint runs (the box is disabled in the UI and the generation check drops
  that Mint's result, so no wrong card); STOP 8's bridge-level refusal covers
  steps 1 to 3 only.

## Nit

- N-1 [build] The presets are read from `mr_codec::app::create::TEMPLATE_PRESETS`,
  a `#[doc(hidden)]` module (reading 13): a later pin bump may move it
  without notice; `preset_descriptions_are_the_pinned_mr_sources` would catch
  a text change, not a move.
- N-2 [build] `CFLAGS_x86_64_unknown_linux_gnu` shadows any plain `CFLAGS`
  for the cc crate (it takes the first variable found); none is set today.

## Checks with no finding

1. Spec vs code: §8.3 steps 1 to 5, the request fields (exhaustive
   destructure; every unset field equals `CreateRequest::default()`'s),
   tokens, letters and the letter table, SLIP-132 and PMD-7h normalisation,
   key clearing after a change, the path line at the session tip with no
   Core call, Mint as a job (its own `getblockchaininfo`, R14, then
   `api::create` at that reply's tip), consents as Mint jobs [D24-E1], MR-2
   and MR-3 [D24-E2] (kept card, "This Mint was refused" panel below it,
   save writes only the kept card's lines), code 0 `None` as code 2, step 5's
   slices, steps 6 to 9 disabled, "Print…" disabled with its reason, the
   save dialog's default path, Network::Signet on every call: as the spec
   says, apart from I-2 and I-3.
2. RED/GREEN honesty: as above; every row exists by name, fails (to compile)
   at RED, passes at head; the added rows are labelled as added.
3. False PASS: mutations A to E above; I-1 is the one row that misses its
   named mutant. Every other mutation was caught by the rows the plan names
   for it.
4. Pins: as above.
5. Advice lens: the new texts (§8.3's, PMD-7h's label refusal, STOP 7's save
   texts) each name a step the holder can take, except step 3's waiting text
   (I-3) and PMD-7h's text for a label past the last seat (deferred tests
   M-11, fails closed).
6. Readings 1 to 13: each is consistent with the spec or fails closed; 9 is
   I-3; 7 (`heir_card` sent for every heir) and 8 (an executor with no helper
   row sends `executor:` and mr refuses) were checked against the code.
7. STOPs: STOP 4 (the tick is the question's only form; PMD-2's "without
   the tick, mr's refusal stands" needs Continue without it), STOP 5
   (§4.1.1's "only the lines whose flag occurs" defines code 1's state; the
   real call's panel names no `--keys`, re-asserted on the real call) and
   STOP 7a (the row names "Go back") are each decided by the quotes given.
   STOPs 1, 2, 3, 6, 7b-d and 8 are fail-closed (no consent recorded with no
   Mint; a card never outlives the inputs it was minted for; a failed write
   is not counted as saved; inputs frozen during a Mint with the generation
   check as defence), and each has a row that fails on its alternative
   (mutation B for STOP 1). No decision lets a Mint past an mr refusal or
   shows a legend line for a flag the panel does not name.
8. `flake.nix` d9dd2b3: `CFLAGS_x86_64_unknown_linux_gnu = "-g0"` is set only
   in the `linux-portable` derivation (cargo-zigbuild, target
   x86_64-unknown-linux-gnu.2.28; no CFLAGS was set before); `-g0` removes C
   debug info only, and the release profile has `strip = true` and
   `debug = false`, so the shipped binary carries no debug info either way.
   `windows` and `linux-nix-native` are untouched, and G-13 still compares
   both stores' NAR hashes of every locally built output; nothing in the
   comparison is relaxed.
