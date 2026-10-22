#!/usr/bin/env python3
"""The static checks of the walk-2 PR 1 plan (scripts/plan-gate-walk2-pr1.sh runs it).

Standard library only. From the repo root:

  python3 scripts/plan-walk2-pr1-check.py check [--plan P] [--tsv T] [--root R]
  python3 scripts/plan-walk2-pr1-check.py sentences     (prints the covered sentences)

`check` runs, each printing PASS or FAIL lines, and exits 1 on any FAIL:

  coverage   every sentence of the spec regions the plan covers (REGIONS below)
             holds a quote of the coverage map (design/PLAN_walk2_pr1-coverage.tsv);
             every quote of the map occurs in its spec file; every row the map names
             is a RED row of the plan, an existing test the plan names, or an owner
             tag (OP-n, R-n, not-this-plan, rationale, existing:<test>); every RED
             row of the plan is named by at least one map line.
  impact     the spec header's "Build impact (walk-2 PR 1)" items 1 to 8 (the items of
             the FOLLOWUPS entry walk2-pr1-build-impact) each appear in the plan's
             "Build impact closure" table, with a step the plan defines and a GREEN
             commit message that closes it.
  provisional  P-1 to P-5, P-18 and P-18b each appear in the plan's PROVISIONAL table.
  existing   the greps of "Existing tests it contradicts" re-run on the tree: every
             hit's file is a row of that table, with the table's hit count.
  inventory  every text element of the round's .slint files (TEXT_ELEMENTS below, in
             ui/round/*.slint and shell.slint's Footer) is a row of the plan's
             "Selectable text inventory" by file:line.
  names      every RED row is a Rust identifier, unique in the plan, and is not a test
             function in the tree already unless the plan marks it "rewritten".
  mutants    for the rows whose rule is a pure function, a model of the rule and of each
             wrong implementation the row's Catches cell names, run on the row's values:
             the right model gives the row's Expected, every mutant gives something else;
             and each value the model uses occurs in the plan's row text.
  screen mutants  every RED row (not marked rewritten) of a step with a "Build
             mutants" list is named in that list; every guard row is a RED row of its
             step (review r1 I-7).
  witnesses  review r2's class sweep (a row whose states never show the element its
             named mutant changes cannot fail): every line of the witness map
             (design/PLAN_walk2_pr1-witnesses.tsv: step, row, mutant, state) names a RED
             row of its step, its mutant is a fragment of that row's Catches cell or of
             the step's "Build mutants" text, and its state is a fragment of the row's
             Expected cell; every item of every Catches cell (split at its top-level
             ";") holds a witness line's mutant, or a mutant tag the part "mutants"
             models; and a row named k times in a step's "Build mutants" text has at
             least k witness lines whose mutant is a fragment of that text and not of its
             Catches cell. Whether the
             state truly shows the element stays a reviewer's.
  quotes     every text the plan quotes as a spec text (TEXT_QUOTES below) occurs in the
             spec verbatim.
  e32        erratum D24-E32 (the open points' decisions): the spec's header holds its
             items (1) to (20); every "D24-E32 (n)" the plan cites is one of them; the
             plan's "Open points" names OP-1 to OP-20, each with its item; and no
             inventory verdict is still an open point (OP-n). (The FOLLOWUPS OP lines
             are not read here: that file is not on CI's code-docs list.)

Not covered (a reviewer's): whether a row's Expected is what the spec means, beyond the
quoted texts; whether a test as written can fail (the build's mutant runs, listed per
step, show that at GREEN); layout values, which only the build measures.
"""

import argparse
import os
import re
import subprocess
import sys

UI = "design/SPEC_ui_refugium_wallet.md"
FW = "design/SPEC_framework_slint.md"
PLAN = "design/PLAN_walk2_pr1.md"
TSV = "design/PLAN_walk2_pr1-coverage.tsv"
WIT = "design/PLAN_walk2_pr1-witnesses.tsv"

# (file, first line starts with, last line starts with): inclusive line ranges whose
# sentences the plan must cover. The anchors are text, not line numbers, so a spec
# edit elsewhere does not move them; an anchor that is missing fails the check.
REGIONS = [
    (UI, "This round has one profile, **Signet**", "remembered cookie files (\"Remembered cookie files\", below) [D24-E17]."),
    (UI, "| Cookie file | a path, default the most recent", "| Cookie file | a path, default the most recent"),
    (UI, "**Layout** [D24-E13].", "next Connect starts. (PROVISIONAL owed-to-brian, P-5.)"),
    (UI, "| 1 | The cookie file reads |", "| 1 | The cookie file reads |"),
    (UI, "**Node not reachable** (one state, ruling S1).", "which carries its own actions [D24-E15]. The reason is the one the check or row names:"),
    (UI, "| U1 | the cookie file does not exist", "| U1a | the cookie file exists but cannot be read"),
    (UI, "Why U1 and U1a [D24-E15]:", "owed-to-brian, P-1.)"),
    (UI, "| R12 | none: the cookie file cannot be read", "| R12 | none: the cookie file cannot be read"),
    (UI, "never invented\"). The status bar shows the node state's name.", "[D24-E14, walk2 r1 I-2]. The"),
    (UI, "The node's signet challenge is shown under the Node screen's", "no stored profile to compare it with), from the latest Connect's `getblockchaininfo`"),
    (UI, "this round stores no password and no profile", "\"Remembered cookie files\" [D24-E17]). A1 records the signet challenge per profile and compares"),
    (UI, "**Selectable text** [D24-E30]", "texts are selectable, is PROVISIONAL owed-to-brian, P-18.)"),
    (UI, "- **This round (draft 23).** No profile file exists", "cookie-file paths only [D24-E17]. None holds a secret"),
    (UI, "and stores nothing but the scan record (MD23-5, [D24-E6]) and the remembered cookie", "files (§4.2.1, [D24-E17]): the next session types"),
    (UI, "| E18 | a job other than a Connect runs |", "| E18 | a job other than a Connect runs |"),
    (FW, "| §5.5 keyboard operation, focus ring", "| §5.5 keyboard operation, focus ring"),
]

