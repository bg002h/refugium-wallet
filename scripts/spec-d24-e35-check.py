#!/usr/bin/env python3
"""UI spec erratum D24-E35 check (warnings above the "Show details" fold): runs `mr`
(built at mnemonic-refugium 922027fe, on PATH) with the example's records and the
2of3-heir test records, then checks the erratum against what mr prints and what the
tree holds:

  - mr: the path call and a refused Mint at a tip of height 100 print exactly the two
    tip warnings the spec quotes (its quoted starts are their starts), none at 324,700;
    no path call or refusal run prints the set-end line (P-27's "unseen case"); a Mint
    at height 100 prints the tip warnings and one set-end line on stderr, and no stdout
    line begins `warning: ` (the step 5 claim);
  - the cite: mr-codec 922027fe `app/common.rs` L712-718 is `Report::warn` and
    L836-842 prints each warning on `Stream::Stderr` (when the cargo checkout exists);
  - the tree: `Icon` has `accessible-role: none`; `SelectableNotice`'s defaults are the
    amber notice at `body-min` in `Theme.body`; the tests and fakes the build impact
    names exist, and its new rows do not yet;
  - the spec: the erratum header lists D24-E1 to D24-E35 and gives D24-E31 to W-38; the erratum,
    its parts (a) to (c) and build impact items 1 to 8 (r1 fold); P-28 ratified in the header and
    §4.1.1, §4.1.1's test-chain parenthesis and item 8's comments and no-vendoring text (r2 fold); §4.1.1's "Warnings above the
    fold" with P-25 to P-27; each of the five places' sentence; part (b)'s bullet;
  - with `--followups <path>` (the follow-ups file; not named here, so
    ci/code-docs-check.sh keeps it a docs file): the build-impact entry's items 1 to 8
    owed-to-build, P-25 to P-27 owed-to-brian and P-28 ratified, M-7 closed by D24-E35 (b), and the
    whole-diff ungraded concern marked ruled. Without the flag those checks print
    "not run" and do not count as passes.

Not covered: layout, focus order and rendering (no code changes in this PR); the
English of the texts; that the build places the lines as the spec says (its rows do).
Exit 0 when every check passes, 1 otherwise.
"""
import glob
import os
import re
import subprocess
import sys

# Run from the repo root; SPEC= points the check at another copy (its RED test).
SPEC = os.environ.get("SPEC", "design/SPEC_ui_refugium_wallet.md")
FOLLOWUPS = sys.argv[sys.argv.index("--followups") + 1] if "--followups" in sys.argv else None
R0 = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ"
R1 = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn"
SS1 = "@1=[9a6a2580/270028h/1h/1h]tpubDCCa6we38HRkbQDvVVhC9dmXUnkV1W2NUrLw6otfULi1m1QmtPrrTDQbqUhLXc1DPBWZB8tzUJ6CeSCchtkvMNSnc2RrYBKrXCRmxVSTmkn"
SS2 = "@2=[8c7e2500/270028h/1h/2h]tpubDCMDpeEUw9snGqp9eGbtRkCX88y2TYPJRJsRusqSMPMpA2HBWqZSXL1QUJVi8C5ifeNPTid625WdoHXcUnsfY7P31t8SA7eUkRQydUaNdAG"
SS3 = "@3=[5d388376/270028h/1h/3h]tpubDCNt3mHoq5qgbtSseWrgu9NZQugzxD6ptgjnvxQBhuMuE9RwxYurwnNPVeSKgR7ua28eH1cm2XmcmFff9QCtsKKHwBGJBdzk5zenfY52vaK"
# The example's records swapped: each at the other seat's path (row 1's refusal).
SW0 = "@0=" + R1.split("=", 1)[1]
SW1 = "@1=" + R0.split("=", 1)[1]
OH = ["--template-preset", "owner-heir", "--role", "creator=creator:C",
      "--role", "heir1=heir:P", "--seat-map", "C,P"]
TWO = ["--template-preset", "2of3-heir", "--role", "creator=creator:B", "--role",
       "cosigner=cosigner:F", "--role", "heir1=heir:P", "--seat-map", "B,B,F,P",
       "--keys", R0, "--keys", SS1, "--keys", SS2, "--keys", SS3]
SET_END = re.compile(r"^warning: (slot [0-9]+ ends|slots [0-9, -]+ end) at epoch [0-9,]+ "
                     r"\(height [0-9,]+, ≈ after the year 9999\)$")
