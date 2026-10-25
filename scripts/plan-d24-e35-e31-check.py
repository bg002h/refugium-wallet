#!/usr/bin/env python3
"""The D24-E35 + E31 plan's checker (design/PLAN_d24_e35_e31.md), standard library only. From
the repo root:

  plan-d24-e35-e31-check.py check --followups <file> [--plan P] [--tsv T]
  plan-d24-e35-e31-check.py filters [--plan P]        (step, crate, expression, rows in the tree)
  plan-d24-e35-e31-check.py measure --log <file> [--plan P]   (part "measure": the gate's run)

`check`'s parts:
  coverage    every sentence of the spec regions below has a map line (design/PLAN_d24_e35_e31-
              coverage.tsv) whose quote it holds; every quote occurs in its spec; every target
              is a RED row of the plan or an owner tag; every RED row is named by a map line;
  impact      FOLLOWUPS d24-e35-build-impact items 1 to 8 and walk2-pr4-build-impact items 1 to 6
              each have one closure row naming a step, and that step's GREEN commit closes it;
  required    REQUIRED LINES (a) to (c) verbatim, each cited by a RED row's Pins cell;
  provisional P-25 to P-28 each have a row whose steps exist; FOLLOWUPS' P-25 to P-27
              owed-to-brian and P-28 ratified;
  readings    each R-n and OP-n defined once and cited elsewhere; each OP has its options and its
              ruling (Brian 2026-10-25);
  existing    each grep of "Existing tests it contradicts" re-run on the tree: its hits per
              file equal the table's, and every file it hits has a row;
  flips       each "Printed today" text of "Spec checks the build flips" is in its script;
  rows        RED row names unique; each step's filter names exactly its rows, with its count;
  mutants     models of the warning-line filter, the tip note and the Tab sequences, run on
              the rows' values: the right model gives each row's Expected, each named mutant
              fails it;
  texts       TIP_NOTE is the spec's note; W1, W2, SS1, SS2 are what `mr` (922027fe, on PATH)
              prints, W1 with " days" (eddde265's tip.rs, read from the mnemonic-refugium repo
              beside this one); not run without them (a NOTE, not a pass);
  fonts       every new text's characters are in IBMPlexSans-400.ttf's cmap;
  maxwidth    `SelectableNotice` and create.slint's `Muted` hold no max-width and no FlexboxLayout;
  upstream    FOLLOWUPS slint-modifier-release-upstream filed with issue #14429.
Flags: --tip-note-text T (a red proof: check the font part on T).
Exit 0 when every check passes, 1 otherwise.
"""
import os
import re
import struct
import subprocess
import sys

UI = "design/SPEC_ui_refugium_wallet.md"
FW = "design/SPEC_framework_slint.md"
FONT = "crates/mr-gui/ui/fonts/IBMPlexSans-400.ttf"
E35 = "scripts/spec-d24-e35-check.py"
E31 = "scripts/spec-d24-e31-check.py"
MR_REV = "eddde265"

# (file, start anchor, end anchor, include the end anchor): the spec text this plan builds.
REGIONS = [
    (UI, '**Warnings above the "Show details" fold: erratum D24-E35**',
     "**Signet walk 2, PR 4 (stuck Shift): erratum D24-E31**", False),
    (UI, "**Signet walk 2, PR 4 (stuck Shift): erratum D24-E31**", "The fold table is §15", False),
    (UI, "A `warning: ` line of a panel inside a disclosure is also", "**Where mr names a flag.**", False),
    (UI, "**Modifier keys** [D24-E31]", "The SeedHammer has no screen reader", False),
    (UI, "Between the last seat block and that button stand the call's warning lines",
     "The heading \"Export each seat's key at this path\" is gone", False),
    (UI, "Its warning lines stand between its failure lines (or the usage text)",
     "While the node is not Synced", False),
    (UI, "Directly under the last tip warning line, once, stands", '6. "Keep a copy"', False),
    (UI, "then the result's warning lines (§4.1.1 \"Warnings above the fold\") [D24-E35 (a)]",
     "With a matching row, that reason line reads", False),
    (UI, "at a tip of height 100 and time 1,790,985,704 the same Mint also prints",
     "(The no-key refusal", False),
    (UI, "- Code 2: §4.1.1 (the usage text, then the result's warning lines",
     "- On a Minted card, a Mint pressed again", False),
    (UI, "lines and code-1 reason line first, then its warning lines [D24-E35 (a)]",
     "not in the card's place.", True),
    (FW, "and §3's keyboard row for its modifier resync", "The feature only exposes winit", False),
    (FW, "That filter is the window's one winit event filter", "**Residual, stated**", False),
    (FW, "**Modifier keys** (UI §5.5 [D24-E31])", "| Per screen (plan lane U's Done-when)", False),
    (FW, "Modifier keys: the D24-E31 rows", "with each renderer.", True),
]

TIP_PREFIXES = ("warning: tip height ", "warning: the tip's time is ", "warning: this release's anchor is ")
SET_END = re.compile(r"^warning: (slot [0-9]+ ends|slots [0-9, -]+ end) at epoch [0-9,]+ "
                     r"\(height [0-9,]+, ≈ after the year 9999\)$")