# In region lines that hold more than the plan's part, only the part after (or
# before) these markers counts.
CLIP = {
    "| E18 | a job other than a Connect runs |": ("on the Node screen and on the status bar (while", "[D24-E14, walk2 r1 I-2])"),
    "| §5.5 keyboard operation, focus ring": ("**Selectable text** (UI §5.5 [D24-E30])", "PROVISIONAL P-18b)."),
    "this round stores no password and no profile": ("this round stores no password", "[D24-E17])."),
    "never invented\"). The status bar shows the node state's name.": ("The status bar shows the node state's name.", "[D24-E14, walk2 r1 I-2]."),
}

ROW_NAME = re.compile(r"^\|\s*`([a-z][a-z0-9_]*)`\s*\|")
TEXT_ELEMENTS = re.compile(
    r"^\s*(?:if [^:]*:\s*|for [^:]*:\s*|[a-z][a-z0-9-]* := )?"
    r"(Text|Muted|Mono|Body|Note|Section|Heading|ActionNotice|ShownValue|SelectableText|MrPanel|PanelLines|TextLines|NetworkBand)\s*\{"
)


def read(root, path):
    with open(os.path.join(root, path), encoding="utf-8") as f:
        return f.read()


def norm(s):
    return re.sub(r"\s+", " ", s).strip()


def region_text(root, region):
    path, first, last = region
    lines = read(root, path).split("\n")
    start = next((i for i, l in enumerate(lines) if l.startswith(first) or l.lstrip("> ").startswith(first)), None)
    if start is None:
        start = next((i for i, l in enumerate(lines) if first in l), None)
    if start is None:
        return None, f"anchor not found: {first!r}"
    end = next((i for i in range(start, len(lines)) if last in lines[i]), None)
    if end is None:
        return None, f"end anchor not found after {first!r}: {last!r}"
    text = norm(" ".join(lines[start : end + 1]))
    clip = CLIP.get(first)
    if clip:
        a, b = clip
        i = text.find(a)
        j = text.find(b, i if i >= 0 else 0)
        if i < 0 or j < 0:
            return None, f"clip markers not found in region {first!r}"
        text = text[i : j + len(b)]
    return text, None


SPLIT = re.compile(r"(?<=[.!?])\s+(?=[A-Z\"“(`*])|(?<=[.!?][\")])\s+(?=[A-Z\"“(`*])|(?<=\.\))\s+(?=[A-Z])")
# Abbreviations and numbers that end in "." but end no sentence.
NOSPLIT = ("e.g.", "i.e.", "U1.", "v31.1", "v28.0", "v29.0", "v26.0", "v27.0")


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
    # Table rows: split at cell borders too, so each cell's sentences count; a
    # row's first cell (its name: "Cookie file", "U1", "R12") is no sentence.
    final = []
    for s in out:
        cells = [x.strip().strip("|").strip() for x in s.split(" | ")]
        if s.startswith("|") and len(cells) > 1:
            cells = cells[1:]
        final.extend(c for c in cells if c)
    return [s for s in final if len(s) > 3]


def covered_sentences(root):
    out, errs = [], []
    for r in REGIONS:
        t, e = region_text(root, r)
        if e:
            errs.append(e)
            continue
        for s in sentences(t):
            out.append((r[0], s))
    return out, errs


def load_tsv(root, tsv):
    rows = []
    for n, line in enumerate(read(root, tsv).split("\n"), 1):
        if not line.strip() or line.startswith("#"):
            continue
        cells = line.split("\t")
        if len(cells) != 4:
            rows.append((n, None, None, None, f"line {n}: {len(cells)} cells, not 4"))
            continue
        rows.append((n, cells[0], cells[1], cells[2].strip(), cells[3].strip()))
    return rows


def plan_rows(plan_text):
    """RED rows: the first cell of a table row under a '| Test |' header."""
    rows, in_red = [], False
    for line in plan_text.split("\n"):
        if line.startswith("| Test |"):
            in_red = True
            continue
        if not line.startswith("|"):
            in_red = False
            continue
        if in_red:
            m = ROW_NAME.match(line)
            if m:
                rows.append((m.group(1), line))
    return rows


def section(plan_text, heading):
    i = plan_text.find(heading)
    if i < 0:
        return None
    j = plan_text.find("\n## ", i + len(heading))
    k = plan_text.find("\n### ", i + len(heading))
    ends = [x for x in (j, k) if x > 0]
    return plan_text[i : min(ends) if ends else len(plan_text)]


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


