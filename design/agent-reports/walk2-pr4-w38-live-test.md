# Walk-2 PR 4: W-38 live A/B test on Brian's desktop

**Verdict: inconclusive.** Neither run sent a key. Hyprland would not move
keyboard focus to the mr-gui window, so the safety rule (send a key only
while mr-gui is the active window) stopped both runs before the first key.
The W-38 diagnosis is neither confirmed nor refuted by this test.

Brief: `refugium-coordinator/coordinator/briefs/walk2-pr4-w38-live-test.md`.
Scratch files: `/tmp/claude-1000/-scratch-code-shibboleth-mnemonic-refugium/a9a524fe-2ab6-4291-afa5-94ef78935ddc/scratchpad/w38/`
(`kbd.py` uinput keyboard, `nudge.py` uinput pointer, `run.sh` driver, `run.log`).
No screenshots were taken: the script takes each one only after the same
focus check, and that check failed first.

## Method as run

1. `kbd.py` is a stdlib Python uinput keyboard (fcntl/struct: EV_KEY with
   LeftShift, Tab, A and Backspace only, UI_DEV_SETUP, UI_DEV_CREATE, destroy
   in a `finally`). Before every key event and every screenshot it checks that
   `hyprctl activewindow -j` has mr-gui's pid. If not, it dispatches a focus
   and checks again, and it aborts if the check still fails.
2. `run.sh` turns DPMS on, launches `mr-gui` (`LD_LIBRARY_PATH=/usr/lib`),
   finds its window, focuses it and runs Run A: Shift+Tab, then Tab x3, with a
   screenshot after each step. The observable was meant to be the focus ring
   on the Start page's three buttons. An EXIT trap restores kb_options,
   closes mr-gui and turns DPMS off. Run B repeats this with
   `kb_options=compose:caps`.

## Desktop facts found (they differ from the brief)

- **Hyprland 0.56.2 uses a Lua config.** `hyprctl dispatch focuswindow …`,
  `dispatch dpms on` and `hyprctl keyword input:kb_options …` all fail
  ("keyword can't work with non-legacy parsers"). The forms that work are
  `hyprctl dispatch 'hl.dsp.focus({ window = "address:0x…" })'`,
  `hyprctl dispatch 'hl.dsp.dpms({ action = "enable" })'` and
  `hyprctl eval 'hl.config({input={kb_options="…"}})'`.
- **mr-gui's window belongs to a child process.** The pid that owns the window is
  `mr-gui --internal-ui-child femtovg`, not the launched pid. The window's
  class is empty and its title is `Refugium`. It opened on workspace 2
  (HDMI-A-2).
- The active window was Brian's Ghostty `nano ./refugium-test` on DP-1
  (workspace 5). The focus check correctly refused to type into it.

## Run A (kb_options `compose:caps,shift:both_capslock_cancel`)

Aborted before any key. `run.log`: `ABORT: active window pid 7143 class
com.mitchellh.ghostty != <mr-gui pid>`. The first two tries failed on the
legacy dispatch syntax and on the child pid. The third used the right syntax
and pid and failed on focus (below).

## Run B (kb_options `compose:caps`)

Not run: Run A did not complete, and kb_options was never changed.

## The focus blocker

Every way of moving focus failed. Each was checked with `hyprctl activewindow -j`:

| Attempt | Result |
|---|---|
| `hl.dsp.focus({ window = "pid:N" })`, `"address:0x…"`, `"title:^Refugium$"`, and an `HL.Window` object | `ok` (`hl.dispatch` returns `ok=true`), focus unchanged |
| Focusing a different window (Ghostty on workspace 2) | unchanged |
| `hl.dsp.focus({ direction = "l" })`, `hl.dsp.focus({ monitor = "HDMI-A-2" })` | unchanged; the monitor became focused, but the active window stayed on DP-1 |
| `hl.dsp.cursor.move` over mr-gui (`follow_mouse = 1`) | unchanged |
| Real uinput pointer motion over mr-gui (`nudge.py`: relative motion only, no buttons, checked inside the window rect; the cursor moved 1149 to 1162) | unchanged |
| `misc:layers_hog_keyboard_focus` set to false for one try, then back to true | unchanged |

Not the cause: hyprlock (none running), a submap (`default`), a
`stay_focused` rule (only DaVinci has one). The layers are the bar,
notifications, background and `cairo-dock` (keyboard interactivity 2, on
demand). The Hyprland log shows nothing for these dispatches, even with
`debug:disable_logs` false for one try (set back to true). The cause is not
found.
Suspects: cairo-dock's on-demand keyboard surface, or Sunshine (pid 5038,
whose `mouse-passthrough` devices are present).

Two departures from the brief, both reverted and confirmed above: a
1-pixel-scale uinput pointer motion (no clicks) over mr-gui, and the two
one-try option toggles.

## To unblock

Brian (or a session at the desk) clicks the mr-gui window once, or finds what
pins focus (try closing cairo-dock). Then rerun `run.sh` as it is. Its
dispatch syntax and child-pid lookup are now fixed. Lowest-cost alternative:
Brian runs the A/B by hand. Shift+Tab then Tab on the Start page should move
backward under the current options and forward with `compose:caps`.

## Restore check (final output)

```
mr-gui closed
str: compose:caps,shift:both_capslock_cancel
set: true
misc:layers_hog_keyboard_focus bool: true
debug:disable_logs bool: true
DP-1 dpms False
HDMI-A-2 dpms False
no w38 uinput devices left
```
