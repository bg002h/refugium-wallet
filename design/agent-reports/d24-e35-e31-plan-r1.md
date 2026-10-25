r1: 0C/0I/6M/2N

# D24-E35 + E31 plan review r1

Reviewer: Opus, medium effort, 2026-10-25. Brief
`coordinator/briefs/d24-e35-e31-plan-r1.md`. Artifact: refugium-wallet PR #59,
`design/PLAN_d24_e35_e31.md` and the OP-1 spec erratum (86f4918), head eb82afa,
reviewed whole (plan, erratum, coverage map, gate, measure output, 3f9f9a6's
files, the code the plan names).

## Verdict

An Opus implementer can build D24-E35 and D24-E31 from this plan and the spec
without making a design decision. Every RED row fails on the wrong
implementation it names, with the exceptions listed as Minors below. Those are
Catches cells that claim more than the row tests, and none of them leaves a
guarantee untested. The OP-1 erratum agrees with the rest of the spec,
FOLLOWUPS item 6, `spec-d24-e31-check.py` and the framework addendum. No
Critical or Important.

## Gate re-run

`FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/plan-gate-d24-e35-e31.sh` on
eb82afa: **29 passed, 0 failed, exit 0** (checker 34 passed; e35 check 133 ok;
e31 check 120 ok; code-docs ok; run-decision 77 passed; #108 merge commit
eddde265 and merge-base exit 0; filters S0-S4 parse and match 0/2/3/0/0;
measure: all 18 screens match). Log:
`/scratch/code/shibboleth/rw-plan-gate-r1.log`.

## Checked and sound (the NOT COVERED line)

- **Resync filter, re-entrancy.** `i-slint-backend-winit` 1.18.1
  `winitwindowadapter.rs` L1258-1260 takes the filter out of its `Cell` before
  calling it and puts it back afterwards. So `resync`'s
  `window.dispatch_event` inside the filter cannot re-enter it, and Slint
  ignores `ModifiersChanged` (no match in the adapter), so `Propagate` is
  harmless. No `key-released` handler exists in `crates/mr-gui/ui`.
  `protocol::send` (first frame, `ui_child` false) only writes stdout, so
  `arm_first_frame_signal` is safe in the w38 test process.
- **macOS swap, AltGr, a modifier still held.** `releases_for` takes `apple` as
  a parameter, so all ten cases (both `apple` values) run on Linux; the
  (no-swap) and (altgr) mutants are caught. `w38_event_stream_held_modifier_kept`
  fails at RED at step (f), and fails the presses-held mutant at (a): traced by
  hand against Slint's `state_update` (`input.rs` L415-428).
- **Screen list.** `Route::ALL` is guarded by `route_all_is_the_ui_route_enum`
  against `bridge.slint`'s `export enum Route` (17 values: as a set, by count,
  each once). `shell::to_ui` and `from_ui` are both exhaustive matches, so a
  route missing from `ALL` fails the guard. The list can shrink only if a screen
  is removed from both enums. Measured stop counts are reachable stops: the
  measure log shows Start and Send wrapping on the 4th Tab.
- **Real-window rows.** The initial route is `Route::Start`
  (`refugium-view/src/app.rs` L44), and Start's three buttons are static
  (`start.slint`), so the Start rows do not depend on whether start-up runs.
  `focused()` truncates labels to 40 characters, and the Mint-page labels are
  28, 39 and 37 characters, so they stay distinct. The femtovg rows catch
  notifier-only (the record stays empty). The flake's `xvfb` shell already has
  Mesa, `xorg-server` and nextest; the CI step comes after the dependency fetch.
  The diag script's `set -u` is handled by `${1:-${W38_XDOTOOL:-}}`.
- **Existing tests.** I checked the plan's G1-G14 hits against the tree. Also
  checked and not contradicted: the three `Fake::Usage` uses (lead, state,
  `contains`, kept-card save bytes); `look_of`/`check_looks` (it parses `id :=
  Type` anywhere, so ids inside repeaters work); `round_sources` token scans (no
  new tokens); the texts-constant name lists (they do not enumerate all
  constants). The " days" bump changes only `tip.rs` (`git diff --stat 922027fe
  eddde265 -- Cargo.toml Cargo.lock crates/mr-codec/`), so the `[patch]` block
  stays valid. No test quotes "more than 180" or "disagree by".