def check_coverage(o, root, plan_text, tsv):
    sents, errs = covered_sentences(root)
    for e in errs:
        o.bad(f"coverage: {e}")
    rows = load_tsv(root, tsv)
    for r in rows:
        if r[1] is None:
            o.bad(f"coverage map {r[4]}")
    rows = [r for r in rows if r[1] is not None]
    spec = {UI: norm(read(root, UI)), FW: norm(read(root, FW))}
    keyfile = {"UI": UI, "FW": FW}
    bad_quote = 0
    for n, f, sec, quote, target in rows:
        path = keyfile.get(f)
        if path is None or norm(quote) not in spec[path]:
            o.bad(f"coverage map line {n}: quote not in {f}: {quote[:70]!r}")
            bad_quote += 1
    if not bad_quote:
        o.ok(f"coverage map: all {len(rows)} quotes occur in their spec")
    missing = [(f, s) for f, s in sents if not any(r[1] == ("UI" if f == UI else "FW") and norm(r[3]) in s for r in rows)]
    for f, s in missing:
        o.bad(f"coverage: no map line for sentence in {os.path.basename(f)}: {s[:110]!r}")
    if not missing and not errs:
        o.ok(f"coverage: every one of {len(sents)} sentences in {len(REGIONS)} regions has a map line")
    red = {name for name, _ in plan_rows(plan_text)}
    existing = tree_tests(root)
    tag = re.compile(r"^(OP-\d+|R-\d+|not-this-plan: .+|rationale|header|provisional|existing:[a-z0-9_]+)$")
    unknown = 0
    named = set()
    for n, f, sec, quote, target in rows:
        for t in [x.strip() for x in target.split(",")]:
            if t in red:
                named.add(t)
            elif tag.match(t):
                if t.startswith("existing:") and t[9:] not in existing:
                    o.bad(f"coverage map line {n}: {t} is not a test function in the tree")
                    unknown += 1
                if t.startswith("OP-") and f"**{t}**" not in plan_text:
                    o.bad(f"coverage map line {n}: {t} is not an open point of the plan")
                    unknown += 1
                if t.startswith("R-") and f"**{t}**" not in plan_text:
                    o.bad(f"coverage map line {n}: {t} is not a reading of the plan")
                    unknown += 1
            else:
                o.bad(f"coverage map line {n}: {t!r} is no RED row of the plan and no owner tag")
                unknown += 1
    if not unknown:
        o.ok("coverage map: every target is a RED row or an owner tag")
    unnamed = sorted(red - named)
    for r in unnamed:
        o.bad(f"coverage: RED row {r} is named by no map line")
    if not unnamed:
        o.ok(f"coverage: each of {len(red)} RED rows is named by a map line")


def check_impact(o, root, plan_text):
    spec = read(root, UI)
    i = spec.find("**Build impact (walk-2 PR 1)**")
    if i < 0:
        o.bad("impact: the spec header has no 'Build impact (walk-2 PR 1)' list")
        return
    body = spec[i : spec.find("\n> The fold table", i)]
    items = re.findall(r"^> (\d+)\. (D24-E\d+):", body, re.M)
    if [n for n, _ in items] != [str(k) for k in range(1, 9)]:
        o.bad(f"impact: the spec's items are {[n for n, _ in items]}, not 1 to 8")
    sec = section(plan_text, "## Build impact closure")
    if sec is None:
        o.bad("impact: the plan has no '## Build impact closure' section")
        return
    steps = set(re.findall(r"^### (S\d[a-z]?)\. ", plan_text, re.M))
    bad = 0
    for n, e in items:
        m = re.search(rf"^\| {n} \| {e} \| [^|]+\| (S\d[a-z]?) \|", sec, re.M)
        if not m:
            o.bad(f"impact: item {n} ({e}) has no closure row")
            bad += 1
        elif m.group(1) not in steps:
            o.bad(f"impact: item {n} closes in {m.group(1)}, which the plan does not define")
            bad += 1
        elif not re.search(rf"closes build\s+impact\s[^.]*\b{n}\b", plan_text):
            o.bad(f"impact: no GREEN commit message closes item {n}")
            bad += 1
    if not bad:
        o.ok(f"impact: items 1 to 8 each close in a defined step's GREEN commit (steps {sorted(steps)})")


def check_provisional(o, plan_text):
    sec = section(plan_text, "## PROVISIONAL items")
    if sec is None:
        o.bad("provisional: no '## PROVISIONAL items' section")
        return
    miss = [p for p in ["P-1", "P-2", "P-3", "P-4", "P-5", "P-18", "P-18b"] if not re.search(rf"^\| {p} \|", sec, re.M)]
    if miss:
        o.bad(f"provisional: no row for {miss}")
    else:
        o.ok("provisional: P-1 to P-5, P-18 and P-18b each have a row")


def check_existing(o, root, plan_text):
    sec = section(plan_text, "## Existing tests it contradicts")
    if sec is None:
        o.bad("existing: no '## Existing tests it contradicts' section")
        return
    greps = re.findall(r"^- grep `([^`]+)`, in `([^`]+)`", sec, re.M)
    if not greps:
        o.bad("existing: the section names no grep")
        return
    table = {}
    for m in re.finditer(r"^\| `([^`]+)` \| (\d+) \| (G\d+) \|", sec, re.M):
        table[(m.group(1), m.group(3))] = int(m.group(2))
    bad = 0
    for k, (pat, where) in enumerate(greps, 1):
        gid = f"G{k}"
        res = subprocess.run(
            ["git", "-C", root, "grep", "-c", "-F", "-e", pat, "--", *where.split()],
            capture_output=True, text=True,
        )
        hits = {}
        for line in res.stdout.splitlines():
            f, c = line.rsplit(":", 1)
            hits[f] = int(c)
        listed = {f: c for (f, g), c in table.items() if g == gid}
        if hits != listed:
            o.bad(f"existing {gid} ({pat!r}): tree {hits} vs table {listed}")
            bad += 1
        else:
            o.ok(f"existing {gid} ({pat!r}): {sum(hits.values())} hits in {len(hits)} files, all listed")


def slint_elements(root):
    out = []
    files = sorted(
        os.path.join("crates/mr-gui/ui/round", f)
        for f in os.listdir(os.path.join(root, "crates/mr-gui/ui/round"))
        if f.endswith(".slint") and f != "harness.slint"
    )
    for f in files:
        for n, line in enumerate(read(root, f).split("\n"), 1):
            if TEXT_ELEMENTS.match(line):
                out.append(f"{os.path.basename(f)}:{n}")
    shell = read(root, "crates/mr-gui/ui/shell.slint").split("\n")
    start = next(i for i, l in enumerate(shell) if l.startswith("component Footer"))
    end = next(i for i in range(start + 1, len(shell)) if shell[i].startswith("}"))
    for n in range(start, end):
        if TEXT_ELEMENTS.match(shell[n]):
            out.append(f"shell.slint:{n + 1}")
    return out