REQUIRED = {
    "(a)": "M-2: every wired real-window row names its screen and first asserts >= 3\n  focus stops.",
    "(b)": "A headless row ENUMERATES every screen from the app's own screen list (not\n  hand-listed), "
           "asserts >= 2 focus stops each, then runs the Tab sequence below, through the\n  product "
           "release-synthesis path; plus real-window Xvfb rows on Start and the Mint page, per\n  "
           "renderer (the femtovg real-window rows may need xdotool in CI; plan the CI change and say it\n  "
           "touches CI files).",
    "(c)": "Tab test form: assert the focused stop after EVERY key, written as a\n  numbered list, one key "
           "per line:\n  1. Tab -> stop 2\n  2. Tab -> stop 3\n  3. Shift+Tab -> stop 2\n  4. Tab -> stop 3\n  "
           "5. Tab -> stop 4\n\n  Screens with >= 4 stops run all five; 2-3 stops run the shorter prefix and the "
           "row says\n  which. One Shift+Tab only.",
}


def norm(s):
    return re.sub(r"\s+", " ", s).strip()


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def flat(path):
    """The file's text with blockquote marks dropped, whitespace-normalised."""
    return norm(re.sub(r"(?m)^> ?", "", read(path)))


class Out:
    def __init__(self):
        self.fails = 0
        self.passes = 0

    def ok(self, msg):
        self.passes += 1
        print(f"PASS {msg}")

    def bad(self, msg):
        self.fails += 1
        print(f"FAIL {msg}")

    def note(self, msg):
        print(f"NOTE {msg}")


# ---- the plan ------------------------------------------------------------------------------
ROW = re.compile(r"^\| `([a-z0-9_]+)` \|")


def steps(plan):
    """{step id: its text} for each "### Sn." section."""
    out = {}
    parts = re.split(r"(?m)^### (S\d+)\. ", plan)
    for i in range(1, len(parts), 2):
        out[parts[i]] = parts[i + 1].split("\n## ", 1)[0]
    return out


def red_rows(text):
    """[(name, cells)] of the rows of every "| Test |" table in text."""
    rows, on = [], False
    for line in text.split("\n"):
        if line.startswith("| Test |"):
            on = True
            continue
        if not line.startswith("|"):
            on = False
            continue
        m = ROW.match(line)
        if on and m:
            cells = [c.strip() for c in re.split(r"(?<!\\)\|", line.strip())[1:-1]]
            rows.append((m.group(1), cells))
    return rows


def filters(plan):
    """{step: (crate, expression, count)} from each step's nextest Filter line."""
    out = {}
    for s, text in steps(plan).items():
        m = re.search(r"Filter: `cargo nextest run --locked -p ([a-z-]+) -E '([^']+)'` \((\d+) rows\)", text)
        if m:
            out[s] = (m.group(1), m.group(2), int(m.group(3)))
    return out


def section(plan, heading):
    i = plan.find(heading)
    if i < 0:
        return ""
    j = plan.find("\n## ", i + len(heading))
    return plan[i: j if j > 0 else len(plan)]


def tree_fns():
    p = subprocess.run(["git", "grep", "-h", "-o", "-E", r"fn [a-z0-9_]+\(", "--", "crates"],
                       capture_output=True, text=True)
    return {l[3:-1] for l in p.stdout.split("\n") if l.startswith("fn ")}


# ---- coverage ------------------------------------------------------------------------------
SPLIT = re.compile(r"(?<=[.!?])\s+(?=[A-Z\"(`*\-0-9])|(?<=[.!?][\")])\s+(?=[A-Z\"(`*\-0-9])")
NOSPLIT = ("e.g.", "i.e.", "§4.1.1.", "(c.f.", "No.")


def sentences(text):
    out, buf = [], ""
    for part in SPLIT.split(text):
        buf = f"{buf} {part}".strip() if buf else part
        if any(buf.endswith(n) for n in NOSPLIT):
            continue
        out.append(buf)
        buf = ""
    if buf:
        out.append(buf)
    return [s for s in out if len(s) > 3]


def region_sentences(o):
    out = []
    texts = {UI: flat(UI), FW: flat(FW)}
    for path, a, b, inc in REGIONS:
        t = texts[path]
        i = t.find(norm(a))
        j = t.find(norm(b), i + 1) if i >= 0 else -1
        if i < 0 or j < 0:
            o.bad(f"coverage: region anchors not found in {path}: {a[:50]!r} .. {b[:40]!r}")
            continue
        part = t[i: j + (len(norm(b)) if inc else 0)]
        out.extend((path, s) for s in sentences(part))
    return out, texts


TAG = re.compile(r"^(R-\d+|OP-\d+|REQUIRED \([abc]\)|rationale|header|provisional|gate|"
                 r"not-this-plan: .+|existing:[a-z0-9_]+|S\d+ GREEN|S\d+ RED)$")