TIP1 = "warning: tip height 100 and time 1,790,985,704 disagree by 2,222 days with this release's anchor"
TIP2 = "warning: this release's anchor is 2,223 days old at this tip"

fails = 0


def check(ok, what):
    global fails
    print(("ok   " if ok else "FAIL ") + what)
    if not ok:
        fails += 1


def mr(height, *args):
    p = subprocess.run(["mr", "create", "--network", "signet", "--height", str(height),
                        "--time", "1790985704", "--no-other-cards-on-these-paths", *args],
                       capture_output=True, text=True)
    return p.returncode, p.stdout.splitlines(), p.stderr.splitlines()


def warnings(lines):
    return [l for l in lines if l.startswith("warning: ")]


ver = subprocess.run(["mr", "--version"], capture_output=True, text=True).stdout
check("922027fe" in ver, f"mr on PATH is built at 922027fe ({ver.strip()})")

# ---- mr ---------------------------------------------------------------------------
RUNS = {
    "path call, none": (["--preset", "none", *OH], "mr: create needs a key for every seat:"),
    "row 1 refusal, none": (["--preset", "none", *OH, "--keys", SW0, "--keys", SW1],
                            "mr: seat @0: record 1 is at m/270028'/1'/1', not at this seat's path"),
    "row 1 refusal, classic": (["--preset", "classic", *OH, "--keys", SW0, "--keys", SW1],
                               "mr: seat @0: record 1 is at m/270028'/1'/1', not at this seat's path"),
    "row 4 refusal, none": (["--preset", "none", *TWO], "mr: seats @0 and @1 hold one seed"),
    "row 4 refusal, classic": (["--preset", "classic", *TWO], "mr: seats @0 and @1 hold one seed"),
}
for name, (args, failure) in RUNS.items():
    for height in (100, 324700):
        code, out, err = mr(height, *args)
        w = warnings(out + err)
        check(code == 1 and any(l.startswith(failure) for l in err),
              f"{name} at {height}: code 1 with {failure[:40]!r}…")
        if height == 100:
            check(len(w) == 2 and w[0].startswith(TIP1) and w[1].startswith(TIP2),
                  f"{name} at 100: exactly the two tip warnings the spec quotes ({len(w)} lines)")
        else:
            check(w == [], f"{name} at 324,700: no warning line ({len(w)})")
        check(not any(SET_END.match(l) for l in w), f"{name} at {height}: no set-end line")

code, out, err = mr(100, "--preset", "none", *OH, "--keys", R0, "--keys", R1)
w = warnings(err)
check(code == 0 and len(w) == 3 and w[0].startswith(TIP1) and w[1].startswith(TIP2)
      and SET_END.match(w[2]) is not None,
      f"Minted at 100: the two tip warnings, then one set-end line, on stderr ({w!r:.80})")
check(warnings(out) == [], "Minted at 100: no stdout line begins `warning: ` (step 5 reads stdout)")

# ---- the cite -----------------------------------------------------------------------
src = sorted(glob.glob(os.path.expanduser(
    "~/.cargo/git/checkouts/mnemonic-refugium-*/922027f*/crates/mr-codec/src/app/common.rs")))
if src:
    lines = open(src[0]).read().split("\n")
    check("pub fn warn(&mut self" in "\n".join(lines[711:718])
          and "self.warnings.push(s)" in "\n".join(lines[711:718]),
          "cite: app/common.rs L712-718 is `Report::warn`")
    check("Stream::Stderr" in "\n".join(lines[835:842])
          and 'format!("warning: {w}")' in "\n".join(lines[835:842]),
          "cite: app/common.rs L836-842 prints each warning on `Stream::Stderr`")
    impl = max(i for i, l in enumerate(lines[:712]) if l.startswith("impl "))
    check(lines[impl].startswith("impl Report"), "cite: `warn` is in `impl Report`")
    printed = max(i for i, l in enumerate(lines[:836]) if "fn " in l)
    check("pub fn printed(" in lines[printed], "cite: L836-842 is in `Report::printed`")
else:
    print("not run: the cite (no mr-codec 922027fe cargo checkout)")

# ---- the tree -----------------------------------------------------------------------
widgets = open("crates/mr-gui/ui/widgets.slint").read()
icon = re.search(r"export component Icon inherits Path \{(.*?)\n\}", widgets, re.S)
check(icon is not None and "accessible-role: none;" in icon.group(1),
      "tree: `Icon` has `accessible-role: none`")