def check_inventory(o, root, plan_text):
    sec = section(plan_text, "## Selectable text inventory")
    if sec is None:
        o.bad("inventory: no '## Selectable text inventory' section")
        return
    listed = set(re.findall(r"^\| ([a-z]+\.slint:\d+) \|", sec, re.M))
    found = slint_elements(root)
    miss = [x for x in found if x not in listed]
    extra = sorted(listed - set(found))
    for x in miss:
        o.bad(f"inventory: {x} is a text element with no inventory row")
    for x in extra:
        o.bad(f"inventory: row {x} is no text element of the tree")
    if not miss and not extra:
        o.ok(f"inventory: all {len(found)} text elements of ui/round/*.slint and the Footer have a row")
    verdict = re.compile(r"^\| [a-z]+\.slint:\d+ \|[^|]*\|[^|]*\| (S: [^|]+|N: [^|]+) \|", re.M)
    rows = re.findall(r"^\| [a-z]+\.slint:\d+ \|.*$", sec, re.M)
    nov = [r[:60] for r in rows if not verdict.match(r)]
    for r in nov:
        o.bad(f"inventory: row without a verdict (S: or N:): {r}")
    if not nov:
        o.ok(f"inventory: each of {len(rows)} rows has a verdict")


def tree_tests(root):
    """Names of the test functions (`#[test]` and the next `fn`) in the tree."""
    out = set()
    res = subprocess.run(["git", "-C", root, "ls-files", "crates/*/tests/*.rs", "crates/*/tests/**/*.rs"],
                         capture_output=True, text=True)
    for f in res.stdout.split():
        lines = read(root, f).split("\n")
        for i, l in enumerate(lines):
            if l.strip().startswith("#[test]"):
                for nxt in lines[i + 1 : i + 6]:
                    m = re.match(r"\s*(?:pub )?fn ([a-z][a-z0-9_]*)\(", nxt)
                    if m:
                        out.add(m.group(1))
                        break
    return out


def check_names(o, root, plan_text):
    """A row named twice is one row written in one step and rewritten in later ones:
    every appearance after its first says "rewritten". A row whose name is a test
    in the tree says "rewritten" at its first appearance; a row whose first
    appearance says "rewritten" is a test in the tree."""
    rows = plan_rows(plan_text)
    tree = tree_tests(root)
    first = {}
    bad = 0
    for n, line in rows:
        if n in first:
            if "rewritten" not in line:
                o.bad(f"names: {n} is a RED row twice and the later one does not say rewritten")
                bad += 1
            continue
        first[n] = line
        if n in tree and "rewritten" not in line:
            o.bad(f"names: {n} is already a test function in the tree and its row does not say rewritten")
            bad += 1
        if "rewritten" in line and n not in tree:
            o.bad(f"names: {n} is marked rewritten but no such test function is in the tree")
            bad += 1
    if not bad:
        o.ok(f"names: {len(first)} distinct RED rows ({len(rows)} table rows); "
             f"{sum(n in tree for n in first)} rewrite tests of the tree, the rest are new")


STEP = re.compile(r"^### (S\d[a-z]?)\. ", re.M)
FILTER = re.compile(r"^Filter: `cargo nextest run --locked (-p [a-z-]+|--workspace) -E '([^']+)'` \((\d+) rows?\)\.$", re.M)


def step_sections(plan_text):
    marks = [(m.group(1), m.start()) for m in STEP.finditer(plan_text)]
    end = plan_text.find("\n## ", marks[-1][1]) if marks else -1
    out = []
    for i, (name, start) in enumerate(marks):
        stop = marks[i + 1][1] if i + 1 < len(marks) else (end if end > 0 else len(plan_text))
        out.append((name, plan_text[start:stop]))
    return out


def filters(root, plan_text):
    """Per step: (step, selection, expression, declared count, rows, rows in the tree now)."""
    tree = tree_tests(root)
    out = []
    for name, body in step_sections(plan_text):
        rows = []
        for n, _ in plan_rows(body):
            if n not in rows:
                rows.append(n)
        m = FILTER.search(body)
        if not m:
            out.append((name, None, None, None, rows, []))
            continue
        out.append((name, m.group(1), m.group(2), int(m.group(3)), rows, [r for r in rows if r in tree]))
    return out


def check_filters(o, root, plan_text):
    for step, sel, expr, count, rows, now in filters(root, plan_text):
        if not rows:
            if expr is not None:
                o.bad(f"filters: {step} has a filter but no rows")
            continue
        if expr is None:
            o.bad(f"filters: {step} has {len(rows)} rows and no Filter line")
            continue
        named = re.findall(r"test\(=([a-z0-9_]+)\)", expr)
        if sorted(named) != sorted(rows) or len(named) != len(set(named)):
            o.bad(f"filters: {step}'s filter names {sorted(set(named) ^ set(rows))} unlike its tables")
        elif count != len(rows):
            o.bad(f"filters: {step} says {count} rows, its tables hold {len(rows)}")
        else:
            o.ok(f"filters: {step}'s filter names exactly its {len(rows)} rows ({len(now)} exist in the tree now)")


# ---- mutants: models of the pure rules, run on the rows' values ----------------------

U1A_FOLDER = (" This is a folder: Cookie file needs the file `.cookie` in the `signet` folder inside the "
              "folder Bitcoin Core was started with (its `-datadir`). Put that file in Cookie file, then press Connect.")
