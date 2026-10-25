#!/usr/bin/env python3
"""UI spec erratum D24-E31 check (walk-2 PR 4, W-38 stuck Shift): checks the erratum's
facts against the sources it cites, the tree, the diagnosis commit it builds on, and a
model of its test rows:

  - cites: each Slint 1.18.1 and winit 0.30.13 line the spec and the framework addendum
    cite holds what they say (in the cargo registry checkout; "not run" without it), and
    i-slint-backend-winit 1.18.1 never names `ModifiersChanged`;
  - the tree: today's one winit filter is installed only when the rendering notifier is
    unsupported (in `child.rs`), both windows go through `arm_first_frame_signal`, no
    `.slint` file under `crates/mr-gui/ui` handles key releases or imports std-widgets,
    and the module and rows the build impact adds do not exist yet;
  - the diagnosis commit 3f9f9a6: the rows, helpers, harness and runner the build impact
    takes exist there, the RED row is `#[ignore]`d, and (when the log exists) the X11 log
    shows SHIFT then empty around a real Shift+Tab at lines 42-46;
  - item 1's table: every `(state, apple)` case the spec lists equals a reference
    `releases_for` built from the spec's rule, and each named wrong implementation
    (releases whatever the state, left keys only, no macOS swap, AltGr added) fails a case;
  - items 3 to 5: the rows' event streams, run on a model of Slint's modifier state
    (`window.rs` L1351-1369: a held Ctrl, Alt or Meta stops Tab; a held Shift sends it
    backward), reach the stops the spec gives with the right `resync`, and each wrong
    `resync` the spec names fails the row it names;
  - the spec: the erratum list's status line, the erratum, build impact items 1 to 6 with
    item 6's focused-stop assertions (combined r1 M-2; Brian's Tab form, OP-1 (B)),
    every row name, §5.5's "Modifier keys", and the framework addendum's D24-E31 marks;
  - with `--followups <path>` (the follow-ups file; not named here, so
    ci/code-docs-check.sh keeps it a docs file): `walk2-pr4-build-impact` with items 1 to
    6 owed-to-build and the ownerless `slint-modifier-release-upstream` entry, filed. Without the
    flag those checks print "not run" and do not count as passes.

Not covered: that the build's filter is installed for femtovg (only a real window shows
it: item 6's rows); Wayland itself (no compositor here); macOS (the swap is checked as a
table only); the English of the texts.
Exit 0 when every check passes, 1 otherwise.
"""
import glob
import os
import re
import subprocess
import sys

# Run from the repo root; SPEC= and FRAMEWORK= point the check at other copies (its RED test).
SPEC = os.environ.get("SPEC", "design/SPEC_ui_refugium_wallet.md")
FRAMEWORK = os.environ.get("FRAMEWORK", "design/SPEC_framework_slint.md")
FOLLOWUPS = sys.argv[sys.argv.index("--followups") + 1] if "--followups" in sys.argv else None
DIAG = "3f9f9a6"
X11_LOG = os.path.join(os.path.dirname(os.path.abspath(".")), "rw-d23-8-logs/w38-diag/w38-run/x11.log")

fails = 0


def check(ok, what):
    global fails
    print(("ok   " if ok else "FAIL ") + what)
    if not ok:
        fails += 1


def not_run(what):
    print("not run " + what)


def flat(text):
    """The spec's text with its blockquote wrapping folded into single spaces."""
    return re.sub(r"\s*\n>?\s*", " ", text)


# ---- cites ----
reg = sorted(glob.glob(os.path.expanduser("~/.cargo/registry/src/*/")))
roots = {}
for r in reg:
    for c in ["i-slint-core-1.18.1", "i-slint-common-1.18.1", "i-slint-backend-winit-1.18.1",
              "winit-0.30.13"]:
        if os.path.isdir(r + c):
            roots[c] = r + c
