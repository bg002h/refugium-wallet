# GUI-M1 — dashboard implementation report (implementer subagent)

Branch `gui-dashboard` in worktree `/home/claude/wt/dashboard`, from `205bf2d` (the
finished shell). Scope: plan U2 / UI spec §7 on **stand-in data** (Brian's decided
scope). Not pushed.

## File map

Owned (new or rewritten):

- `crates/refugium-view/src/dashboard/mod.rs` — the typed model. `DashboardData`
  (input, shaped after plan A2/A4; every field's rustdoc names the plan id that will
  supply it: A1 tip and node state, A2 setups/epochs/tags/D-items/hand-out state/
  ceiling/waypoint, A4 spending wallet, `send_offered` and the pending-broadcast
  lookup, M0c refusal kinds and mr's text) and `DashboardView` (output, every string
  worded). `banner_text` (D-2), `path_line` (D-3), `EpochStatus` labels/icons/hatching.
- `crates/refugium-view/src/dashboard/format.rs` — UI §5.4: `amount` (8 decimals, "."),
  `about_date` ("about Mon YYYY", UTC, from `mr_codec::tip::format_date`), `block`,
  `when` (height beside every date, from `mr_codec::tip::height_time`; "reached" for a
  passed height, mr's word; height only with no tip), `wait_text`
  (`mr_codec::hot::days_text` at `tip::DATE_SECONDS_PER_BLOCK`, as mr's hand-out does),
  `epoch_numeral`/`epoch_title`/`epoch_a11y`/`epoch_command` (Origin, Roman, Arabic
  above XXXIX, "Epoch 3"/"Origin epoch", "(mr epoch n)").
- `crates/refugium-view/src/dashboard/texts.rs` — verbatim spec texts (pinned by tests)
  kept apart from **pending-U0** words (each says so).
- `crates/refugium-view/src/dashboard/fixtures.rs` — stand-in data per shell fixture
  profile: mainnet (3-of-5 two heirs, epoch I Move soon, signer gap, recheck due; plus an
  unfunded owner-and-heir needing "Register this member"; spending wallet above the
  ceiling), signet (2-of-3 one heir, epoch III Refresh soon = §7's D-2 example
  verbatim, a reorder refusal), testnet4 (owner-and-heir opened from plates, far
  deadlines, short-window refusal; 3-of-5 waiting for holder Dana's sitting; A4
  pending-broadcast record with lookup waiting, no send), testnet3 (no setup), regtest
  (no node: no amounts, no dates). No rule computes anything: tags, D-2 order, ways out
  and `send_offered` are fixture values; a test checks the tags agree with §7's
  triggers for the heights given.
- `crates/mr-gui/src/dashboard.rs` — converts the view into Slint structs, wires the
  callbacks (Plan the move → Recovery manual; ways out, plate checks, spending
  receive/send → stand-in notice naming the plan; nothing signed, sent or handed out),
  resets selection on a profile change, and the dashboard's screenshot `SHOTS`.
- `crates/mr-gui/ui/dashboard/dashboard.slint` — `DashboardBridge` + structs/enums, the
  screen (header, next-start notice, D-2 amber banner with icons, D-1 cards, setup
  picker, D-3 horizon with Origin shield, hatched amber bars, tags with icon, selected
  column's paths and "Plan the move", D-4, D-5, per-setup Receive state, spending wallet
  with Receive/Send/"This computer was lost or compromised"), the spike's look.
- Tests: `crates/refugium-view/tests/dashboard_format.rs` (10),
  `dashboard_model.rs` (7); `crates/mr-gui/tests/dashboard_behaviour.rs` (11),
  `dashboard_accessibility.rs` (2: tree dump + 44 px + numeral names + one selected
  column per state; keyboard-only traversal to wrap with exactly one visible ring at
  every stop), `dashboard_contrast.rs` (1).
- Goldens (G-18, 1x): `dashboard-overview-mainnet` (regenerated, it is the dashboard's),
  new `dashboard-overview-mainnet-narrow`, `-mainnet-full`, `-signet`,
  `-signet-full-narrow`, `-testnet4-full`, `-testnet3-empty`, `-regtest-no-node`.
  1.5x/2x are rendered by the shell's existing scale test (size only).

## Shared-file edits (all minimal, additive)

1. `crates/refugium-view/Cargo.toml`: `mr-codec = { workspace = true }` (the pinned
   crate mr-gui already links; no new crate in the graph). `Cargo.lock`: +3 lines
   (refugium-view's dependency list).
2. `crates/mr-gui/src/screenshot.rs` `render_all`: iterates
   `SHOTS.iter().chain(crate::dashboard::SHOTS)` (one line + comment).
3. `crates/mr-gui/ui/shell.slint`, narrow branch: `Content { min-height: max(480px,
   root.height - 52px) }` instead of `480px`, so a screen that scrolls inside itself
   gets the window less the footer. Moved **no** other golden (all shell/wizard goldens
   still match).
4. `crates/mr-gui/tests/keyboard.rs` `traverse`: lists the controls on a 6000 px tall
   capture before tabbing (a scrolling screen keeps controls below the fold, which the
   testing backend's `is_visible` hides). No assertion weakened.

Not edited: app.slint, bridge.slint, widgets.slint, theme.slint, fixtures.rs, route.rs,
root Cargo.toml (the compiler emits the dashboard's structs for Rust without an export).

## Commands (final, captured once to `/home/claude/target/logs-dashboard/final.log`)

| Command | Result |
|---|---|
| `cargo +1.92.0 fmt --check` | exit 0 |
| `cargo +1.92.0 clippy --locked --all-targets -- -D warnings` | exit 0 |
| `cargo +1.92.0 nextest run --locked --no-fail-fast` | 88 run, 88 passed (was 57; +31) |
| `cargo +1.92.0 test --locked --doc --workspace` | exit 0 |
| `scripts/codec-check.sh` | one copy each; ms-codec exception listed |
| `scripts/check-unwrap-deny.sh` | static ok; planted unwraps fail; tree passes (run with the new files staged: the script copies `git ls-files`) |
| `scripts/xvfb-smoke.sh` (femtovg and `--software-render`, G-8 libs via `LD_LIBRARY_PATH`) | both "first frame, crash, message window: ok" |

`CARGO_TARGET_DIR=/home/claude/target/dashboard`, `-j 3`.

## Spec / plan ids covered

UI §7: terms, D-1 (total, per setup with shape and funded members, spending wallet with
its note, waypoint card), hot-balance ceiling line and "Move the excess to cold", D-2
(amber, icons, earliest first, §7's example verbatim, §8.1 holder sitting, §11 deposit
deadline), D-3 (columns from Origin, column date = earliest non-quorum opening, paths in
words with library durations), status tags (5, icon + colour + hatching), D-4
(verified / held by kit / "Check plate L in a sitting" / re-check), D-5 (records, gap,
"unknown, re-check your signers"), lead time line, "Plan the move", Receive states
(ready, holder sitting with the verbatim way out, register first, refusal with ways out
by kind: consent now only for reorder/lockup, longest lead + move for a window), send
limits verbatim, compromise entry. §5.4 in full; §5.5 (names, 44 px, keyboard, ring);
§10.2 (no invented amounts/dates without a node); §10.3 next-start clause; §12 several
setups. Plan U2 Done-when (stand-in): pending-broadcast record → next-start text and no
send before the lookup answers. Framework §3 rows (selection semantics, numeral names,
tag spoken), §7 G-18/G-19/G-20 layer 1.

## Deferred (TODO hooks name the plan id)

A2 real model (all of `DashboardData`), A1 tip, A4 send/receive/pending record and the
real lookup, M0c `hand_out` and mr's refusal texts (fixture texts say "Stand-in"), A3b
"Show on signer", step-8 registration, U5/M0g move-procedure page (Plan the move only
navigates), A11 calendar export, A9/S6 plate re-checks, U6 compromise flow and waypoint
fixture (wording and card exist, no fixture), lead-time editor (§7 floor/warning), the
expected-amount field of spending Receive, the sidebar Receive route (still the shell's
placeholder; per-setup Receive is on the Overview). G-20 layer 2 (AT-SPI). Goldens at
1x only.

## Spec contradictions and findings

1. **§5.1 vs §7 on bars:** §5.1 says every amber state has "on bars, a hatched fill";
   §7's table gives Open a "solid bar". Followed §7 (Refresh/Move soon hatched, Open
   solid).
2. **D-2 is "the earliest …" (one item)** but §7, §8.1 and §11 each add D-2 items. The
   screen shows all A2-ordered items, the first prominent. UI owner to confirm.
3. **Wording the spec does not fix** (all in `texts.rs` as pending U0): D-2 Move soon /
   Open sentences (built on the Refresh example), step 9's disabled reason, signer-gap,
   holder-sitting and plate re-check items, "Use the longest lead", "Enter the consent
   lines again", "Consent now (Advanced)", the lookup states, "Plates"/"Signers"/
   "Epoch horizon · …"/"Receive · …" titles, the kicker and heading. "about Mon YYYY"
   read as a 3-letter month. "verified <date>" has no date format: ISO used.
4. **Next-start text:** §10.3 gives a clause, the plan calls it "the UI owner's
   next-start text"; shown as one sentence of the clause.
5. **Slint 1.18.1, focus:** Tab moves focus into a Flickable's clipped area but never
   scrolls to it (`i-slint-core` `window.rs` `is_visible_or_clipped_by_flickable`), so
   rings went out of sight. The dashboard scrolls the focused control into view itself
   (`DashFocus` global, page and horizon Flickables).
6. **Slint 1.18.1, layout:** an `if`/`for` child adds nothing to its parent's layout
   info (`i-slint-compiler` `passes/default_geometry.rs`, "FIXME … #407"), so the shell's
   `Content` has preferred height 0 and its Flickable could not scroll a tall screen.
   Hence the dashboard's own page Flickable and shared edit 3. Later tall screens (U3+)
   need the same, or the shell should route screens through a layout.
7. The testing backend's search skips clipped elements (`ElementHandle` uses
   `is_visible`), hence the tall listing in the traversal tests.
8. On the narrow window the D-3 columns scroll sideways (min 116 px each); keyboard
   reveal covers them. Very narrow widths (360 px) can overflow rows of three refusal
   buttons; no golden at 360.