U1A_PERM = " Run Refugium as the user that runs Bitcoin Core, then press Retry."
U1A_OTHER = " Put in Cookie file the cookie file Bitcoin Core wrote, then press Connect."
U1_TEXT = ("Refugium cannot reach Bitcoin Core: there is no cookie file at <path>. If Bitcoin Core is not running "
           "on signet, start it with `-signet` and `-server`, then press Retry. If it is running on signet but was "
           "started without `-server` (the Bitcoin Core app needs `-server`, `server=1` in its `bitcoin.conf`, or its "
           "option \"Enable RPC server\"), restart it with that, then press Retry. If it is running on signet with "
           "`-server`, it keeps its files in another folder: on the Node screen, put in Cookie file the file "
           "`signet/.cookie` inside the folder it was started with (its `-datadir`), or the file its "
           "`-rpccookiefile` names, then press Connect. A Bitcoin Core started with `-rpcpassword` writes no cookie "
           "file, and Refugium signs in with the cookie file only in this version.")
U1A_HEAD = "Refugium cannot reach Bitcoin Core: it cannot read the cookie file <path> (<the error's text, as the system gives it>)."
CONNECTED = "Connected to Bitcoin Core <major>.<minor> on signet, synced to block <blocks>."
FIRST_RUN = ("Refugium needs your Bitcoin Core node, running on signet on this computer. It did not find the "
             "node's cookie file where Bitcoin Core keeps it by default.")
TEXT_QUOTES = [U1A_FOLDER.strip(), U1A_PERM.strip(), U1A_OTHER.strip(), U1_TEXT, U1A_HEAD, CONNECTED, FIRST_RUN,
               "refugium cookie paths 1", "Cookie files that worked before:", "Use this file", "Network: signet",
               "Show details", "Hide details", "Continue to the start screen", "Continue to Create a setup",
               "Continue to Open a setup from its plates", "Continue to Balance", "Continue to Receive",
               "Continue to Send", "Not used until you press Connect.", "M5 12l5 5 9-10"]


def m_cookie(kind, is_dir, mutant=None):
    """U1 or U1a's ending for a read error (kind) at a path that is a folder or not."""
    if mutant == "kind-first":
        if kind == "NotFound":
            return "U1"
        if kind == "PermissionDenied":
            return "permission"
        return "folder" if is_dir else "other"
    if mutant == "one-ending":
        return "U1" if kind == "NotFound" else "permission"
    if mutant == "all-u1":
        return "U1"
    if kind == "NotFound":
        return "U1"
    if is_dir:
        return "folder"
    if kind == "PermissionDenied":
        return "permission"
    return "other"


def m_remember(lst, p, mutant=None):
    breaks = ("\n", "\\xff") if mutant == "lf-only-break" else ("\n", "\r", "\\xff")
    if any(b in p for b in breaks):
        return list(lst) if mutant != "no-skip" else [p] + [x for x in lst if x != p]
    if mutant == "append":
        return [x for x in lst if x != p] + [p]
    if mutant == "no-dedupe":
        return [p] + list(lst)
    return [p] + [x for x in lst if x != p]


FIRST_LINE = "refugium cookie paths 1"


def m_file(op, arg, mutant=None):
    """D24-E32 (3): `remembered::parse` on bytes, or `render` on paths."""
    if op == "render":
        if mutant == "no-final-lf":
            return "\n".join([FIRST_LINE] + list(arg))
        return "".join(f"{x}\n" for x in [FIRST_LINE] + list(arg))
    if mutant == "skip-bad-line":
        raw = [l.decode("utf-8", "strict") for l in arg.split(b"\n") if _utf8(l)]
        text = "\n".join(raw)
    else:
        try:
            text = arg.decode("utf-8")
        except UnicodeDecodeError:
            return []
    lines = text.split("\n")
    if text.endswith("\n"):
        lines = lines[:-1]
    elif mutant == "need-final-lf":
        lines = lines[:-1]
    if mutant != "lf-only":
        lines = [l[:-1] if l.endswith("\r") else l for l in lines]
    if not lines or lines[0] != FIRST_LINE:
        return []
    out = []
    for l in lines[1:]:
        if l == "" and mutant != "keep-blank":
            continue
        if "\r" in l and mutant != "keep-cr-line":
            continue
        if l in out and mutant != "keep-dupes":
            continue
        out.append(l)
    return out


def _utf8(b):
    try:
        b.decode("utf-8")
        return True
    except UnicodeDecodeError:
        return False


def m_default(remembered, exists, system_first, system_rule, mutant=None):
    if mutant == "system-first":
        for s in system_first:
            if s in exists:
                return s
        for r in remembered:
            if r in exists:
                return r
        return remembered[0] if remembered else system_rule
    if mutant == "ignore-existence":
        if remembered:
            return remembered[0]
    if mutant == "no-remembered-fallback":
        for r in remembered:
            if r in exists:
                return r
        for s in system_first:
            if s in exists:
                return s
        return system_rule
    for r in remembered:
        if r in exists:
            return r
    for s in system_first:
        if s in exists:
            return s
    if remembered:
        return remembered[0]
    return system_rule


def group(n):
    s = str(n)
    out = ""
    for i, c in enumerate(s):
        if i and (len(s) - i) % 3 == 0:
            out += ","
        out += c
    return out


def m_connected(version, connect_blocks, session_blocks, mutant=None):
    if mutant == "raw-version":
        v = str(version)
    elif mutant == "minor-from-last-digits":
        v = f"{version // 10000}.{version % 100}"
    else:
        v = f"{version // 10000}.{(version // 100) % 100}"
    b = session_blocks if mutant == "session-tip" else connect_blocks
    b = str(b) if mutant == "no-separators" else group(b)
    return f"Connected to Bitcoin Core {v} on signet, synced to block {b}."


CONT = {"Start": "Continue to the start screen", "CreateSetup": "Continue to Create a setup",
        "Restore": "Continue to Open a setup from its plates", "Balance": "Continue to Balance",
        "RoundReceive": "Continue to Receive", "Send": "Continue to Send"}