def check_coverage(o, plan, tsv):
    sents, texts = region_sentences(o)
    lines = []
    for n, line in enumerate(read(tsv).split("\n"), 1):
        if not line.strip() or line.startswith("#"):
            continue
        cells = line.split("\t")
        if len(cells) != 4:
            o.bad(f"coverage map line {n}: {len(cells)} cells, not 4")
            continue
        lines.append((n, cells[0], cells[1], norm(cells[2]), cells[3].strip()))
    files = {"UI": UI, "FW": FW}
    bad = 0
    for n, f, sec, q, t in lines:
        if f not in files or q not in texts[files[f]]:
            o.bad(f"coverage map line {n}: quote not in {f}: {q[:70]!r}")
            bad += 1
    if not bad:
        o.ok(f"coverage map: all {len(lines)} quotes occur in their spec")
    missing = [(p, s) for p, s in sents
               if not any(files.get(f) == p and q in s for _, f, _, q, _ in lines)]
    for p, s in missing:
        o.bad(f"coverage: no map line for sentence in {os.path.basename(p)}: {s[:100]!r}")
    if not missing:
        o.ok(f"coverage: every one of {len(sents)} sentences in {len(REGIONS)} regions has a map line")
    red = {name for name, _ in red_rows(plan)}
    have = tree_fns()
    unknown, named = 0, set()
    for n, f, sec, q, t in lines:
        for x in [x.strip() for x in t.split(",")]:
            if x in red:
                named.add(x)
            elif TAG.match(x):
                if x.startswith("existing:") and x[9:] not in have:
                    o.bad(f"coverage map line {n}: {x} is not a test function in the tree")
                    unknown += 1
                if x[:2] in ("R-", "OP") and f"**{x}**" not in plan:
                    o.bad(f"coverage map line {n}: {x} is not a reading or open point of the plan")
                    unknown += 1
                m = re.match(r"S(\d+) ", x)
                if m and f"### S{m.group(1)}. " not in plan:
                    o.bad(f"coverage map line {n}: {x}: no such step")
                    unknown += 1
            else:
                o.bad(f"coverage map line {n}: {x!r} is no RED row of the plan and no owner tag")
                unknown += 1
    if not unknown:
        o.ok("coverage map: every target is a RED row or an owner tag")
    # A row the REQUIRED LINES ask for has no spec sentence: its Pins cell cites them.
    pins = {n: c[1] for n, c in red_rows(plan) if len(c) > 1}
    unnamed = sorted(r for r in red - named if not cites(pins.get(r, "")))
    for r in unnamed:
        o.bad(f"coverage: RED row {r} is named by no map line")
    if not unnamed:
        o.ok(f"coverage: each of {len(red)} RED rows is named by a map line")


# ---- impact, provisional, required, readings -----------------------------------------------
def entry(fu, name):
    m = re.search(rf"\n## {re.escape(name)}\n(.*?)(?=\n## |\Z)", fu, re.S)
    return m.group(1) if m else None


def check_impact(o, plan, fu):
    st = steps(plan)
    table = section(plan, "## Build impact closure")
    for name, n in (("d24-e35-build-impact", 8), ("walk2-pr4-build-impact", 6)):
        e = entry(fu, name)
        if e is None:
            o.bad(f"impact: FOLLOWUPS has no entry {name}")
            continue
        items = re.findall(r"^- (\d+) \[[^\]]*\] \((owed-to-build|closed \([0-9a-f]{7,40}\))", e, re.M)
        nums = [int(i) for i, _ in items]
        if nums != list(range(1, n + 1)):
            o.bad(f"impact: FOLLOWUPS {name} items {nums}, not 1 to {n}")
            continue
        fails = 0
        for k in range(1, n + 1):
            rows = re.findall(rf"^\| {re.escape(name)} \| {k} \| [^\n]*\| (S\d+) \|$", table, re.M)
            if len(rows) != 1:
                o.bad(f"impact: {name} item {k} has {len(rows)} closure rows, not 1")
                fails += 1
                continue
            s = rows[0]
            if s not in st:
                o.bad(f"impact: {name} item {k} names {s}, no such step")
                fails += 1
                continue
            m = re.search(r"`GREEN\(" + s + r"\): [^`]+` \(closes ([^)]*)\)", norm(st[s]))
            closes = m.group(1) if m else ""
            mine = [c.strip() for c in closes.split(";")] if closes else []
            ok = any(c.startswith(name + " ") and str(k) in re.split(r"[ ,]+", c[len(name):]) for c in mine)
            if not ok:
                o.bad(f"impact: {s}'s GREEN commit message does not close {name} {k}")
                fails += 1
        if not fails:
            o.ok(f"impact: {name} items 1 to {n} each close in a step's GREEN commit")


def cites(pins):
    """The REQUIRED letters a Pins cell cites: "REQUIRED (a), (c)", "REQUIRED (a) to (c)"."""
    out = set()
    for m in re.finditer(r"REQUIRED ((?:\([a-c]\)(?:, | and | to )?)+)", pins):
        g = m.group(1)
        ls = re.findall(r"\(([a-c])\)", g)
        if " to " in g and len(ls) == 2:
            ls = [chr(c) for c in range(ord(ls[0]), ord(ls[1]) + 1)]
        out.update(ls)
    return out


def check_required(o, plan):
    sec = section(plan, "## REQUIRED LINES")
    rows = red_rows(plan)
    for k, text in REQUIRED.items():
        if f"**REQUIRED {k}** {text}" not in sec:
            o.bad(f"required: REQUIRED {k} is not in the plan verbatim")
            continue
        cited = [n for n, c in rows if len(c) > 1 and k[1] in cites(c[1])]
        if not cited:
            o.bad(f"required: no RED row's Pins cell cites REQUIRED {k}")
        else:
            o.ok(f"required: REQUIRED {k} verbatim, cited by {', '.join(cited)}")


