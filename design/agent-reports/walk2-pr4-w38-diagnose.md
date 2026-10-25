# Walk-2 PR 4: W-38 reproduce and diagnose

Diagnosis only: no product code and no spec text changed. Base: main
`5699e02`. Branch `reports/walk2-pr4-w38-diagnose` adds this report, three
`w38_*` rows at the end of `crates/mr-gui/tests/round_screens.rs` (the RED row
is `#[ignore]`d), an ignored real-window harness
`crates/mr-gui/tests/w38_xvfb.rs`, and its runner `scripts/w38-xvfb-diag.sh`.
Run logs: `/scratch/code/shibboleth/rw-d23-8-logs/w38-diag/`.

## 1. Brian's hypothesis: refuted

The hypothesis was that the Mint page's Tab order is backwards, or that Tab
runs backwards from some element such as the large text block or the action
bar. It is refuted on all three points.

1. **Focus-chain order.** On Create step 4 Minted (1440 x 700), plain Tab from
   a fresh page goes forward through all 23 stops in order: Back to start, the
   rail's five steps, the page's blocks top to bottom (set line, set id,
   digest, card, …, Save as text file…, Print…, Show details, the two
   first-word ticks), then the bar's Back, Mint and Continue. Backtab walks the
   same stops in exact reverse. The row `w38_minted_tab_order_forward_and_mirrors_backtab`
   checks this and passes. Since the action bar comes after the page in the
   tree (create.slint `ActionBar`, "After the page in the tree"), the bar is
   reached last, as intended.
2. **Where backward Tab starts.** Backward Tab is not tied to any element. It
   starts at the first Shift press whose release Slint never receives. After
   that, every plain Tab goes backward from whatever stop has focus: a rail
   step, a page block or a button (see the RED output in §3). Brian saw it
   first on the Mint page because that was where he first pressed Shift. He
   typed lowercase letters (W-15) and pasted the key records, so he never
   pressed Shift before then.
3. **The selection and wheel symptoms.** Focus on a read-only TextInput does
   not explain them; a held Shift does.
   - Wheel events are routed by pointer position, not by focus.
   - On a plain click, a TextInput moves its anchor to the click point, so the
     click collapses any selection. It keeps the old anchor, and so extends
     the selection, only when Slint thinks Shift is held
     (i-slint-core 1.18.1 `items/text.rs:921`).
   - The page's Flickable swaps the wheel's x and y deltas when Shift is held
     (`items/flickable.rs:689`). A notch down then scrolls sideways, and the
     page does not move. The RED row measures 0 px of movement; the control
     row, with Shift released, scrolls.

## 2. Root cause

**Slint's modifier state keeps Shift held because winit names the Shift
release `Caps_Lock` on Omarchy's default keymap, and Slint drops that
release.**

The chain, cited:

1. **Omarchy's keymap.** `/usr/share/omarchy/default/hypr/input.lua:37` sets
   `kb_options = "compose:caps,shift:both_capslock_cancel"`. This machine's
   Hyprland has the same value (`hyprctl getoption input:kb_options` gives
   `compose:caps,shift:both_capslock_cancel`). The option gives each Shift key
   a second level, `[Shift_L, Caps_Lock]` with type `ALPHABETIC`, where
   `map[Shift] = Level2`.
2. **winit names the release Caps_Lock.** On Wayland, winit 0.30.13 names a
   key from its xkb state as the compositor last set it. Key events pass
   through `wayland/seat/keyboard/mod.rs:374-376` to
   `common/xkb/state.rs:47-48` (`xkb_state_key_get_one_sym`). That state
   changes only on `wl_keyboard.modifiers`, which comes after the key event.
   At Shift's release the state still holds Shift, so the key reads at level 2,
   which is Caps_Lock.
   - Measured with this machine's libxkbcommon (script below), Brian's
     options give: LShift press `Shift_L`, Tab while held `ISO_Left_Tab`,
     LShift release **`Caps_Lock`**, and the same for RShift.
   - With no options, the release is `Shift_L`.
