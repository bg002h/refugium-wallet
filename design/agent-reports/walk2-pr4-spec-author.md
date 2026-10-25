# Walk-2 PR 4: spec author record, erratum D24-E31 (W-38 stuck Shift)

Author: Opus, high effort (brief `coordinator/briefs/walk2-pr4-spec.md`, Brian
2026-10-25 "Go for 1 & 2"). Branch `spec/walk2-pr4` from main 5699e02. Spec commit
eb43405; this record is committed alone after it.

Outcome: D24-E31 is written as the brief's settled fix direction, with six numbered
build-impact items. **No STOP. 0 PROVISIONAL.** The direction was checked against the
Slint 1.18.1 and winit 0.30.13 sources and found sound (see "Soundness" below).

## What changed

1. **UI spec, erratum list status line.** It now reads "D24-E1 to D24-E34 are its
   only changes". The words "is not written yet" are gone.
2. **UI spec header, "Signet walk 2, PR 4 (stuck Shift): erratum D24-E31".** It sits
   after PR 3's build impact item 12 and gives the rule and the Why, with the cause
   cited to source lines. The Why covers Omarchy's `shift:both_capslock_cancel`, the
   Shift release named `Caps_Lock` and dropped, the modifier state built from key
   events alone, and the state cleared only on focus loss. It also mentions the
   `grp:alts_toggle` Alt case.
3. **UI spec header, "Build impact (walk-2 PR 4)", items 1 to 6:**
   1. `crates/mr-gui/src/modifiers.rs` with three functions. `releases_for(state,
      apple)` is the pure decision: a fixed key order and the macOS Ctrl/Cmd swap.
      `resync(window, state)` sends releases only. `resync_record()` is debug-only.
      Row `modifiers_releases_for_each_state` checks ten exact cases and names four
      mutants.
   2. `arm_first_frame_signal` installs one filter on every window it arms, for every
      renderer. The filter calls `ModifiersChanged` → `resync`, keeps the software
      first-frame branch, and always returns `Propagate`. The rows of `tests/xvfb.rs`
      pin the first-frame branch and stay unchanged.
   3. The three `w38_*` rows of 3f9f9a6 come in, with the RED row un-ignored. Two
      helpers are added: `w38_mods` and `w38_backtab`. `w38_shift_tab` and the RED
      row's second Shift press now include the platform's reports. The assertions are
      unchanged.
   4. New rows for ShiftR, Ctrl (both sides), Alt, and Super (Meta and MetaR).
   5. Row `w38_event_stream_held_modifier_kept`, steps (a) to (f). It checks that a
      report never presses a key, and never releases a key it reports held.
   6. Real-window wiring rows `w38_real_x11_filter_wired_{femtovg,software}`. They take
      the harness from 3f9f9a6 and use real xdotool keys under Xvfb. To run them in CI,
      `scripts/w38-xvfb-diag.sh` reads `$W38_XDOTOOL` and runs one test at a time, the
      flake's `xvfb` shell gains `pkgs.xdotool`, and CI's `xvfb` job gets one new step.
      This is a CI and flake change, and the build PR must say so.
4. **UI spec §5.5, new paragraph "Modifier keys" [D24-E31].** It gives the rule, what
   each modifier means, three must-not-happen bullets (no press, no release of a key
   reported held, no visible change on an agreeing report), every window and every
   renderer, and the AltGr limit.
5. **Framework addendum.** In G-1, `unstable-winit-030` now also serves the resync,
   and a Slint upgrade re-checks `on_winit_window_event` and re-runs the D24-E31 rows.
   In G-4, the window's one winit filter, with the replace-not-chain fact cited,
   carries the resync for every renderer. The §3 row "§5.5 keyboard operation" gains
   the mechanism: the key mapping, the macOS swap, Propagate, AltGr, and its tests.
6. **FOLLOWUPS:**
   - `walk2-pr4-build-impact`: items 1 to 6, each `owed-to-build`.
   - `slint-modifier-release-upstream`: ownerless and open. Filing it is Brian's
     call. The draft text is below.
7. **`scripts/spec-d24-e31-check.py`.** This is the gate for this PR (below).

## Ruling vs spec