def check_provisional(o, plan, fu):
    sec = section(plan, "## PROVISIONAL items")
    st = steps(plan)
    for p in ("P-25", "P-26", "P-27", "P-28"):
        m = re.search(rf"^\| {p}[^|]* \| ([S0-9, ]+) \| ", sec, re.M)
        if not m:
            o.bad(f"provisional: no row for {p}")
            continue
        bad = [s.strip() for s in m.group(1).split(",") if s.strip() not in st]
        if bad:
            o.bad(f"provisional: {p} names steps {bad} that do not exist")
        else:
            o.ok(f"provisional: {p} built in {m.group(1)}")
    pv = entry(fu, "walk2-fix-provisional") or ""
    for p in ("P-25", "P-26", "P-27"):
        if f"\n- {p} [D24-E35 (a)] (owed-to-brian): " not in pv:
            o.bad(f"provisional: FOLLOWUPS {p} is not owed-to-brian")
    if '\n- P-28 [D24-E35 (c)] (ratified 2026-10-25' not in pv:
        o.bad("provisional: FOLLOWUPS P-28 is not ratified")
    else:
        o.ok("provisional: FOLLOWUPS P-25 to P-27 owed-to-brian, P-28 ratified")


def check_readings(o, plan):
    for kind in ("R", "OP"):
        ids = re.findall(rf"^- \*\*({kind}-\d+)\*\*", plan, re.M)
        if len(ids) != len(set(ids)) or not ids:
            o.bad(f"readings: {kind} ids {ids} not unique or none")
            continue
        for i in ids:
            uses = len(re.findall(rf"\b{re.escape(i)}\b", plan)) - 1
            if uses < 1:
                o.bad(f"readings: {i} is defined but never cited")
        if kind == "OP":
            for i in ids:
                body = plan.split(f"- **{i}**", 1)[1].split("\n- **", 1)[0]
                if "Options were" not in body or not re.search(r"Ruled: \([A-C]\) \(Brian 2026-10-25\)", norm(body)):
                    o.bad(f"readings: {i} lacks its options or its ruling")
        o.ok(f"readings: {kind} {', '.join(ids)} defined once and cited")


# ---- existing tests ------------------------------------------------------------------------
def check_existing(o, plan):
    sec = section(plan, "## Existing tests it contradicts")
    greps = re.findall(r"^- grep `(.+)`, in `([^`]+)`$", sec, re.M)
    table = re.findall(r"^\| `([^`]+)` \| (\d+) \| G(\d+) \| ", sec, re.M)
    want = {(f, int(g)): int(h) for f, h, g in table}
    fails = 0
    for i, (pat, where) in enumerate(greps, 1):
        p = subprocess.run(["git", "grep", "-c", "-F", "--", pat, "--", *where.split()],
                           capture_output=True, text=True)
        got = {}
        for l in p.stdout.split("\n"):
            if ":" in l:
                f, c = l.rsplit(":", 1)
                got[f] = int(c)
        rows = {f: h for (f, g), h in want.items() if g == i}
        if got != rows:
            o.bad(f"existing G{i} ({pat!r}): tree {got}, table {rows}")
            fails += 1
    if not greps:
        o.bad("existing: no greps listed")
    elif not fails:
        o.ok(f"existing: {len(greps)} greps re-run; every hit file has its row and count")


def check_flips(o, plan):
    sec = section(plan, "## Spec checks the build flips")
    srcs = {"e35": read(E35), "e31": read(E31)}
    rows = re.findall(r'^\| (e35|e31) \| "([^"]+)"', sec, re.M)
    fails = 0
    for script, text in rows:
        frag = re.split(r"<[a-z]+>", text)
        frag = max(frag, key=len).strip()
        if frag not in srcs[script]:
            o.bad(f"flips: {script} prints no {text!r} (fragment {frag!r})")
            fails += 1
    if not rows:
        o.bad("flips: no rows")
    elif not fails:
        o.ok(f"flips: all {len(rows)} printed texts are in their scripts today")


# ---- rows and filters ----------------------------------------------------------------------
def check_rows(o, plan):
    names = [n for n, _ in red_rows(plan)]
    dup = sorted({n for n in names if names.count(n) > 1})
    if dup:
        o.bad(f"rows: names used twice: {dup}")
    else:
        o.ok(f"rows: {len(names)} RED row names, each once")
    fl = filters(plan)
    for s, text in steps(plan).items():
        rows = [n for n, _ in red_rows(text)]
        if not rows:
            continue
        real = [r for r in rows if not r.startswith("w38_real_x11_")]
        xv = [r for r in rows if r.startswith("w38_real_x11_")]
        if s not in fl:
            o.bad(f"filters: {s} has rows and no Filter line")
            continue
        crate, expr, count = fl[s]
        named = re.findall(r"test\(=([a-z0-9_]+)\)", expr)
        if sorted(named) != sorted(real) or count != len(real):
            o.bad(f"filters: {s}'s filter names {sorted(set(named) ^ set(real))} unlike its tables "
                  f"(count {count}, rows {len(real)})")
        else:
            o.ok(f"filters: {s} names exactly its {count} rows")
        if xv:
            m = re.search(r"Filter \(Xvfb\): `[^`]+` \((\d+) rows", text)
            if not m or int(m.group(1)) != len(xv):
                o.bad(f"filters: {s}'s Xvfb filter count is not its {len(xv)} real-window rows")
            else:
                o.ok(f"filters: {s}'s Xvfb run counts its {len(xv)} real-window rows")


# ---- mutants -------------------------------------------------------------------------------
def is_tip(l, variant="right"):
    if variant == "tip-anywhere":
        return any(p[len("warning: "):].strip() in l for p in TIP_PREFIXES)
    return l.startswith(TIP_PREFIXES)