CITES = [
    ("i-slint-common-1.18.1", "key_codes.rs", 44, 44, [r"# CapsLock\s+# =>\s+# Qt_Key_Key_CapsLock\s+#\s+# Caps_Lock"]),
    ("i-slint-common-1.18.1", "key_codes.rs", 42, 42, [r"# Alt\s+# =>\s+# Qt_Key_Key_Alt\s+# Alt\s+# Alt_L"]),
    ("i-slint-backend-winit-1.18.1", "winitwindowadapter.rs", 1395, 1395, [r"Failed to translate the key event"]),
    ("i-slint-backend-winit-1.18.1", "winitwindowadapter.rs", 1258, 1265,
     [r"window_event_filter\.take\(\)", r"PreventDefault => return Ok\(\(\)\)", r"Propagate => \(\)"]),
    ("i-slint-backend-winit-1.18.1", "winitwindowadapter.rs", 1326, 1341,
     [r"swap_cmd_ctrl = i_slint_core::is_apple_platform\(\)",
      r"NamedKey::Control\) => \{\s*winit::keyboard::Key::Named\(winit::keyboard::NamedKey::Super\)",
      r"NamedKey::Super\) => \{\s*winit::keyboard::Key::Named\(winit::keyboard::NamedKey::Control\)"]),
    ("i-slint-backend-winit-1.18.1", "lib.rs", 1213, 1226,
     [r"fn on_winit_window_event", r"\.window_event_filter\s*\.set\(Some\(Box::new"]),
    ("i-slint-core-1.18.1", "input.rs", 415, 428,
     [r"fn state_update", r"key_codes::Alt => self\.left_alt = pressed",
      r"key_codes::ShiftR => self\.right_shift = pressed", r"key_codes::MetaR => self\.right_meta = pressed"]),
    ("i-slint-core-1.18.1", "window.rs", 1268, 1268, [r"modifiers\.get\(\)\.state_update\("]),
    ("i-slint-core-1.18.1", "window.rs", 1697, 1697, [r"self\.context\(\)\.0\.modifiers\.take\(\)"]),
    ("i-slint-core-1.18.1", "window.rs", 1351, 1369,
     [r"let extra_mod = internal_key_event\.key_event\.modifiers\.control", r"\|\| internal_key_event\.key_event\.modifiers\.alt",
      r"self\.focus_next_item\(\)", r"modifiers\.shift\)", r"self\.focus_previous_item\(\)"]),
    ("winit-0.30.13", "src/event.rs", 222, 222, [r"ModifiersChanged\(Modifiers\)"]),
    ("winit-0.30.13", "src/event.rs", 724, 724, [r"impl From<ModifiersState> for Modifiers"]),
    ("winit-0.30.13", "src/platform_impl/linux/wayland/seat/keyboard/mod.rs", 249, 252,
     [r"WindowEvent::ModifiersChanged\(seat_state\.modifiers\.into\(\)\)"]),
]
if len(roots) < 4:
    not_run(f"cites (cargo registry sources found: {sorted(roots)})")
else:
    for crate, f, a, b, pats in CITES:
        lines = open(os.path.join(roots[crate], f)).read().split("\n")
        seg = "\n".join(lines[a - 1:b])
        check(all(re.search(p, seg) for p in pats), f"cite {crate} {f} L{a}-{b}")
    kb = open(os.path.join(roots["winit-0.30.13"], "src/keyboard.rs")).read()
    check(all(f"pub fn {m}(&self) -> bool" in kb for m in ["shift_key", "control_key", "alt_key", "super_key"]),
          "winit ModifiersState has shift_key, control_key, alt_key and super_key")
    kc = open(os.path.join(roots["i-slint-common-1.18.1"], "key_codes.rs")).read()
    names = set(re.findall(r"^'\\u\{[0-9a-f]+\}'\s+#\s+(\w+)", kc, re.M))
    check({"Shift", "ShiftR", "Control", "ControlR", "Alt", "AltGr", "Meta", "MetaR", "Backtab", "Tab"} <= names,
          "Slint's Key has Shift, ShiftR, Control, ControlR, Alt, AltGr, Meta, MetaR, Tab, Backtab")
    check("AltR" not in names, "Slint's Key has no right Alt (one Alt key)")
    hits = []
    for p in glob.glob(os.path.join(roots["i-slint-backend-winit-1.18.1"], "**/*.rs"), recursive=True):
        if "ModifiersChanged" in open(p).read():
            hits.append(p)
    check(not hits, f"i-slint-backend-winit 1.18.1 never names ModifiersChanged ({len(hits)} files)")