def m_continue(opened_from, mutant=None):
    if mutant == "always-start":
        return CONT["Start"]
    return CONT.get(opened_from, CONT["Start"])


def m_reopen(seq, mutant=None):
    """D24-E32 (1): the place after navigating, from the start screen, to each route of seq."""
    route, place = "Start", None
    for r in seq:
        if r == "Node":
            if route != "Node":
                place = route
            elif mutant == "reset-on-reopen":
                place = "Other"
        route = r
    return CONT.get(place, CONT["Start"])


def m_bar(route, restore_step, retry_state, mutant=None):
    """What the status bar shows: 'name' or 'name+text+retry'."""
    if not retry_state:
        return "name"
    if mutant == "route-only":
        hide = route in ("Node", "Restore")
    elif mutant == "node-only":
        hide = route == "Node"
    elif mutant == "draft":
        hide = False
    else:
        hide = route == "Node" or (route == "Restore" and restore_step == 1)
    return "name" if hide else "name+text+retry"


def m_save(lst, p, synced, mutant=None):
    """The list after a Connect at path p, and whether the controller saves it
    (AfterConnect.save_remembered; review r1 I-6)."""
    if not synced and mutant != "every-connect":
        return (list(lst), False)
    new = [p] + [x for x in lst if x != p]
    if mutant == "save-on-change":
        return (new, new != list(lst))
    return (new, True)


def m_first_run(remembered_at_start, startup_reason, mutant=None):
    if mutant == "any-not-reachable":
        return not remembered_at_start and startup_reason is not None
    if mutant == "ignore-remembered":
        return startup_reason == "U1"
    return not remembered_at_start and startup_reason == "U1"


MUTANT_ROWS = [
    # (row, model, cases [(args, expected)], mutants, plan values that must occur in the row)
    ("cookie_read_failure_kinds", m_cookie,
     [(("NotFound", False), "U1"), (("IsADirectory", True), "folder"), (("PermissionDenied", True), "folder"),
      (("PermissionDenied", False), "permission"), (("InvalidData", False), "other")],
     ["kind-first", "one-ending", "all-u1"],
     ["NotFound", "IsADirectory", "PermissionDenied", "InvalidData", "from_raw_os_error(13)",
      "#[cfg(unix)]", "from_raw_os_error(5)"]),
    ("node_remembers_on_synced", m_save,
     [((["/a"], "/b", True), (["/b", "/a"], True)), ((["/b", "/a"], "/c", False), (["/b", "/a"], False)),
      ((["/b", "/a"], "/a", True), (["/a", "/b"], True)), ((["/a", "/b"], "/a", True), (["/a", "/b"], True))],
     ["every-connect", "save-on-change"],
     ["save_remembered", "/a while /a is at the top", "giving Node not reachable (U2)"]),
    ("remember_moves_to_top", m_remember,
     [((["/a", "/b", "/c"], "/b"), ["/b", "/a", "/c"]), ((["/b", "/a", "/c"], "/d"), ["/d", "/b", "/a", "/c"])],
     ["append", "no-dedupe"], ["/a", "/b", "/c", "/d"]),
    ("remember_skips_unrememberable", m_remember,
     [((["/a"], "/x\ny"), ["/a"]), ((["/a"], "/x\ry"), ["/a"]), ((["/a"], "/x\\xff"), ["/a"])],
     ["no-skip", "lf-only-break"], ["0xff", "/x\\ry"]),
    ("remembered_file_details", m_file,
     [(("parse", b"refugium cookie paths 1\r\n/a\r\n\r\n/b\r\n/a\r\n/x\ry\r\n/c"), ["/a", "/b", "/c"]),
      (("parse", b"refugium cookie paths 1\n/a\n/\xff\n"), []),
      (("render", ["/a", "/b"]), "refugium cookie paths 1\n/a\n/b\n"),
      (("parse", b"refugium cookie paths 1\r\n/a\r\n/b\r\n"), ["/a", "/b"])],
     ["lf-only", "keep-blank", "keep-dupes", "keep-cr-line", "need-final-lf", "skip-bad-line", "no-final-lf"],
     ["1\\r\\n/a\\r\\n\\r\\n/b\\r\\n/a\\r\\n/x\\ry\\r\\n/c", "/a\\n/\\xff\\n",
      "refugium cookie paths 1\\n/a\\n/b\\n", "1\\r\\n/a\\r\\n/b\\r\\n"]),
    ("default_prefers_remembered_existing", m_default,
     [((["/r1", "/r2"], {"/r2", "/s"}, ["/s"], "/s"), "/r2"),
      ((["/r1", "/r2"], {"/s"}, ["/s"], "/s"), "/s"),
      ((["/r1", "/r2"], set(), ["/s"], "/s"), "/r1"),
      (([], set(), ["/s"], "/s"), "/s")],
     ["system-first", "ignore-existence", "no-remembered-fallback"], ["/r1", "/r2"]),
    ("connected_line_text", m_connected,
     [((310100, 327410, 327411), "Connected to Bitcoin Core 31.1 on signet, synced to block 327,410."),
      ((260000, 999, 999), "Connected to Bitcoin Core 26.0 on signet, synced to block 999."),
      ((290100, 1234567, 1234567), "Connected to Bitcoin Core 29.1 on signet, synced to block 1,234,567.")],
     ["raw-version", "minor-from-last-digits", "session-tip", "no-separators"],
     ["310100", "327,410", "327,411", "1,234,567", "290100"]),
    ("continue_place_labels", m_continue,
     [(("Start",), CONT["Start"]), (("CreateSetup",), CONT["CreateSetup"]), (("Restore",), CONT["Restore"]),
      (("Balance",), CONT["Balance"]), (("RoundReceive",), CONT["RoundReceive"]), (("Send",), CONT["Send"]),
      (("OpenFromPlates",), CONT["Start"])],
     ["always-start"], ["OpenFromPlates"]),
    ("continue_place_kept_when_node_reopens", m_reopen,
     [((["CreateSetup", "Node", "Node"],), CONT["CreateSetup"]), ((["Restore", "Node", "Node"],), CONT["Restore"]),
      ((["Node", "Node"],), CONT["Start"])],
     ["reset-on-reopen"], ["CreateSetup", "connect_ended", "from Start, Node, Node"]),
    ("status_bar_name_only_on_node_form", m_bar,
     [(("Node", 0, True), "name"), (("Restore", 1, True), "name"), (("Restore", 2, True), "name+text+retry"),
      (("Start", 0, True), "name+text+retry"), (("CreateSetup", 4, True), "name+text+retry"),
      (("Balance", 0, True), "name+text+retry"), (("Node", 0, False), "name")],
     ["route-only", "node-only", "draft"], ["Restore step 2", "Restore step 1", "Wrong network"]),
    ("first_run_line_rule", m_first_run,
     [((False, "U1"), True), ((False, "U1a"), False), ((False, "U2"), False), ((True, "U1"), False),
      ((False, None), False)],
     ["any-not-reachable", "ignore-remembered"], ["U1a", "U2"]),
]