def warning_lines(out, err, v="right"):
    lines = (err if v == "stdout-dropped" else out + err)
    if v == "prefix-contains":
        ws = [l for l in lines if "warning: " in l]
    else:
        ws = [l for l in lines if l.startswith("warning: ")]
    if v != "set-end-kept":
        ws = [l for l in ws if not SET_END.match(l)]
    tips = [i for i, l in enumerate(ws) if is_tip(l, v)]
    if v == "note-on-last-line":
        flags = [i == len(ws) - 1 for i in range(len(ws))]
    elif v == "note-on-each-tip":
        flags = [i in tips for i in range(len(ws))]
    elif v == "note-on-first-tip":
        flags = [bool(tips) and i == tips[0] for i in range(len(ws))]
    else:
        flags = [bool(tips) and i == tips[-1] for i in range(len(ws))]
    return list(zip(ws, flags))


W1 = ("warning: tip height 100 and time 1,790,985,704 disagree by 2,222 days with this release's anchor "
      "(height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days")
W2 = ("warning: this release's anchor is 2,223 days old at this tip, which does not explain a gap of 2,222 "
      "days: check `--height` and `--time` (`blocks` and `mediantime` in your node's `bitcoin-cli "
      "getblockchaininfo`) or `--accept-tip`")
SS1 = ("warning: seats @0 and @1 hold one seed (equal master fingerprints) inside one `thresh`: one seed then "
       "supplies several of the signatures the path requires, so the quorum is weaker than it looks")
SS2 = ("warning: seats @0 and @1 hold one seed (equal master fingerprints), which alone meets the quorum 2 of "
       "@0, @1, @2: whoever holds that seed spends there with no other signer")
SETEND = "warning: slot 0 ends at epoch 7,610 (height 499,988,960, ≈ after the year 9999)"
TIP_NOTE = ("In Refugium the tip comes from your Bitcoin Core node, not from `--height` or `--time`. If this "
            "warning is unexpected, let the node finish syncing and check that it is on the right network, then "
            "press Connect again.")

# warning_lines_rules' cases: (out, err, expected), and how the row writes each expected list.
RULE_SHOWN = [
    '→ [("warning: in stdout", false), ("warning: tip height 1 and time 2 disagree by 3 days", true)]',
    '→ [(`W1`, false), (`W2`, true), ("warning: seats @0 and @1 hold one seed (constructed)", false)]',
    "→ [(it, true)]", "→ []", "→ [(it, false)]", '"" → []',
]
RULE_CASES = [
    (["x", "warning: in stdout"], ["warning: tip height 1 and time 2 disagree by 3 days", "mr: refused (constructed)"],
     [("warning: in stdout", False), ("warning: tip height 1 and time 2 disagree by 3 days", True)]),
    ([], [W1, W2, SETEND, "warning: seats @0 and @1 hold one seed (constructed)"],
     [(W1, False), (W2, True), ("warning: seats @0 and @1 hold one seed (constructed)", False)]),
    ([], ["warning: the tip's time is 3 days before this release's anchor (2020-09-01): check `--time`"],
     [("warning: the tip's time is 3 days before this release's anchor (2020-09-01): check `--time`", True)]),
    ([], ["mr: warning: tip height 1", " note: warning: tip height 1", " warning: tip height 1"], []),
    ([], ["warning: a constructed warning about the tip height 100"],
     [("warning: a constructed warning about the tip height 100", False)]),
    ([], [], []),
]
RULE_MUTANTS = ["note-on-last-line", "note-on-each-tip", "note-on-first-tip", "set-end-kept", "prefix-contains",
                "tip-anywhere", "stdout-dropped"]
# create_tip_note_under_last_tip_warning's places: the warning lines each place's panel holds.
NOTE_CASES = [([W1, W2], [False, True]), ([W1, W2, SETEND, SS1, SS2], [False, True, False, False]),
              (["warning: a constructed warning"], [False])]
NOTE_MUTANTS = {"note-on-each-tip": "[true, true]", "note-on-first-tip": "[true, false]",
                "note-on-last-line": "[false, false, false, true]"}


def tab_run(n, keys, v="right"):
    """The stop index (1-based) after each key on a screen of n stops, from nothing focused.
    Keys: "Tab", "ShiftTab" (Shift pressed, the report "Shift held", Tab, the release dropped,
    the report "Shift up"; under X11 the release arrives). Variants: no-resync (a dropped
    release stays held: headless), shift-r-only (the report releases ShiftR only),
    late-report (Shift reported up before the Tab), x11 (the release arrives)."""
    pos, held, out = 0, False, []
    for k in keys:
        if k == "Tab":
            pos = (pos - 2) % n + 1 if held else pos % n + 1
        else:
            held = True
            if v == "late-report":
                held = False
            pos = (pos - 2) % n + 1 if held else pos % n + 1
            if v in ("right", "late-report", "x11"):
                held = False
        out.append(pos)
    return out


FORM = ["Tab", "Tab", "Tab", "ShiftTab", "Tab", "Tab"]  # R-1's first Tab, then keys 1 to 5
FORM_STOPS = [1, 2, 3, 2, 3, 4]


def prefix(n):
    return 6 if n >= 4 else 5 if n == 3 else 2