# ---- the tree ----
child = open("crates/mr-gui/src/child.rs").read()
check(child.count("on_winit_window_event(") == 1, "child.rs installs one winit filter today")
m = re.search(r"if notifier\.is_err\(\) \{\s*window\.on_winit_window_event\(", child)
# Flipped at the build's S4 GREEN (plan "Spec checks the build flips").
check(not m and "modifiers::resync(" in child,
      "child.rs's one filter is installed for every renderer and calls modifiers::resync")
check("arm_first_frame_signal(&app, true);" in child, "the UI child arms its window")
check("arm_first_frame_signal(&window, false);" in open("crates/mr-gui/src/message_child.rs").read(),
      "the message-only child arms its window")
slint_files = glob.glob("crates/mr-gui/ui/**/*.slint", recursive=True)
check(len(slint_files) > 10 and not [f for f in slint_files if "key-released" in open(f).read()],
      f"no .slint file under crates/mr-gui/ui handles key releases ({len(slint_files)} files)")
check(not [f for f in slint_files if "std-widgets" in open(f).read()], "no .slint file imports std-widgets")
# Flipped at the build's S4 RED (plan "Spec checks the build flips").
mods = open("crates/mr-gui/src/modifiers.rs").read() if os.path.exists("crates/mr-gui/src/modifiers.rs") else ""
check(all(f in mods for f in ("pub fn releases_for(", "pub fn resync(", "pub fn resync_record(")),
      "crates/mr-gui/src/modifiers.rs exists")
NEW_ROWS = ["modifiers_releases_for_each_state", "w38_event_stream_shift_r_release_dropped_tab_forward",
            "w38_event_stream_ctrl_release_dropped_tab_forward", "w38_event_stream_alt_release_dropped_tab_forward",
            "w38_event_stream_super_release_dropped_tab_forward", "w38_event_stream_held_modifier_kept",
            "w38_real_x11_filter_wired_femtovg", "w38_real_x11_filter_wired_software"]
TAKEN_ROWS = ["w38_minted_tab_order_forward_and_mirrors_backtab", "w38_event_stream_release_delivered_tab_forward",
              "w38_event_stream_shift_release_dropped_tab_forward", "w38_real_x11_shift_tab_on_minted"]
# Flipped at the build's S4 RED: each row is a `fn <row>(` under crates/.
missing = [row for row in NEW_ROWS + TAKEN_ROWS
           if subprocess.run(["git", "grep", "-q", "-F", f"fn {row}(", "--", "crates"]).returncode != 0]
check(not missing, f"every row the build impact adds or takes is in crates/ ({missing})")

# ---- the diagnosis commit ----
def show(path):
    p = subprocess.run(["git", "show", f"{DIAG}:{path}"], capture_output=True, text=True)
    return p.stdout if p.returncode == 0 else None


rs = show("crates/mr-gui/tests/round_screens.rs")
xv = show("crates/mr-gui/tests/w38_xvfb.rs")
sh = show("scripts/w38-xvfb-diag.sh")
if rs is None or xv is None or sh is None:
    check(False, f"{DIAG} holds round_screens.rs, w38_xvfb.rs and w38-xvfb-diag.sh")