- Fix direction (brief "Settled": a winit filter in `child.rs`, chained with the
  first-frame filter, that synthesizes releases on `ModifiersChanged`). It does affect
  spec text: D24-E31 is that text. The justification is Brian 2026-10-25 ("Go for 1 &
  2"), which took the diagnosis's recommended option 1.
- D24-E35 (PR #57) is not touched. PR #57 edits the same status line, from "...D24-E32
  to D24-E34" to "...to D24-E35", so the two PRs conflict on that one line. Whichever
  PR merges second takes "D24-E1 to D24-E35". No other hunk overlaps:
  - In the UI spec, #57 inserts between item 12 and "The fold table is §15", and so
    does this PR. Git can still conflict on that shared insertion point. If it does,
    keep both blocks, with D24-E31's first.
  - In FOLLOWUPS, this PR's entries go before `## walk2-pr3-build-impact`, and #57's
    go after it.

## Author decisions (none is Brian's: nothing the holder sees changes)

- **The aggregate state only.** The resync reads `m.state()`, never winit's per-side
  `lshift_state()`. On Wayland and X11 the per-side state is `Unknown`. A release on
  one side therefore waits for the report that gives the modifier as up. §5.5 states
  this.
- **The macOS mapping follows Slint's swap.** On macOS, Slint's winit backend maps Ctrl
  to its Meta and Cmd to its Control (`winitwindowadapter.rs` L1326-1341). Without the
  swap, a Ctrl report would release a Cmd that is still held, which breaks "no release
  of a key reported held". The swap is checked only as a table, since CI has no macOS.
- **Every window and every renderer.** The filter goes in through
  `arm_first_frame_signal`, so it covers both the UI child and the message-only child.
  Today's filter exists only when the rendering notifier is unsupported (software).
  Femtovg, Brian's default, would otherwise get no fix, so item 6 adds a real-window
  row for each renderer.
- **The wiring test shape.** It runs in-process, from the diagnosis's harness, with a
  debug-only `resync_record()`. The alternative was a launcher-level row with a hook
  that writes diag. It was not taken because both need real keys (xdotool), and the
  in-process harness is already proven: the diagnosis's X11 log shows
  `ModifiersChanged` SHIFT then 0x0 around a real Shift+Tab, at lines 42-46. Measured:
  the flake's pinned nixpkgs has `xdotool` 4.20260303.1
  (`nix eval --raw --inputs-from . nixpkgs#xdotool.version`).
- **AltGr is not covered.** winit's `ModifiersState` has no AltGr. A dropped AltGr
  release still lasts until focus loss, as before, and §5.5 says so.

## Soundness of the fix direction (checked, no STOP)

- **Order on Wayland.** winit pushes `ModifiersChanged` on `wl_keyboard.modifiers`,
  which comes after the key event (`wayland/seat/keyboard/mod.rs` L249-252). The release
  lands at the moment the platform clears the modifier.
- **No false release on X11.** Before a Shift press `KeyboardInput`, winit can report
  the core state without Shift (`update_mods_from_core_event`). That report comes before
  the press, so it releases nothing that is held. XIM replay restores the client state
  after the event. With a modifier held, every report includes it.
- **No false release on Windows.** winit drops AltGr's fake LCtrl. With AltGr held,
  `GetKeyState` reports Ctrl and Alt down, so the resync releases neither.
- **Re-entrancy.** Slint takes the filter out of its cell before calling it
  (`winitwindowadapter.rs` L1258-1260). `window.dispatch_event` inside the filter is an
  ordinary key event to Slint.
- **Harmless when Slint agrees.** `state_update` only sets a key to up again. No `.slint`
  file under `crates/mr-gui/ui` handles `key-released`, and none imports std-widgets
  (both checked by the gate). A read-only `TextInput` ignores the release (default
  `key-released`, `items/text.rs` L1169-1176).
- **Upstream.** Slint master at 592a25e3 (2026-10-25) still has an empty winit column
  for `CapsLock` (`internal/common/key_codes.rs` L44), and no `.rs` file under
  `internal/backends/winit/` names `ModifiersChanged`. Checked through the GitHub API.
  The latest release is v1.18.1. Issue #6263 is closed and covers a different trigger.

## Machine checks run

`python3 scripts/spec-d24-e31-check.py --followups design/FOLLOWUPS.md`, on eb43405:

```
exit=0
111 ok lines; 13 of them source cites (Slint 1.18.1, winit 0.30.13 in the cargo registry)
PASS: 0 failed
```

It runs these checks:

- **Cites.** Each cited line exists and says what the spec says. i-slint-backend-winit
  1.18.1 never names `ModifiersChanged`.
- **Tree.** Today's single filter sits inside `if notifier.is_err()`. Both windows arm
  through `arm_first_frame_signal`. No ui `key-released`, no std-widgets. The new module
  and rows do not exist yet.
- **3f9f9a6.** The helpers, rows, `#[ignore]`, `fwd` of 8, the harness's focus and
  `shift+Tab` arguments and 800 ms wait, and the runner are all present.
- **X11 log.** Lines 42-46 show SHIFT, Shift released, then empty.
- **Item 1.** All ten cases equal a reference `releases_for`, and each of the four named
  mutants fails at least one case.
- **Items 3 to 5.** A model of Slint's state (`window.rs` L1351-1369) runs every row's
  stream:
  - Each row passes with the spec's resync.
  - Each row fails the resync the spec names, at the step the spec names.
  - The stops in items 4 and 5 equal the model's.
- **Spec text, framework text and FOLLOWUPS entries.**

The gate fails on broken copies (exit 1 each):

```
SPEC=<(C, true) case wrong>        FAIL item 1: (C, true) gives ['Shift', 'ShiftR', 'Control', 'ControlR', 'Alt']
SPEC=<item 5 step (e) fwd[5]>      FAIL spec: w38_event_stream_held_modifier_kept's stops [7, 8, 7, 7, 6, 6, 6] are the model's [7, 8, 7, 7, 6, 5, 6]
SPEC=<old status line>             FAIL the status line lists D24-E1 to D24-E34
FRAMEWORK=<no macOS swap>          FAIL framework §3 row "§5.5 keyboard operation": the mechanism and the macOS swap
```

Other checks, all on eb43405:

- `bash ci/code-docs-check.sh`: ok (213 code files, 353 docs files, 21 listed as code).
- `bash ci/run-decision-test.sh`: 75 passed, 0 failed.
- `python3 scripts/spec-walk2-pr3-check.py --followups design/FOLLOWUPS.md`: exit 0
  (mr 922027fe).
- `cargo nextest run --locked -p refugium-view --test wizard_texts --test create_round`
  (the tests that read the UI spec): 109 passed.

Full CI (linux, windows, policy, xvfb, regtest) runs on the draft PR, because the two
spec files count as code under `ci.yml`'s path filter.

**Not covered by the gate:**

- That the build installs the filter for femtovg. Only a real window shows this, which
  is what item 6's rows are for.
- Wayland itself: there is no compositor here, and the live A/B test was inconclusive.
- macOS: only the table is checked.
- The model is the gate's transcription of items 3 to 5's streams, and a reviewer
  compares it with the spec text. The checks of the stops in items 4 and 5 tie the
  model to the spec. The RED row's stream is transcribed, not parsed.
- The English of the texts.

## Draft upstream issue (for `slint-modifier-release-upstream`; not filed)

> **winit backend: modifier stays held when its release is named by a level-2 keysym
> (Shift with `shift:both_capslock_cancel`); `ModifiersChanged` is ignored**
>
> Slint 1.18.1 (and master 592a25e3), winit backend, Linux Wayland (seen on Hyprland,
> Omarchy's default `kb_options = compose:caps,shift:both_capslock_cancel`).
>
> With that xkb option each Shift key has a second level, `Caps_Lock`. winit 0.30.13
> names a key from its xkb state before the compositor's `wl_keyboard.modifiers`
> update. At Shift's release that state still has Shift, so the release arrives as
> `Key::Named(CapsLock)`. `i-slint-common` `key_codes.rs` has no winit mapping for
> CapsLock, so `to_slint_key` returns `""` and the event is dropped ("Failed to
> translate the key event"). Slint's modifier state is built only from key events
> (`InternalKeyboardModifierState::state_update`), and the backend never reads
> `WindowEvent::ModifiersChanged`. Shift therefore stays held until the window loses
> focus: Tab moves focus backward, clicks extend selections, and the wheel scrolls
> horizontally. `grp:alts_toggle` does the same to Alt (its releases are named
> `ISO_Next_Group` / `ISO_Prev_Group`).
>
> Repro: on Wayland, set that `kb_options`, press and release Shift once in any Slint
> winit window with focusable items, then press Tab.
>
> Suggested fixes: (a) on `ModifiersChanged`, clear every modifier the platform reports
> up; or (b) map a release by `physical_key` (`ShiftLeft`/`ShiftRight`, and so on) to
> the modifier's code whatever the logical key. Related but different: #6263 (a window
> closed while a modifier was held).
>
> Workaround in our app: a `WinitWindowAccessor::on_winit_window_event` filter that,
> on `ModifiersChanged`, dispatches `KeyReleased` for each Slint modifier key whose
> modifier is reported up.

## STOPs

None.