def check_mutants(o, plan):
    rows = dict(red_rows(plan))
    fails = 0
    r = rows.get("warning_lines_rules")
    if not r:
        o.bad("mutants: no row warning_lines_rules")
        return
    exp = norm(r[2])
    at = 0
    for (out, err, want), shown in zip(RULE_CASES, RULE_SHOWN):
        got = warning_lines(out, err)
        if got != want:
            o.bad(f"mutants: the model gives {got} for {err}, not {want}")
            fails += 1
        # Each case's expected list, in the row's order.
        k = exp.find(shown, at)
        if k < 0:
            o.bad(f"mutants: warning_lines_rules' Expected does not give {shown} (case {RULE_SHOWN.index(shown) + 1})")
            fails += 1
        else:
            at = k + len(shown)
    for m in RULE_MUTANTS:
        if f"({m})" not in r[3]:
            o.bad(f"mutants: warning_lines_rules: the row's Catches cell does not name mutant {m!r}")
            fails += 1
        elif all(warning_lines(a, b, m) == w for a, b, w in RULE_CASES):
            o.bad(f"mutants: warning_lines_rules: mutant {m!r} passes every case")
            fails += 1
    if not fails:
        o.ok(f"mutants: warning_lines_rules' {len(RULE_CASES)} cases hold on the model and fail its "
             f"{len(RULE_MUTANTS)} mutants")
    fails = 0
    r = rows.get("create_tip_note_under_last_tip_warning")
    for lines, flags in NOTE_CASES:
        if [f for _, f in warning_lines([], lines)] != flags:
            o.bad(f"mutants: the note model gives other flags than {flags} for {lines[:2]}")
            fails += 1
    for m, shown in NOTE_MUTANTS.items():
        got = [[f for _, f in warning_lines([], l, m)] for l, _ in NOTE_CASES]
        if got == [f for _, f in NOTE_CASES]:
            o.bad(f"mutants: note mutant {m} passes every place")
            fails += 1
        if not r or f"({m}) {shown}" not in r[3]:
            o.bad(f"mutants: create_tip_note_under_last_tip_warning's Catches lacks ({m}) {shown}")
            fails += 1
        # The flags the row's Catches cell gives are the mutant's own: on the two-tip places
        # for the first two, on the same-seed Minted for note-on-last-line.
        at = got[1] if m == "note-on-last-line" else got[0]
        if "[" + ", ".join(str(x).lower() for x in at) + "]" != shown:
            o.bad(f"mutants: {m} gives {at}, not the row's {shown}")
            fails += 1
    if not fails:
        o.ok("mutants: the tip note's places hold on the model and fail its 3 mutants as the row says")
    # The Tab form: the right model reaches FORM_STOPS on every measured stop count; the
    # headless mutants (no-resync, shift-r-only) and the real-window one (late-report) fail.
    fails = 0
    counts = [int(x) for x in re.findall(r"^\| [A-Za-z]+ \| (\d+) \|", section(plan, "## Measured"), re.M)]
    for n in sorted(set(counts)):
        if n < 2:
            continue
        k = prefix(n)
        right = tab_run(n, FORM[:k])
        if right != FORM_STOPS[:k]:
            o.bad(f"mutants: on {n} stops the form gives {right}, not {FORM_STOPS[:k]}")
            fails += 1
        if k >= 5:
            for v in ("no-resync", "shift-r-only"):
                if tab_run(n, FORM[:k], v) == FORM_STOPS[:k]:
                    o.bad(f"mutants: {v} passes the form on {n} stops")
                    fails += 1
            if tab_run(n, FORM[:k], "late-report") == FORM_STOPS[:k]:
                o.bad(f"mutants: late-report passes the form on {n} stops")
                fails += 1
            if tab_run(n, FORM[:k], "x11") != FORM_STOPS[:k]:
                o.bad(f"mutants: the X11 stream (release delivered) fails the form on {n} stops")
                fails += 1
    for row, tags in (("w38_every_screen_shift_tab_back_one_forward_one", ["no-resync"]),
                      ("w38_real_x11_filter_wired_femtovg", ["notifier-only", "no-resync", "late-report"]),
                      ("w38_real_x11_filter_wired_minted_software", ["no-resync", "late-report"])):
        c = rows.get(row)
        for t in tags:
            if not c or f"({t})" not in c[3]:
                o.bad(f"mutants: {row}'s Catches cell does not name mutant {t!r}")
                fails += 1
    if not fails:
        o.ok(f"mutants: the Tab form holds on stop counts {sorted(set(c for c in counts if c >= 2))} and its "
             "headless and real-window mutants fail it")


# ---- texts, fonts, maxwidth, upstream ------------------------------------------------------
def spec_note():
    t = flat(UI)
    i = t.find("Refugium shows this fixed note once, directly under the last tip warning line at that place:")
    if i < 0:
        return None
    j = t.find('"', i)
    k = t.find('"', j + 1)
    return t[j + 1: k]