parts = open("crates/mr-gui/ui/round/parts.slint").read()
notice = re.search(r"export component SelectableNotice \{(.*?)\n    Icon", parts, re.S)
check(notice is not None and all(t in notice.group(1) for t in (
    "icon-color: Theme.amber;", "font-size: Theme.body-min;", "font-family: Theme.body;",
    "color: Theme.amber;", "font-weight: 400;")),
      "tree: `SelectableNotice`'s defaults are the amber notice at `body-min` in `Theme.body`")
screens = open("crates/mr-gui/tests/round_screens.rs").read()
view = open("crates/refugium-view/tests/create_round.rs").read()
for name, text in (("round_screens_selectable_blocks", screens),
                   ("round_blocks_keep_their_look", screens),
                   ("refused_remint", screens),
                   ("step3_path_line_panel", view),
                   ("create_step1_change_clears_shown", view)):
    check(re.search(rf"\bfn {name}\(", text) is not None, f"tree: test fn `{name}` exists")
check("fn expected_blocks(" in screens and "const LOOKS_S5B: &[Look]" in screens
      and '"create-warning",' in screens, "tree: `expected_blocks`, `LOOKS_S5B` and its `create-warning` row exist")
check(re.search(r"PathLine::Paths \{\n\s+line,\n\s+panel,\n\s+legend,\n\s+warnings,\n\s+\}", view) is not None,
      "tree: `step3_path_line_panel` names every field of `PathLine::Paths`")
check(re.search(r"    /// Code 2: the warning line `warning: a constructed usage warning`, then the failure line `mr: <message>`.\n    Usage\(&'static str\),", view)
      is not None, "tree: the test's `Fake::Usage` prints a `warning: ` line, then its failure line")
WRITTEN = ("create_step3_warnings_above_details", "create_refused_warnings_above_details",
           "create_tip_note_under_last_tip_warning", "create_step3_warnings_on_screen",
           "create_refused_warnings_on_screen", "create_remint_refused_warnings_on_screen",
           "create_step3_other_warnings_on_screen", "create_usage_warnings_on_screen")
for row in ("create_step3_warnings_above_details", "create_step3_warnings_on_screen",
            "create_refused_warnings_above_details", "create_refused_warnings_on_screen",
            "create_remint_refused_warnings_on_screen", "create_step3_other_warnings_on_screen",
            "create_usage_warnings_on_screen", "create_tip_note_under_last_tip_warning"):
    # Each row flips at the RED commit that writes it (plan "Spec checks the build flips").
    if row in WRITTEN:
        check(re.search(rf"\bfn {row}\(\)", screens + view) is not None, f"tree: new row `{row}` written")
    else:
        check(row not in screens and row not in view, f"tree: new row `{row}` not yet written")

# ---- the spec -----------------------------------------------------------------------
spec = open(SPEC).read()
flat = re.sub(r"\s+", " ", re.sub(r"\n> ?", "\n", spec))
for what, t in (
    ("header lists D24-E35", "D24-E1 to D24-E35 are its only changes"),
    ("header gives D24-E31 to W-38", "D24-E31, reserved for the last signet walk 2 fix PR, is that PR's: W-38"),
    ("the erratum", '**Warnings above the "Show details" fold: erratum D24-E35**'),
    ("part (a)", 'D24-E35 (a) (§4.1.1 "\\"Show details\\"" and "Warnings above the fold";'),
    ("part (a)'s five places", '(1) step 3, mr\'s path line'),
    ("part (b)", "D24-E35 (b) (§8.3 \"What step 4 shows from the `Outcome`\", codes 1 and 2): a change to step 1"),
    ("build impact", "**Build impact (D24-E35)**, one FOLLOWUPS line each (`d24-e35-build-impact`, status `owed-to-build`)"),
    ("§4.1.1 paragraph", "**Warnings above the fold** [D24-E35 (a)]"),
    ("§4.1.1 P-25 to P-27", "PROVISIONAL owed-to-brian, P-25 to P-27). On Create's step 3"),
    ("§4.1.1 set-end line (P-27)", "which shows only in the panel there too (P-27)"),
    ("§4.1.1 verbatim with the prefix (P-26)", "Each is mr's whole line, verbatim, its `warning: ` included"),
    ("§4.1.1 look (P-26)", "IBM Plex Sans 14 px, weight 400, `amber`, with the warning icon (14 px, `amber`) (P-26)"),
    ("Show details points to it", 'shown above the disclosure\'s button ("Warnings above the fold", below) [D24-E35 (a)]'),
    ("place 1", "Between the last seat block and that button stand the call's warning lines"),
    ("place 1's example", 'two lines beginning "' + TIP1 + '" and "' + TIP2 + '"'),
    ("place 2", "Its warning lines stand between its failure lines (or the usage text) and step 3's \"Show details\" button [D24-E35 (a)]"),
    ("place 3", "then the result's warning lines (§4.1.1 \"Warnings above the fold\") [D24-E35 (a)]"),
    ("place 4", "the usage text, then the result's warning lines [D24-E35 (a)], then \"Show details\" with the panel"),
    ("place 5", "code-1 reason line first, then its warning lines [D24-E35 (a)], then its own \"Show details\""),
    ("part (b)'s bullet", "clears a code 1 or code 2 result shown before Minted: its lead, failure lines (or usage text), reason line, warning lines and \"Show details\" go"),
):
    check(t in flat, f"spec text, {what}")