else:
    for fn in ["w38_key", "w38_focus", "w38_tabs", "w38_shift_tab", "w38_minted_at_stop_8", "w38_details_y",
               "w38_wheel_down"]:
        check(re.search(rf"\nfn {fn}\(", rs) is not None, f"{DIAG} round_screens.rs has helper {fn}")
    for row in TAKEN_ROWS[:3]:
        check(re.search(rf"\nfn {row}\(\)", rs) is not None, f"{DIAG} round_screens.rs has row {row}")
    check(re.search(r'#\[ignore = "W-38 RED[^\n]*\n\s*fn w38_event_stream_shift_release_dropped_tab_forward', rs)
          is not None, f"{DIAG}: the RED row is #[ignore]d")
    check("fn w38_shift_tab(app: &AppWindow, release_arrives: bool) -> String" in rs,
          "w38_shift_tab takes release_arrives")
    m = re.search(r"let fwd = w38_tabs\(&app, (\d+)\);", rs)
    check(m is not None and m.group(1) == "8", "w38_minted_at_stop_8 Tabs 8 times (fwd[i] is stop i + 1)")
    check("fn w38_real_x11_shift_tab_on_minted()" in xv, f"{DIAG} w38_xvfb.rs has w38_real_x11_shift_tab_on_minted")
    check('"--onlyvisible",\n                "--name",\n                ".",\n                "windowfocus"' in xv,
          "the harness focuses with `search --sync --onlyvisible --name . windowfocus --sync %1`")
    check('vec!["key", "--delay", "80", "shift+Tab"]' in xv, "the harness sends `key --delay 80 shift+Tab`")
    check("std::thread::sleep(Duration::from_millis(800));" in xv, "the harness's driver waits 800 ms")
    check("xdotool=$1" in sh and "--run-ignored only" in sh and "--test-threads" not in sh,
          "w38-xvfb-diag.sh takes xdotool as $1 and runs the ignored rows in parallel today")
if os.path.exists(X11_LOG):
    log = open(X11_LOG).read().split("\n")
    seg = log[41:46]
    i = next((k for k, l in enumerate(seg) if "ModifiersChanged ModifiersState(SHIFT)" in l), None)
    j = next((k for k, l in enumerate(seg) if "ModifiersChanged ModifiersState(0x0)" in l), None)
    check(i is not None and j is not None and i < j and "Named(Shift) Left Released" in "\n".join(seg),
          "the X11 log's lines 42-46: SHIFT, Shift released, then empty")
else:
    not_run(f"the X11 log check ({X11_LOG} absent)")

# ---- item 1: the table ----
ORDER = ["Shift", "ShiftR", "Control", "ControlR", "Alt", "Meta", "MetaR"]


def releases_for(st, apple, wrong=None):
    up = lambda m: m not in st
    out = []
    ctrl_keys_mod, meta_keys_mod = ("U", "C") if apple and wrong != "no_swap" else ("C", "U")
    for k in ORDER:
        mod = {"Shift": "S", "ShiftR": "S", "Alt": "A", "Control": ctrl_keys_mod, "ControlR": ctrl_keys_mod,
               "Meta": meta_keys_mod, "MetaR": meta_keys_mod}[k]
        if wrong == "always" or up(mod):
            out.append(k)
    if wrong == "left_only":
        out = [k for k in out if not k.endswith("R")]
    if wrong == "altgr" and up("A"):
        out.insert(out.index("Alt") + 1, "AltGr")
    return out


spec = open(SPEC).read()
fspec = flat(spec)
cases = re.findall(r"`\(([SCAU| ]+|empty), (false|true)\)` gives ([^;]*?)(?:;|\. It fails)", fspec)
check(len(cases) == 10, f"item 1 lists ten cases ({len(cases)})")


def parse_state(t):
    return set() if t == "empty" else {x.strip() for x in t.split("|")}


def parse_keys(t):
    t = t.strip()
    if t.startswith("all seven"):
        return ORDER
    if t == "none":
        return []
    return [k.strip() for k in t.strip("`").replace("`", "").split(",")]


for st, ap, keys in cases:
    want = releases_for(parse_state(st), ap == "true")
    check(parse_keys(keys) == want, f"item 1: ({st}, {ap}) gives {want}")
for wrong in ["always", "left_only", "no_swap", "altgr"]:
    caught = [c for c in cases if releases_for(parse_state(c[0]), c[1] == "true", wrong) != parse_keys(c[2])]
    check(bool(caught), f"item 1 fails the wrong implementation '{wrong}' ({len(caught)} cases)")

# ---- items 3 to 5: the streams on a model of Slint ----
MOD = {"Shift": "S", "ShiftR": "S", "Control": "C", "ControlR": "C", "Alt": "A", "Meta": "U", "MetaR": "U"}


def resync_keys(st, impl):
    """(releases, presses) a resync does for platform state st."""
    if impl == "none":
        return [], []
    if impl == "right_only":
        return [k for k in releases_for(st, False) if k.endswith("R")], []
    if impl == "always":
        return list(ORDER), []
    if impl == "press_held":
        return releases_for(st, False), [k for k in ORDER if MOD[k] in st and not k.endswith("R")]
    rel = releases_for(st, False)
    if impl == "shift_when_other" and "S" in st and st != {"S"}:
        rel = ["Shift", "ShiftR"] + rel
    return rel, []