- **Layout.** `Muted` (create.slint L398) and `SelectableNotice` have no
  `max-width`. Step 3's lines go inside the `path-state == 1 || 2` layout, after
  the separate state-2 lead layout, so the order (lead, failure, W1, W2, note,
  button) holds. Minted's repeater stays between the to-dos and "Keep a copy".
- **OP-1 erratum.** Five xdotool keys: Tab to stop 1, then the 4-key prefix.
  "key 3 then moves forward, to stop 1" is right (Start has 3 stops and wraps,
  as the measure log shows). FOLLOWUPS item 6 and the e31 check follow it, and
  the framework addendum names no key list. No other text quotes `s1` to `s4`
  or "four keys" (grep of `design/*.md` and `scripts/`).
- Deferred minors in touched text: FOLLOWUPS holds no open `deferred-minor` for
  D24-E35, D24-E31 or walk-2 PR 4, so there is nothing to re-grade.

## Minor

- M-1 [fold, Opus high] `w38_every_screen_shift_tab_back_one_forward_one` and OP-2 (A): the cell makes "1. Tab -> stop 2 (not stop 1)" unconditional after "else n >= 2". Read literally, a one-stop route presses Tab, wraps to its one stop and fails. Fix: "when `n == 1` … the route is reported and the loop goes on to the next route; no key is pressed on it".
- M-2 [pre-existing in bbdc4d1, Opus high] That row's Catches "(resync-presses)" does not hold for a resync that presses the keys a report gives as held: `w38_mods(S)` presses Shift again, `w38_mods(empty)` releases it, and key 4 goes forward. `held_modifier_kept` (a) already catches this. Fix: drop it from the cell.
- M-3 [pre-existing] Mutants named in Catches cells but missing from the step's "Build mutants": S3 (state1-only), and S4 (resync-presses, backtab-only, late-report on the real-window rows). So the protocol's "a build mutant that does not fail its row" STOP never covers them. Fix: list them in Build mutants, or mark them "(covered by <row>)".
- M-4 [pre-existing] S1: rewriting `minted_warnings_set_end` to read `.text` changes `MintedView.warnings`' type at RED. `crates/mr-gui/src/create_round.rs` L1096 (`strings(&v.warnings)`) then no longer compiles, yet the plan maps `.text` there only at S1 GREEN. Fix: "the RED commit also maps `w.text` at create_round.rs L1096".
- M-5 [pre-existing] Implementer protocol: "the RED commit's rows fail for the reason their Catches cell gives" lets only rewritten rows pass at RED. The taken rows with an empty Catches cell (`w38_minted_tab_order_forward_and_mirrors_backtab`, `w38_event_stream_release_delivered_tab_forward`, `w38_real_x11_shift_tab_on_minted`) pass at RED too. Fix: extend the exemption to "(taken)" rows with an empty Catches cell.
- M-6 [pre-existing] The "Measured" column "First stops" is lossy. Send shows only "Back to start" where the log has 3 distinct stops; Balance, RoundReceive and Node also show fewer stops than the log, and commas inside labels make the cells ambiguous. No row depends on these cells. Fix: join the stops with " | " as the log does.

## Nit

- N-1 S4 RED: `nix shell nixpkgs#xdotool` resolves the registry's nixpkgs, not the flake's lock; use `nix build --no-link --print-out-paths .#…` or `nixpkgs/<locked rev>#xdotool`.
- N-2 `ScriptedCreate`: "a request with no keys" is `req.keys.keys.is_empty()` (`run.rs` L74-76); name the field.

## Design note (ungraded)

R-3 reads "every screen" as every `Route`. Create steps 2 to 4, Minted and
Restore's later steps are not in the enumeration; the Mint page is covered by
the separate headless and real-window rows that REQUIRED (b) also asks for.