def check_mutants(o, plan_text):
    rows = dict(plan_rows(plan_text))
    for name, model, cases, mutants, values in MUTANT_ROWS:
        line = rows.get(name)
        if line is None:
            o.bad(f"mutants: {name} is not a RED row of the plan")
            continue
        right = all(model(*a) == want for a, want in cases)
        if not right:
            o.bad(f"mutants: {name}: the right model does not give the row's values")
            continue
        for m in mutants:
            if m not in line:
                o.bad(f"mutants: {name}: the row's Catches cell does not name mutant {m!r}")
            caught = [a for a, want in cases if model(*a, mutant=m) != want]
            if caught:
                o.ok(f"mutants: {name}: mutant {m} fails the row's values (e.g. {caught[0]!r})")
            else:
                o.bad(f"mutants: {name}: mutant {m} passes every value: the row cannot catch it")
        for v in values:
            if v not in line:
                o.bad(f"mutants: {name}: value {v!r} the model uses is not in the row")


BUILD_MUTANTS = re.compile(r"^Build mutants \((S\d[a-z]?) GREEN\):(.*?)(?=^Filter: )", re.M | re.S)
GUARDS = re.compile(r"^Guard rows \(review r1 I-7\):(.*?)(?=\n\n)", re.M | re.S)


def check_screen_mutants(o, plan_text):
    """Every step with a "Build mutants" list names each of its RED rows (those not
    marked rewritten) in that list, so every screen row has a wrong build the GREEN
    shows failing it (review r1 I-7); every guard row is a RED row of its step."""
    bad = 0
    seen = 0
    for step, body in step_sections(plan_text):
        m = BUILD_MUTANTS.search(body)
        if not m:
            continue
        seen += 1
        text = m.group(2).split("\nGuard rows ")[0]
        rows = [(n, line) for n, line in plan_rows(body)]
        names = {n for n, _ in rows}
        for n, line in rows:
            if "rewritten" in line:
                continue
            if f"`{n}`" not in text:
                o.bad(f"screen mutants: {step}: row {n} is named by no Build mutant")
                bad += 1
        g = GUARDS.search(m.group(2))
        if g:
            for n in re.findall(r"`([a-z][a-z0-9_]*)`", g.group(1)):
                if n not in names:
                    o.bad(f"screen mutants: {step}: guard row {n} is not a RED row of the step")
                    bad += 1
    if not seen:
        o.bad("screen mutants: no step has a Build mutants list")
    elif not bad:
        o.ok(f"screen mutants: every RED row of the {seen} steps with Build mutants is named by one")


def cells(line):
    """A table row's cells, split at the "|" outside backticks."""
    out, cur, code = [], "", False
    for ch in line.strip()[1:-1]:
        if ch == "`":
            code = not code
        if ch == "|" and not code:
            out.append(cur.strip())
            cur = ""
        else:
            cur += ch
    out.append(cur.strip())
    return out


def catches_items(cell):
    """A Catches cell's items: split at the ";" outside parentheses and backticks."""
    out, cur, depth, code = [], "", 0, False
    for ch in cell:
        if ch == "`":
            code = not code
        if not code and ch == "(":
            depth += 1
        elif not code and ch == ")":
            depth = max(0, depth - 1)
        if ch == ";" and depth == 0 and not code:
            out.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur.strip())
    return out