def run(stream, impl):
    """Run a stream from stop 8; return the list of (stop, expected, what) at each assertion."""
    held, stop, seen = set(), 8, []
    for op in stream:
        kind = op[0]
        if kind == "press":
            held.add(op[1])
        elif kind == "release":
            held.discard(op[1])
        elif kind == "drop":
            pass
        elif kind == "mods":
            rel, prs = resync_keys(set(op[1]), impl)
            held -= set(rel)
            held |= set(prs)
        elif kind in ("tab", "backtab"):
            extra = held & {"Control", "ControlR", "Alt", "Meta", "MetaR"}
            shift = held & {"Shift", "ShiftR"}
            if not extra:
                stop += -1 if (kind == "backtab" or shift) else 1
            seen.append((stop, op[1]))
        elif kind == "unshifted":
            seen.append((0 if held & {"Shift", "ShiftR"} else op[1], op[1]))
    return seen


E = ()
RED = [("press", "Shift"), ("mods", {"S"}), ("tab", 7), ("drop", "Shift"), ("mods", E), ("tab", 8), ("tab", 9),
       ("press", "Shift"), ("mods", {"S"}), ("drop", "Shift"), ("mods", E), ("unshifted", 1)]
CONTROL = [("press", "Shift"), ("mods", {"S"}), ("tab", 7), ("release", "Shift"), ("mods", E), ("tab", 8),
           ("unshifted", 1)]
SHIFT_R = [("press", "ShiftR"), ("mods", {"S"}), ("tab", 7), ("drop", "ShiftR"), ("mods", E), ("tab", 8)]


def one_side(key, m):
    return [("backtab", 7), ("press", key), ("mods", {m}), ("drop", key), ("mods", E), ("tab", 8)]


CTRL = one_side("Control", "C") + one_side("ControlR", "C")
ALT = one_side("Alt", "A")
SUPER = one_side("Meta", "U") + one_side("MetaR", "U")
HELD = [("backtab", 7), ("mods", {"S"}), ("tab", 8),
        ("press", "Shift"), ("mods", {"S"}), ("tab", 7),
        ("press", "Control"), ("mods", {"S", "C"}), ("tab", 7),
        ("release", "Control"), ("mods", {"S"}), ("tab", 6),
        ("mods", {"S"}), ("tab", 5),
        ("drop", "Shift"), ("mods", E), ("tab", 6)]
ROWS = {"w38_event_stream_shift_release_dropped_tab_forward": RED,
        "w38_event_stream_release_delivered_tab_forward": CONTROL,
        "w38_event_stream_shift_r_release_dropped_tab_forward": SHIFT_R,
        "w38_event_stream_ctrl_release_dropped_tab_forward": CTRL,
        "w38_event_stream_alt_release_dropped_tab_forward": ALT,
        "w38_event_stream_super_release_dropped_tab_forward": SUPER,
        "w38_event_stream_held_modifier_kept": HELD}


def passes(row, impl):
    return all(a == b for a, b in run(ROWS[row], impl))


def first_fail(row, impl):
    return next((i for i, (a, b) in enumerate(run(ROWS[row], impl)) if a != b), None)


for row in ROWS:
    check(passes(row, "right"), f"model: {row} passes with the spec's resync")
check(passes("w38_event_stream_release_delivered_tab_forward", "none"),
      "model: the control row passes without resync too (the release arrives)")
for row, impl in [("w38_event_stream_shift_release_dropped_tab_forward", "none"),
                  ("w38_event_stream_shift_release_dropped_tab_forward", "right_only"),
                  ("w38_event_stream_shift_r_release_dropped_tab_forward", "none"),
                  ("w38_event_stream_ctrl_release_dropped_tab_forward", "none"),
                  ("w38_event_stream_alt_release_dropped_tab_forward", "none"),
                  ("w38_event_stream_super_release_dropped_tab_forward", "none")]:
    check(not passes(row, impl), f"model: {row} fails a resync '{impl}'")