3. **Slint drops the release.** In i-slint-common 1.18.1 `key_codes.rs:44`,
   CapsLock has no winit mapping (its winit column is empty). In
   i-slint-backend-winit 1.18.1, `to_slint_key` therefore falls back to the
   event's text, which a release does not carry, and gets `""`. The event is
   then dropped at `winitwindowadapter.rs:1395` ("Failed to translate the key
   event").
4. **Nothing else clears Shift.** Slint builds its modifier state only from
   Shift and ShiftR key events (i-slint-core 1.18.1 `input.rs:415-436`
   `state_update`, called at `window.rs:1268`). The backend never reads
   winit's `ModifiersChanged`: grep finds 0 hits in i-slint-backend-winit
   1.18.1. The state is cleared only when the window loses focus
   (`window.rs:1696-1698`).
5. **The symptoms.**
   - With `modifiers.shift` true, every Tab takes the Backtab branch
     (`window.rs:1350-1369`).
   - Clicks extend selections (`text.rs:921`) and the wheel scrolls sideways
     (`flickable.rs:689`).
   - Pressing and releasing Shift again does not help: the press sets Shift
     and the release is dropped again. This matches Brian's "same behavior".

**Scope.**
- This is not a Mint-page bug. It affects every Refugium window, and any
  Slint 1.18.1 winit app, on Omarchy's default keymap under Wayland.
- With Shift stuck, Shift+arrows extend the selection in editable fields
  (`text.rs:1412`), so typed text can replace a selection the holder did not
  make. The field guard still checks what results.
- Omarchy adds `grp:alts_toggle` for non-Latin layouts (`input.lua:44-47`).
  Under that option the Alt releases read `ISO_Prev_Group` and
  `ISO_Next_Group` (measured with the same script), so Alt sticks too. Slint
  then treats every Tab as Alt+Tab and Tab moves nothing (`window.rs:1351`).
  Ctrl and Super are unaffected.
- **Upstream.** Slint v1.18.1 is the latest release (gh API). Slint master
  still has an empty winit column for CapsLock and no `ModifiersChanged`
  handling. The nearest upstream issue is slint-ui/slint #6263 ("Keyboard
  modifiers are stuck…", closed), which covers a different trigger: a window
  closed while a key was held.

## 3. Reproduction

**Reproduced: yes, headless, with the exact event stream Slint receives on
Brian's keymap.** It was not reproduced in a live Wayland window (see below).

| Run | Result |
|---|---|
| xkbcommon check of the release names (`xkb_release.py`, below) | Brian's options: Shift release named `Caps_Lock`. No options: `Shift_L`. |
| `w38_minted_tab_order_forward_and_mirrors_backtab` | PASS: the order is forward, and Backtab is its mirror. |
| `w38_event_stream_release_delivered_tab_forward` (control: Shift's release arrives) | PASS: Tab goes forward after Shift+Tab, and the wheel scrolls down. |
| `w38_event_stream_shift_release_dropped_tab_forward` (**RED**, `#[ignore]`: Shift's release dropped, as on Brian's keymap) | **FAIL** (output below) |
| Real winit window under Xvfb, real XTEST keys (`w38_xvfb.rs`), default keymap | PASS: X11 delivers `Named(Shift) Left Released`, and Tab goes forward. |
| Same, with Omarchy's keymap loaded | Not possible: Xvfb's xkbcomp rejects `<LFSH>` in two modifier maps ("Using Lock, ignoring Shift") and keeps `Shift_L` alone, so X11 cannot carry the keymap. W-38's path is Wayland anyway. |

RED output on `5699e02`. The command is
`cargo nextest run --locked -p mr-gui --test round_screens --run-ignored all --no-capture -E 'test(/w38_/)'`:

```
W-38 after Shift+Tab (release dropped): Text "Set c28a084c0fcb06a1, minted at block 324,700." at (312, 309)
W-38 two Tabs after: [
    "Tab \"Step 5, Plate plan, reached\" at (20.5, 298)",
    "Tab \"Step 4, Check and mint, current step, done\" at (20.5, 250)",
]
W-38 a Tab after pressing Shift again: [
    "Tab \"Step 3, Seeds and keys, reached, done\" at (20.5, 202)",
]
W-38 one wheel notch down moved the page by 0 px
assertion `left == right` failed: the first Tab after Shift+Tab goes forward
  left: "Tab \"Step 5, Plate plan, reached\" at (20.5, 298)"
 right: "Text \"c28a084c0fcb06a1\" at (312, 372)"
        FAIL [   0.111s] mr-gui::round_screens w38_event_stream_shift_release_dropped_tab_forward
```

Without `--run-ignored`, the default run is green: 2 passed, and the RED row
is skipped. The X11 harness runs as
`nix develop .#xvfb -c scripts/w38-xvfb-diag.sh <xdotool>`; it passed when
re-run from the committed script. Clippy with `-D warnings` is clean on the
`round_screens` and `w38_xvfb` targets.

The xkbcommon check is a Python ctypes script against `libxkbcommon.so.0`. It
names Shift's press, Tab while Shift is held, and Shift's release the way
winit's Wayland path does. In order: get the keysym from the client state;
feed `xkb_state_serialize_mods(DEPRESSED)` of a "compositor" state into
`xkb_state_update_mask` to stand in for `wl_keyboard.modifiers`; then get the
release's keysym. The script is at `/tmp/claude-1000/-scratch-code-shibboleth-mnemonic-refugium/a9a524fe-2ab6-4291-afa5-94ef78935ddc/scratchpad/xkb_release.py`
(run with `python3 -I xkb_release.py "compose:caps,shift:both_capslock_cancel"`).

**Display safety.**
- Every Xvfb ran on a scanned free display (:40 and up; :437, :279, :210,
  :283, :172, :438 were used), with `-nolisten tcp`.
- One early `setxkbmap -print` call ran without `-display` and inherited
  `DISPLAY=:0`. It failed at once ("Cannot open display ":0""), so nothing
  connected and nothing changed. The runner now unsets `DISPLAY` and
  `WAYLAND_DISPLAY` first.
- No Copy button was pressed, and the clipboard was never touched.
- No live Wayland window was opened: a nested compositor would have used the
  desktop.

## 4. Fix options

1. **Recommended: resync Slint's modifiers from winit's `ModifiersChanged` in
   the UI child.**
   - **What.** Add an `on_winit_window_event` filter in `crates/mr-gui/src/child.rs`.
     On `WindowEvent::ModifiersChanged(m)`, for each of Shift, Control, Alt
     and Super that `m.state()` reports up, send
     `slint::platform::WindowEvent::KeyReleased` for both sides (`Key::Shift`
     and `Key::ShiftR`, `Key::Control` and `Key::ControlR`, `Key::Alt` only,
     since Slint has no right-Alt code apart from AltGr, `Key::Meta` and
     `Key::MetaR`). Then return `Propagate`.
   - **Why it fixes W-38.** On Wayland, `wl_keyboard.modifiers(0)` arrives
     right after the dropped release, so Slint clears Shift at the same
     moment the platform does. It also covers the `grp:alts_toggle` Alt case
     and any other lost release (IME grabs, a remote-input device: this
     machine runs Sunshine and fcitx5).
   - **Harmless when Slint already agrees.** A release Slint already counts
     as up only sets false again. It goes to the focused item as a key
     release, and none of our FocusScopes handles key releases.
   - **Cost.** It uses the `unstable-winit-030` API we already enable.
     `on_winit_window_event` holds ONE filter per window, so this filter must
     chain the first-frame filter that `arm_first_frame_signal` installs on
     the software renderer (child.rs:66 note, :87).
   - **Testability.** Put the decision in a pure function, e.g. "the Slint
     keys to release for this `ModifiersState`", and apply it through a small
     `pub fn` that dispatches those releases to a `slint::Window`. The RED row
     becomes GREEN by calling that `pub fn` with `ModifiersState::empty()`
     where Wayland would deliver `ModifiersChanged`, right after the dropped
     release. The testing backend cannot carry winit events, so the row must
     gain that one call; the plan should state this, and pin the function's
     name.
2. **Patch i-slint-backend-winit 1.18.1** (a `[patch.crates-io]` copy, as
   with `accesskit_atspi_common`).
   - **What.** Either map a released `physical_key` of
     `ShiftLeft`/`ShiftRight` (and the other modifiers) to that modifier's
     Slint code whatever the logical key, or handle `ModifiersChanged` in
     `winitwindowadapter.rs`.
   - **For.** It fixes the root, and it can go upstream as is.
   - **Against.** We would carry a patched copy of a crate's internals
     (vendor-freshness, deny, G-1's audit), and the GREEN test still needs a
     winit-level seam or a Wayland window.
3. **Report it upstream** (slint-ui/slint): Caps_Lock has no winit mapping,
   and `ModifiersChanged` is not used to resync. Do this whichever option is
   taken, but it is not a fix on its own: no release has it.

Not options: asking holders to drop Omarchy's keymap option, or documenting
the workaround (below) as the fix.

## 5. Live test with Brian (confirms the cause; no fix needed to run it)

1. Run `hyprctl getoption input:kb_options`. Expect
   `compose:caps,shift:both_capslock_cancel`.
2. In Refugium, on any page with a few stops, press Tab twice, then Shift+Tab
   once, then Tab. Expect Tab to go backward (the bug).
3. Move focus to another window and back: press Super+Tab twice, or click
   another window and then Refugium. Press Tab. **Expect forward again.**
   Slint clears its modifiers when the window loses focus
   (`window.rs:1696-1698`). This is also the workaround until the fix ships.
4. Discriminator (optional; it changes the desktop's keymap until reload):
   - Run `hyprctl keyword input:kb_options compose:caps`, then repeat step 2.
     **Expect Tab to stay forward.**
   - Restore with `hyprctl reload`, or with
     `hyprctl keyword input:kb_options compose:caps,shift:both_capslock_cancel`.

If step 3 does not restore forward Tab, or step 4 does not remove the
symptom, this diagnosis is wrong. Capture `WAYLAND_DEBUG=1` stderr from a
fresh `refugium` run around one Shift+Tab, and look at the `wl_keyboard.key`
and `wl_keyboard.modifiers` lines. Use signet seeds only; the log records key
codes.

## 6. Side finding

`cargo clippy --locked -p mr-gui --test restore_behaviour -- -D warnings`
fails on a clean `5699e02` ("unneeded late initialization",
`crates/mr-gui/tests/restore_behaviour.rs:396`), with this machine's
toolchain (Arch's rustc 1.98.1 and clippy 0.1.98, not the pinned 1.92.0; no
rustup here). CI, on 1.92.0 through the flake, is green on `5699e02`. This
lint will fire when the pin moves. All builds in this report used 1.98.1.