def check_texts(o, plan):
    if spec_note() != TIP_NOTE:
        o.bad(f"texts: the spec's note is not TIP_NOTE: {spec_note()!r}")
    elif f"`TIP_NOTE` = \"{TIP_NOTE}\"" not in plan:
        o.bad("texts: the plan does not quote TIP_NOTE verbatim")
    else:
        o.ok("texts: TIP_NOTE is the spec's note, quoted verbatim")
    for name, text in (("W1", W1), ("W2", W2), ("SS1", SS1), ("SS2", SS2)):
        if f"`{name}`: \"{text}\"" not in plan:
            o.bad(f"texts: the plan does not quote {name} as the checker holds it")
    try:
        ver = subprocess.run(["mr", "--version"], capture_output=True, text=True).stdout
    except OSError:
        ver = ""
    if "922027fe" not in ver:
        o.note("texts: no mr 922027fe on PATH: W1, W2, SS1, SS2 are not re-run")
    else:
        r0 = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ"
        k = ["@1=[9a6a2580/270028h/1h/1h]tpubDCCa6we38HRkbQDvVVhC9dmXUnkV1W2NUrLw6otfULi1m1QmtPrrTDQbqUhLXc1DPBWZB8tzUJ6CeSCchtkvMNSnc2RrYBKrXCRmxVSTmkn",
             "@2=[8c7e2500/270028h/1h/2h]tpubDCMDpeEUw9snGqp9eGbtRkCX88y2TYPJRJsRusqSMPMpA2HBWqZSXL1QUJVi8C5ifeNPTid625WdoHXcUnsfY7P31t8SA7eUkRQydUaNdAG",
             "@3=[5d388376/270028h/1h/3h]tpubDCNt3mHoq5qgbtSseWrgu9NZQugzxD6ptgjnvxQBhuMuE9RwxYurwnNPVeSKgR7ua28eH1cm2XmcmFff9QCtsKKHwBGJBdzk5zenfY52vaK"]
        base = ["mr", "create", "--network", "signet", "--height", "100", "--time", "1790985704",
                "--no-other-cards-on-these-paths", "--preset", "none"]
        oh = base + ["--template-preset", "owner-heir", "--role", "creator=creator:C", "--role", "heir1=heir:P",
                     "--seat-map", "C,P"]
        two = base + ["--template-preset", "2of3-heir", "--role", "creator=creator:B", "--role",
                      "cosigner=cosigner:F", "--role", "heir1=heir:P", "--seat-map", "B,B,F,P", "--keys", r0,
                      "--keys", k[0], "--keys", k[1], "--keys", k[2], "--same-seed"]
        p1 = subprocess.run(oh, capture_output=True, text=True)
        p2 = subprocess.run(two, capture_output=True, text=True)
        w1 = [l for l in p1.stderr.splitlines() if l.startswith("warning: ")]
        w2 = [l for l in p2.stderr.splitlines() if l.startswith("warning: ") and not SET_END.match(l)]
        old = W1[: -len(" days")]
        if w1 == [old, W2] and w2 == [old, W2, SS1, SS2]:
            o.ok("texts: mr 922027fe prints W2, SS1, SS2 and W1 without its unit, as the plan quotes them")
        else:
            o.bad(f"texts: mr 922027fe prints {w1} and {w2}")
    repo = os.path.join(os.path.dirname(os.getcwd()), "mnemonic-refugium")
    p = subprocess.run(["git", "-C", repo, "show", f"{MR_REV}:crates/mr-codec/src/tip.rs"],
                       capture_output=True, text=True)
    if p.returncode != 0:
        o.note(f"texts: no mnemonic-refugium {MR_REV} at {repo}: W1's unit is not re-read")
    elif "extrapolated at 10 minutes per block, more than 180 days\"" in p.stdout:
        o.ok(f"texts: mnemonic-refugium {MR_REV} tip.rs ends W1 with \"more than 180 days\"")
    else:
        o.bad(f"texts: mnemonic-refugium {MR_REV} tip.rs does not end W1 with \"more than 180 days\"")


def cmap(path):
    """The code points a TrueType font maps (cmap formats 4 and 12)."""
    data = open(path, "rb").read()
    n = struct.unpack(">H", data[4:6])[0]
    tables = {}
    for k in range(n):
        tag, _, off, ln = struct.unpack(">4sIII", data[12 + 16 * k: 28 + 16 * k])
        tables[tag.decode()] = (off, ln)
    off = tables["cmap"][0]
    count = struct.unpack(">H", data[off + 2: off + 4])[0]
    out = set()
    for k in range(count):
        _, _, sub = struct.unpack(">HHI", data[off + 4 + 8 * k: off + 12 + 8 * k])
        s = off + sub
        fmt = struct.unpack(">H", data[s: s + 2])[0]
        if fmt == 4:
            segx2 = struct.unpack(">H", data[s + 6: s + 8])[0]
            seg = segx2 // 2
            ends = struct.unpack(f">{seg}H", data[s + 14: s + 14 + segx2])
            starts = struct.unpack(f">{seg}H", data[s + 16 + segx2: s + 16 + 2 * segx2])
            deltas = struct.unpack(f">{seg}h", data[s + 16 + 2 * segx2: s + 16 + 3 * segx2])
            ro_at = s + 16 + 3 * segx2
            ros = struct.unpack(f">{seg}H", data[ro_at: ro_at + segx2])
            for i in range(seg):
                for c in range(starts[i], ends[i] + 1):
                    if c == 0xFFFF:
                        continue
                    if ros[i] == 0:
                        g = (c + deltas[i]) & 0xFFFF
                    else:
                        a = ro_at + 2 * i + ros[i] + 2 * (c - starts[i])
                        g = struct.unpack(">H", data[a: a + 2])[0]
                        g = (g + deltas[i]) & 0xFFFF if g else 0
                    if g:
                        out.add(c)
        elif fmt == 12:
            ngroups = struct.unpack(">I", data[s + 12: s + 16])[0]
            for i in range(ngroups):
                a, b, g = struct.unpack(">III", data[s + 16 + 12 * i: s + 28 + 12 * i])
                for c in range(a, b + 1):
                    if g + (c - a):
                        out.add(c)
    return out