# Item 5: each wrong resync fails at the step the spec names. Assertions 0 and 1 are
# step (a)'s (its Backtab, its Tab), then one per step (b) to (f).
STEP = "aabcdef"
for impl, step in [("press_held", "a"), ("always", "b"), ("shift_when_other", "d")]:
    got = first_fail("w38_event_stream_held_modifier_kept", impl)
    check(got is not None and STEP[got] == step, f"model: the held-modifier row fails '{impl}' at its step ({step}) ({got})")
# Item 4: "without resync each fails at its first Tab after the dropped release".
for row, first in [("w38_event_stream_shift_r_release_dropped_tab_forward", 1),
                   ("w38_event_stream_ctrl_release_dropped_tab_forward", 1),
                   ("w38_event_stream_alt_release_dropped_tab_forward", 1),
                   ("w38_event_stream_super_release_dropped_tab_forward", 1)]:
    check(first_fail(row, "none") == first, f"model: {row} without resync fails at its first Tab after the drop")

# ---- the spec text ----
check("Draft 24 stays frozen; D24-E1 to D24-E35 are its only changes" in fspec,
      "the status line lists D24-E1 to D24-E35")
check("is not written yet" not in fspec, "no erratum is 'not written yet'")
check("**Signet walk 2, PR 4 (stuck Shift): erratum D24-E31**" in fspec, "the erratum's heading")
check(fspec.count("D24-E31 (W-38; §5.5 \"Modifier keys\"") == 1, "the erratum D24-E31 itself, once")
SPEC_STOPS = {}
bi = fspec.split("**Build impact (walk-2 PR 4)**", 1)
check(len(bi) == 2, "Build impact (walk-2 PR 4)")
if len(bi) == 2:
    body = bi[1].split("> The fold table is §15", 1)[0]
    nums = re.findall(r"(?:^|\s)(\d+)\. D24-E31:", body)
    check(nums == ["1", "2", "3", "4", "5", "6"], f"build impact items 1 to 6 ({nums})")
    for row in NEW_ROWS + TAKEN_ROWS[2:3]:
        check(f"`{row}`" in body, f"build impact names row {row}")
    # Items 4 and 5's stops, as the spec gives them (`fwd[i]` is stop i + 1), against the
    # model's streams below.
    item4 = body.split(" 4. D24-E31:", 1)[1].split(" 5. D24-E31:", 1)[0]
    item5 = body.split(" 5. D24-E31:", 1)[1].split(" 6. D24-E31:", 1)[0]
    # Item 6 (combined r1 M-2; Brian 2026-10-25, OP-1 (B)): the wired rows run Brian's Tab
    # form on Start (3 stops: the 4-key prefix), the focused stop asserted after every key.
    item6 = body.split(" 6. D24-E31:", 1)[1]
    for w in ["five keys, each `xdotool key --delay 80 <key>`: `Tab`, `Tab`, `Tab`, `shift+Tab`, `Tab`",
              "with 3f9f9a6's helper `focused(&app)`", "Brian 2026-10-25, OP-1 (B)",
              "The first Tab takes focus from no stop to stop 1 (\"Create a setup\")",
              "1. Tab -> stop 2 (\"Open a setup from its plates\") 2. Tab -> stop 3 (\"Connect to your node\") "
              "3. Shift+Tab -> stop 2 4. Tab -> stop 3",
              "a platform report that gives Shift up before Tab"]:
        check(w in item6, f"item 6's wired rows say: {w}")
    check("assert_eq!(s3, s1" not in item6 and "then four keys" not in item6,
          "item 6: the four-key form is gone (OP-1 (B))")
    check("--test-threads" not in item6 and "when neither is given it exits 1" in item6,
          "item 6: no --test-threads, and 'when neither is given it exits 1'")
    if xv is not None:
        check("\nfn focused(app: &AppWindow) -> String {" in xv, f"{DIAG} w38_xvfb.rs has helper focused(&app)")
    SPEC_STOPS = {}
    parts = re.split(r"`(w38_event_stream_\w+)`:", item4)
    for name, text in zip(parts[1::2], parts[2::2]):
        SPEC_STOPS[name] = [int(i) + 1 for i in re.findall(r"`fwd\[(\d+)\]`", text)]
    SPEC_STOPS["w38_event_stream_held_modifier_kept"] = [
        int(i) + 1 for i in re.findall(r"`fwd\[(\d+)\]`", item5.split("It fails", 1)[0])]