for n in range(1, 9):
    check(re.search(rf"\n> {n}\. D24-E35 \({'c' if n == 7 else 'a'}\)", spec) is not None,
          f"spec text, build impact item {n}")
check(re.search(r"\n> 9\. D24-E35", spec) is None, "spec text, build impact has no item 9")
# r1 fold: part (c), the note under a tip warning (P-28), Brian's text.
NOTE = ("In Refugium the tip comes from your Bitcoin Core node, not from `--height` or `--time`. "
        "If this warning is unexpected, let the node finish syncing and check that it is on the "
        "right network, then press Connect again.")
check(flat.count(NOTE) == 2, f"spec text, part (c)'s note in the erratum and §4.1.1 ({flat.count(NOTE)})")
for what, t in (
    ("part (c)", "D24-E35 (c) (§4.1.1 \"The note under a tip warning\"; §8.3 Minted item 5)"),
    ("§4.1.1 note paragraph", "**The note under a tip warning** [D24-E35 (c)]"),
    ("Minted item 5 points to it", "tip warning\" [D24-E35 (c)] (P-28)"),
    ("M-1", "the path call's warning lines are those of the call as made, at the tip its panel's `tip =` line names".capitalize()),
    ("N-1", "the letter table's disclosure (`LetterTableDisclosure`) holds Refugium's fixed `letter_table()` (no call)"),
    ("N-2", "already shows its lines but the set-end line (item 5; P-15, P-27)"),
    ("M-2", "mr-gui's fixtures are at 324,700; refugium-view's `connected(100)` path calls print the two tip warnings, and no existing assertion reads them"),
):
    check(t in flat, f"spec text, r1 fold {what}")
# Ruling (Brian 2026-10-25, "One note under last tip warning in each block"): one note per
# place, directly under the last tip warning line there; no two-note reading survives.
for what, t in (
    ("part (c) cites the ruling", 'one note per place, Brian 2026-10-25: "One note under last tip warning in each block"'),
    ("part (c) once, under the last", "Refugium shows one fixed note, once, directly under the last tip warning line at that place:"),
    ("§4.1.1 once, under the last", "Refugium shows this fixed note once, directly under the last tip warning line at that place:"),
    ("§4.1.1 two lines, one note", "with two tip warning lines, the note stands directly under the second and none under the first"),
    ("Minted item 5 under the last", "Directly under the last tip warning line, once, stands §4.1.1's note"),
    ("item 7's row", "7. D24-E35 (c): row `create_tip_note_under_last_tip_warning`"),
    ("item 7 one note", "one note stands directly under the second of them and none under the first (one note at each place)"),
    ("item 7 mr-gui rows", "check that one note stands directly under the last tip warning block"),
):
    check(t in flat, f"spec text, one-note ruling: {what}")
for t in ("create_tip_note_under_each_tip_warning", "two tip warning lines have two notes",
          "directly under each tip warning", "directly under each of mr's tip warning",
          "Directly under each tip warning", "One note stands under each tip warning",
          "(two notes)", "under each of them"):
    check(t not in flat, f"spec text, one-note ruling: no two-note text '{t}'")