def check_fonts(o, note_text):
    have = cmap(FONT)
    texts = [note_text, W1, W2, SS1, SS2, "warning: a constructed usage warning", "warning: a constructed warning",
             "mr: create refused (constructed)"]
    missing = sorted({c for t in texts for c in t if ord(c) not in have and c != " "})
    if missing:
        o.bad(f"fonts: IBMPlexSans-400.ttf lacks {missing}")
    else:
        o.ok(f"fonts: every character of the {len(texts)} new texts is in IBMPlexSans-400.ttf")


def check_maxwidth(o):
    parts = read("crates/mr-gui/ui/round/parts.slint")
    create = read("crates/mr-gui/ui/round/create.slint")
    notice = re.search(r"export component SelectableNotice \{(.*?)\n\}", parts, re.S)
    muted = re.search(r"\ncomponent Muted inherits Text \{(.*?)\n\}", create, re.S)
    if not notice or not muted:
        o.bad("maxwidth: SelectableNotice or create.slint's Muted not found")
        return
    hits = [n for n, b in (("SelectableNotice", notice.group(1)), ("Muted", muted.group(1)))
            if "max-width" in b or "FlexboxLayout" in b]
    if hits:
        o.bad(f"maxwidth: {hits} hold a max-width or a FlexboxLayout: the plan's no-wrap claim fails")
    else:
        o.ok("maxwidth: SelectableNotice and create.slint's Muted hold no max-width and no FlexboxLayout")


def check_upstream(o, fu):
    e = entry(fu, "slint-modifier-release-upstream") or ""
    if "- Status: filed" in e and "https://github.com/slint-ui/slint/issues/14429" in e:
        o.ok("upstream: slint-modifier-release-upstream filed (slint-ui/slint #14429)")
    else:
        o.bad("upstream: slint-modifier-release-upstream is not filed with #14429")


# ---- measure -------------------------------------------------------------------------------
def check_measure(o, plan, log):
    table = re.findall(r"^\| ([A-Za-z]+) \| (\d+) \| ((?:[^|]|\\\|)*) \|$", section(plan, "## Measured"), re.M)
    got = {}
    for l in read(log).split("\n"):
        m = re.match(r"MEASURE screen=(\S+) stops=(\d+) focused_at_open=(\S+) first=(.*)$", l.strip())
        if m:
            got[m.group(1)] = (int(m.group(2)), m.group(3), [x.strip() for x in m.group(4).split("||")])
    if not table:
        o.bad("measure: no Measured table")
    fails = 0
    for name, n, first in table:
        g = got.get(name)
        if g is None:
            o.bad(f"measure: no MEASURE line for {name}")
            fails += 1
            continue
        stops_, at_open, walk = g
        if stops_ != int(n) or at_open != "none":
            o.bad(f"measure: {name}: {stops_} stops, focused at open {at_open}; the plan says {n}, none")
            fails += 1
        want = [w.strip() for w in first.split(" \\| ")]
        if [w or "(no label)" for w in walk] != want:
            o.bad(f"measure: {name}: first stops {walk}, the plan says {first!r}")
            fails += 1
    if table and not fails:
        o.ok(f"measure: all {len(table)} screens' stops, focus at open and first stops as \"Measured\" says")


def main():
    args = sys.argv[1:]
    cmd = args[0] if args else "check"

    def opt(name, default=None):
        return args[args.index(name) + 1] if name in args else default

    plan_path = opt("--plan", "design/PLAN_d24_e35_e31.md")
    tsv = opt("--tsv", "design/PLAN_d24_e35_e31-coverage.tsv")
    plan = read(plan_path)
    o = Out()
    if cmd == "filters":
        have = tree_fns()
        for s, (crate, expr, _) in filters(plan).items():
            now = sum(1 for n in re.findall(r"test\(=([a-z0-9_]+)\)", expr) if n in have)
            print(f"{s}\t-p {crate}\t{expr}\t{now}")
        return 0
    if cmd == "sentences":
        for path, sent in region_sentences(o)[0]:
            print(f"{'UI' if path == UI else 'FW'}\t{sent}")
        return 0
    if cmd == "measure":
        check_measure(o, plan, opt("--log"))
        print(f"plan-d24-e35-e31-check measure: {o.passes} passed, {o.fails} failed")
        return 1 if o.fails else 0
    fu_path = opt("--followups")
    if not fu_path or not os.path.isfile(fu_path):
        o.bad("--followups <the follow-ups file> is required")
        fu = ""
    else:
        fu = read(fu_path)
    check_coverage(o, plan, tsv)
    check_impact(o, plan, fu)
    check_required(o, plan)
    check_provisional(o, plan, fu)
    check_readings(o, plan)
    check_existing(o, plan)
    check_flips(o, plan)
    check_rows(o, plan)
    check_mutants(o, plan)
    check_texts(o, plan)
    check_fonts(o, opt("--tip-note-text", TIP_NOTE))
    check_maxwidth(o)
    check_upstream(o, fu)
    print(f"plan-d24-e35-e31-check: {o.passes} passed, {o.fails} failed")
    return 1 if o.fails else 0


if __name__ == "__main__":
    sys.exit(main())