s55 = spec.split("### 5.5 Accessibility", 1)[1].split("\n## 6. Navigation", 1)[0]
check("**Modifier keys** [D24-E31]" in s55, "§5.5 holds \"Modifier keys\" [D24-E31]")
for w in ["- no report presses a key", "- no report releases a key it gives as held",
          "- Shift: both Shift keys;", "- Ctrl: both Ctrl keys;", "AltGr is not Alt",
          "- Super (the Windows key; Cmd on macOS): both Super keys."]:
    check(w in s55, f"§5.5 says: {w}")
fw = open(FRAMEWORK).read()
g1 = fw.split("- **G-1 Features:**", 1)[1].split("- **G-2", 1)[0]
check("[D24-E31]" in g1 and "on_winit_window_event" in g1, "framework G-1 names the resync's API [D24-E31]")
g4 = fw.split("- **G-4 Renderer fallback**", 1)[1].split("- **G-5", 1)[0]
check("one winit event filter" in g4 and "[D24-E31]" in g4, "framework G-4: the one filter carries the resync")
row = [l for l in fw.split("\n") if l.startswith("| §5.5 keyboard operation")]
check(len(row) == 1 and "**Modifier keys** (UI §5.5 [D24-E31])" in row[0] and "`Meta` and `MetaR` for Ctrl" in row[0],
      "framework §3 row \"§5.5 keyboard operation\": the mechanism and the macOS swap")

# Items 4 and 5's stops as the spec gives them, against the model's streams. (The Alt and
# Super rows say "as the Ctrl row" and give no stops of their own.)
for row in ["w38_event_stream_shift_r_release_dropped_tab_forward", "w38_event_stream_ctrl_release_dropped_tab_forward",
            "w38_event_stream_held_modifier_kept"]:
    want = [b for a, b in run(ROWS[row], "right")]
    check(SPEC_STOPS.get(row) == want, f"spec: {row}'s stops {SPEC_STOPS.get(row)} are the model's {want}")

# ---- FOLLOWUPS ----
if FOLLOWUPS:
    fu = open(FOLLOWUPS).read()
    e = fu.split("## walk2-pr4-build-impact\n", 1)
    check(len(e) == 2, "FOLLOWUPS walk2-pr4-build-impact")
    if len(e) == 2:
        ent = e[1].split("\n## ", 1)[0]
        # Flipped at the build's S5: each item closed by a GREEN commit, as the e35 items.
        items = re.findall(r"^- (\d+) \[D24-E31\] \((closed \(([0-9a-f]{7,40})\))\):", ent, re.M)

        def green_sha(sha):
            anc = subprocess.run(["git", "merge-base", "--is-ancestor", sha, "HEAD"], capture_output=True)
            subj = subprocess.run(["git", "log", "-1", "--format=%s", sha], capture_output=True, text=True)
            return anc.returncode == 0 and subj.stdout.startswith("GREEN(")

        check([i[0] for i in items] == ["1", "2", "3", "4", "5", "6"] and all(green_sha(i[2]) for i in items),
              f"its items 1 to 6 closed by GREEN commits ({[i[0] for i in items]})")
    u = fu.split("## slint-modifier-release-upstream\n", 1)
    # Filed 2026-10-25 (the D24-E35 + E31 plan commit): slint-ui/slint #14429.
    check(len(u) == 2 and "- Owning phase: ownerless" in u[1].split("\n## ", 1)[0]
          and "- Status: filed: https://github.com/slint-ui/slint/issues/14429 " in u[1].split("\n## ", 1)[0],
          "FOLLOWUPS slint-modifier-release-upstream, ownerless, filed as slint-ui/slint #14429")
else:
    not_run("FOLLOWUPS checks (no --followups)")

print(f"{'PASS' if fails == 0 else 'FAIL'}: {fails} failed")
sys.exit(1 if fails else 0)