# r2 fold (N-1): P-28 ratified in the spec, M-1's parenthesis, item 8's text (M-1).
for what, t in (
    ("header P-28 ratified", "`walk2-fix-provisional`, items P-25 to P-27; P-28 is ratified)"),
    ("§4.1.1 note ratified", '**The note under a tip warning** [D24-E35 (c)] (Brian 2026-10-25; ratified 2026-10-25, Brian: "One note under last tip warning in each block", P-28)'),
    ("§4.1.1 M-1 parenthesis", "`warning: ` lines of mr's tip check (not mr's test-chain line, which names no flag): a warning line"),
    ("item 8 the two comments", "and the two comments in `Cargo.toml` (L44 and L47) that name 922027fe, runs `cargo update -p mr-codec` (in `Cargo.lock` only mr-codec's `source` line changes)"),
    ("item 8 no vendoring", "refugium-wallet has no `vendor/`; nothing is vendored (Brian 2026-10-25)."),
):
    check(t in flat, f"spec text, r2 fold {what}")
check("the comments that name 922027fe to that commit" not in flat,
      "spec text, r2 fold: item 8 does not retarget every comment naming 922027fe")
check(re.search(r"per block, more than 180(?! days)", flat) is None,
      "spec text: no quote of mr's tip warning ends \"more than 180\" without its unit")

# ---- the follow-ups -----------------------------------------------------------------
if FOLLOWUPS is None:
    print("not run: follow-up entries (pass --followups <path>)")
    sys.exit(1 if fails else 0)
fu = open(FOLLOWUPS).read()
bi = re.search(r"## d24-e35-build-impact\n(.*?)\n## ", fu, re.S)
# Flipped at the build's S5 (plan "Spec checks the build flips").
check(bi is not None and re.search(r"- Status: closed \(each item below by its GREEN commit, build PR #\d+\)",
                                   bi.group(1)) is not None,
      "FOLLOWUPS d24-e35-build-impact exists, closed by the build")


def green_sha(sha):
    """Whether `sha` is an ancestor of HEAD whose subject begins "GREEN("."""
    anc = subprocess.run(["git", "merge-base", "--is-ancestor", sha, "HEAD"], capture_output=True)
    subj = subprocess.run(["git", "log", "-1", "--format=%s", sha], capture_output=True, text=True)
    return anc.returncode == 0 and subj.stdout.startswith("GREEN(")


for n in range(1, 9):
    m = bi and re.search(rf"\n- {n} \[D24-E35 \({'c' if n == 7 else 'a'}\)[^\]]*\] \((closed \(([0-9a-f]{{7,40}})\))[,)]",
                         bi.group(1))
    check(bool(m) and green_sha(m.group(2)), f"FOLLOWUPS d24-e35-build-impact item {n} closed by a GREEN commit")
pv = re.search(r"## walk2-fix-provisional\n(.*?)\n## ", fu, re.S)
for p in ("P-25", "P-26", "P-27"):
    check(pv is not None and f"\n- {p} [D24-E35 (a)] (owed-to-brian): " in pv.group(1),
          f"FOLLOWUPS walk2-fix-provisional {p} owed-to-brian")
# Brian 2026-10-25 ruled P-28's placement and its text is his: ratified (P-1/P-3's form).
check(pv is not None and '\n- P-28 [D24-E35 (c)] (ratified 2026-10-25, Brian: "One note under last tip warning in each block"): '
      in pv.group(1), "FOLLOWUPS walk2-fix-provisional P-28 ratified")
check(pv is not None and "except P-1 and P-3: ratified 2026-10-22, and P-28: ratified 2026-10-25)" in pv.group(1),
      "FOLLOWUPS walk2-fix-provisional status line names P-28 ratified")
check(bi is not None and "directly under the last tip warning line there (Brian 2026-10-25), nowhere else; row `create_tip_note_under_last_tip_warning`" in bi.group(1),
      "FOLLOWUPS d24-e35-build-impact item 7: one note, under the last tip warning")
check(pv is not None and "once, directly under the last tip warning line there (Brian 2026-10-25" in pv.group(1)
      and "under each of mr's tip warning" not in pv.group(1),
      "FOLLOWUPS walk2-fix-provisional P-28: one note, under the last tip warning")
check("- M-7 (closed (D24-E35 (b)" in fu, "FOLLOWUPS walk2-pr3-build-deferred-minors M-7 closed by D24-E35 (b)")
check("- Design concern (ungraded, for Brian; ruled 2026-10-25, written as UI erratum D24-E35 (a)" in fu,
      "FOLLOWUPS whole-diff-walk2-pr3-deferred-minors ungraded concern marked ruled")

sys.exit(1 if fails else 0)