def check_witnesses(o, root, plan_text, wit):
    path = os.path.join(root, wit)
    if not os.path.exists(path):
        o.bad(f"witnesses: no witness map {wit}")
        return
    lines = []
    for n, line in enumerate(read(root, wit).split("\n"), 1):
        if not line.strip() or line.startswith("#"):
            continue
        f = line.split("\t")
        if len(f) != 4:
            o.bad(f"witnesses: map line {n} has {len(f)} fields, not 4")
            continue
        lines.append((n, *[norm(x) for x in f]))
    models = {r[0]: r[3] for r in MUTANT_ROWS}
    steps = {}
    for step, body in step_sections(plan_text):
        m = BUILD_MUTANTS.search(body)
        build = norm(m.group(2).split("\nGuard rows ")[0]) if m else ""
        steps[step] = (build, [(r, cells(line)) for r, line in plan_rows(body)])
    bad = 0
    for n, step, row, mutant, state in lines:
        if step not in steps:
            o.bad(f"witnesses: map line {n}: no step {step}")
            bad += 1
            continue
        build, rows = steps[step]
        found = [c for r, c in rows if r == row]
        if not found:
            o.bad(f"witnesses: map line {n}: {row} is not a RED row of {step}")
            bad += 1
            continue
        if not any(mutant in norm(c[3]) for c in found) and mutant not in build:
            o.bad(f"witnesses: map line {n}: {step} {row}: mutant {mutant[:60]!r} is in neither its Catches cell nor the step's Build mutants")
            bad += 1
        if not any(state in norm(c[2]) for c in found):
            o.bad(f"witnesses: map line {n}: {step} {row}: state {state[:70]!r} is not in the row's Expected")
            bad += 1
    items = 0
    for step, (build, rows) in steps.items():
        for row, c in rows:
            mine = [x for x in lines if x[1] == step and x[2] == row]
            for item in catches_items(c[3]):
                items += 1
                if any(f"({t})" in item for t in models.get(row, [])):
                    continue
                if not any(x[3] in norm(item) for x in mine):
                    o.bad(f"witnesses: {step} {row}: Catches item {item[:70]!r} has no witness line")
                    bad += 1
            k = build.count(f"`{row}`")
            have = sum(1 for x in mine if x[3] in build and x[3] not in norm(c[3]))
            if have < k:
                o.bad(f"witnesses: {step} {row}: named {k} times in Build mutants, {have} witness lines from them")
                bad += 1
    if not bad:
        o.ok(f"witnesses: {len(lines)} map lines anchored in their rows; all {items} Catches items and every Build mutant witnessed")


def check_quotes(o, root, plan_text):
    spec = norm(read(root, UI))
    plan_text = norm(plan_text)
    bad = [q for q in TEXT_QUOTES if norm(q) not in spec]
    for q in bad:
        o.bad(f"quotes: not in the UI spec verbatim: {q[:80]!r}")
    unplanned = [q for q in TEXT_QUOTES if norm(q) not in plan_text]
    for q in unplanned:
        o.bad(f"quotes: the plan does not quote {q[:80]!r}")
    if not bad and not unplanned:
        o.ok(f"quotes: {len(TEXT_QUOTES)} texts occur verbatim in the spec and in the plan")


def check_e32(o, root, plan_text):
    spec = read(root, UI)
    i = spec.find("**Walk-2 PR 1's open points: erratum D24-E32**")
    j = spec.find("**Build impact (walk-2 PR 1)**", i)
    if i < 0 or j < 0:
        o.bad("e32: the spec header has no erratum D24-E32 before 'Build impact (walk-2 PR 1)'")
        return
    items = {int(n) for n in re.findall(r"^> (?:D24-E32 )?\((\d+)\)", spec[i:j], re.M)}
    want = set(range(1, 21))
    if items != want:
        o.bad(f"e32: the spec's D24-E32 holds items {sorted(items)}, not 1 to 20")
    else:
        o.ok("e32: the spec's D24-E32 holds items (1) to (20)")
    cited = {int(n) for n in re.findall(r"D24-E32 \((\d+)\)", plan_text)}
    cited |= {int(n) for a, b in re.findall(r"D24-E32 \((\d+)\) to \((\d+)\)", plan_text)
              for n in range(int(a), int(b) + 1)}
    stray = sorted(cited - items)
    for n in stray:
        o.bad(f"e32: the plan cites D24-E32 ({n}), which the spec's D24-E32 does not hold")
    if not stray:
        o.ok(f"e32: every one of the {len(cited)} D24-E32 items the plan cites is in the spec")
    sec = section(plan_text, "## Open points, decided by D24-E32") or ""
    miss = [n for n in list(range(1, 8)) + [18, 19, 20] if f"**OP-{n}**" not in sec]
    nomap = [n for n in list(range(1, 7)) + [19, 20] if not re.search(rf"\*\*OP-{n}\*\* → D24-E32 \({n}\)", sec)]
    if "**OP-7** to **OP-18** → D24-E32 (7) to (18)" not in sec:
        nomap.append("7 to 18")
    if miss or nomap:
        o.bad(f"e32: the plan's 'Open points, decided by D24-E32' lacks OP {miss} or their items {nomap}")
    else:
        o.ok("e32: the plan's open points OP-1 to OP-20 each name their D24-E32 item")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("mode", choices=["check", "sentences", "filters"])
    ap.add_argument("--root", default=".")
    ap.add_argument("--plan", default=PLAN)
    ap.add_argument("--tsv", default=TSV)
    ap.add_argument("--wit", default=WIT)
    a = ap.parse_args()
    if a.mode == "sentences":
        sents, errs = covered_sentences(a.root)
        for e in errs:
            print("ERROR", e)
        for f, s in sents:
            print(f"{'UI' if f == UI else 'FW'}\t{s}")
        return 1 if errs else 0
    plan_text = read(a.root, a.plan)
    if a.mode == "filters":
        for step, sel, expr, count, rows, now in filters(a.root, plan_text):
            if expr is not None:
                print(f"{step}\t{sel}\t{expr}\t{len(now)}")
        return 0
    o = Out()
    check_coverage(o, a.root, plan_text, a.tsv)
    check_impact(o, a.root, plan_text)
    check_provisional(o, plan_text)
    check_existing(o, a.root, plan_text)
    check_inventory(o, a.root, plan_text)
    check_names(o, a.root, plan_text)
    check_filters(o, a.root, plan_text)
    check_mutants(o, plan_text)
    check_screen_mutants(o, plan_text)
    check_witnesses(o, a.root, plan_text, a.wit)
    check_quotes(o, a.root, plan_text)
    check_e32(o, a.root, plan_text)
    print(f"plan-walk2-pr1-check: {o.passes} passed, {o.fails} failed")
    return 1 if o.fails else 0


if __name__ == "__main__":
    sys.exit(main())
