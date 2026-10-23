#!/usr/bin/env python3
"""The static checks of the walk-2 PR 3 plan (scripts/plan-gate-walk2-pr3.sh runs it).

Standard library only. From the repo root:

  python3 scripts/plan-walk2-pr3-check.py check [--plan P] [--tsv T] [--wit W] [--root R]
  python3 scripts/plan-walk2-pr3-check.py sentences     (prints the covered sentences)
  python3 scripts/plan-walk2-pr3-check.py filters       (each step's filter, for the gate)

`check` runs, each printing PASS or FAIL lines, and exits 1 on any FAIL:

  coverage   every sentence of the spec regions the plan covers (REGIONS below; a table
             row is one sentence, and each of its cells longer than 60 characters adds
             its own) holds a quote of the coverage map (design/PLAN_walk2_pr3-coverage.tsv);
             every quote occurs in its spec file; every target is a RED row of the
             plan, or an owner tag (R-n, OP-n, not-this-plan: <owner>, rationale, header,
             provisional, existing:<test in the tree>); every RED row is named by a line.
  impact     the spec header's "Build impact (walk-2 PR 3)" items 1 to 12 each have a
             closure row naming a step the plan defines, whose GREEN commit closes it.
  provisional  P-7b, P-14 to P-17, P-18d, P-20 and P-22 to P-24 each have a row, and the
             spec header's PR 3 list is the one the plan read.
  existing   the greps of "Existing tests it contradicts" re-run on the tree: every
             hit's file is a row of that table, with the table's hit count.
  names      every RED row is a Rust identifier; a row named again in a later step says
             "rewritten"; a row that is a test in the tree says "rewritten", and one that
             says "rewritten" is a test in the tree.
  filters    each step's Filter line names exactly its tables' rows, with their count.
  mutants    for the rows whose rule is a pure function, a model of the rule and of each
             wrong implementation the row's Catches cell names (its tag in parentheses),
             run on the row's values: the right model gives the row's Expected, every
             mutant gives something else; each value the model uses occurs in the row.
  screen mutants  every RED row (not marked rewritten) of a step with a "Build
             mutants" list is named in that list.
  witnesses  every line of the witness map (design/PLAN_walk2_pr3-witnesses.tsv: step,
             row, mutant, state) names a RED row of its step, its mutant is a fragment of
             that row's Catches cell or of the step's "Build mutants" text, its state a
             fragment of the row's Expected cell; every Catches item holds a witness
             line's mutant or a modelled tag; a row named k times in a step's "Build
             mutants" text has at least k witness lines from that text.
  quotes     every text the plan quotes as a spec text (TEXT_QUOTES) occurs in the spec
             and in the plan verbatim.
  readings   R-1 cites walk2-pr3-spec-r1-deferred-minors M-4 with its fix ("by the kit's
             token"); every R-n cited is defined.
  e34        erratum D24-E34 decides OP-1 to OP-9: the spec's header holds its items (1)
             to (9), each "(OP-n" and marked [D24-E34 (n)] once in the spec's text; each
             item has a PROVISIONAL row; "Open points, decided by D24-E34" maps OP-n to
             item (n), the steps that build it (each citing the item in its opening
             paragraph) and its RED rows (each row's line citing the item); every item the
             plan cites exists and every OP cited is mapped; FOLLOWUPS
             `walk2-fix-provisional` holds the nine lines "OP-n [PR 3, D24-E34 (n)" and
             `walk2-pr3-spec-r2-deferred-minors` the line closing N-1 by D24-E34; every item of FOLLOWUPS
             `walk2-pr3-spec-r1-deferred-minors` and `walk2-pr3-spec-r2-deferred-minors`
             (M-n, N-n, the ungraded concern) is placed: a reading, an open point, or the
             "Deferred minors not adopted" paragraph; it needs --followups <path>, and
             without it the part fails.
  fonts      every character of every new text the plan builds (FONT_TEXTS: the spec's
             texts, in the face their role uses) is in that shipped face's cmap, the card
             mark of D24-E34 (2) ("◊") in Cinzel 700 included, and the concept's U+25C8 is
             in no shipped face and not in the spec (`--card-mark <c>` checks another
             mark: the gate's red proof); and every character of mr's Minted, kit and path-call text
             (the example's runs) is in Plex Mono after `for_mono`'s substitution, and in
             Plex Sans for the warning lines shown in amber.
  facts      the mr runs the rows quote (mr on PATH, built at 922027fe): the path call's
             panel lines, the five refusal rows' lines, the placeholder words of the
             example's Minted text (the row's 12 lines), the example's and the executor
             run's kit cards (count lines, totals, notes' later lines, other lines), the
             classic run's warnings, no "Δ" in any kit, checklist or other plate line (R-5); the
             tile text's contrast (#1D2A3C on each gradient
             end, 5.8:1 or more) and the tag's (`heir` on `panel`).

Not covered (a reviewer's): whether a row's Expected is what the spec means, beyond the
quoted texts and the modelled rules; whether a witness line's state truly shows its
mutant's element; layout values, which only the build measures; whether a screen row can
fail (the build mutants at each GREEN show that); whether D24-E34's decisions are the right
ones (PROVISIONAL owed-to-brian).
"""

import argparse
import os
import re
import shutil
import struct
import subprocess
import sys

UI = "design/SPEC_ui_refugium_wallet.md"
FW = "design/SPEC_framework_slint.md"
PLAN = "design/PLAN_walk2_pr3.md"
TSV = "design/PLAN_walk2_pr3-coverage.tsv"
WIT = "design/PLAN_walk2_pr3-witnesses.tsv"

# (file, first line starts with (or holds), a line at or after it holding): inclusive line
# ranges whose sentences the plan must cover. The anchors are text, not line numbers, so a
# spec edit elsewhere does not move them; an anchor that is missing fails the check.
REGIONS = [
    (UI, "**Showing an `Outcome`** (every call", "- any other code: as 2."),
    (UI, "**\"Show details\"** [D24-E20]", "what it holds (steps 1, 3, 4 and 5)."),
    (UI, "**Create's legend lines** [D24-E29]", "`--set-id` and `--seeds`; run 2026-10-22.)"),
    (UI, "| Section and card title (a heading inside a page", "| Section and card title (a heading inside a page"),
    (UI, "Create step 5's \"<token>: <name>\" lines are gone; each kit card names its", "token (§8.3 \"What step 5 shows\") [D24-E28]."),
    (UI, "library (§4.1). This round's Create screens (§8.3) may add", "main content, unreadable as an answer (W-6, W-21, W-26, W-41)."),
    (UI, "can be pressed again, [D24-E2]); on step 5, \"Save as text file…\"", "\"Keep a copy\" (its dialog, replace question and gate) [D24-E28]."),
    (UI, "Mint's gate (\"Gating this round\", below); step 5, Save's", "Mint's gate (\"Gating this round\", below); step 5, Save's"),
    (UI, "last, its heir-1 line. mr's description of the", "order, joined by line breaks [D24-E33 (7), D24-E20]."),
    (UI, "**Step 1's details** [D24-E20]", "of these lines is a selectable block (§5.5: preset descriptions and hints, [D24-E32 (11)])."),
    (UI, "**Minted's seat lines** (step 4).", "\"To do before the first deposit\" (\"What step 4 shows from the `Outcome`\", below) [D24-E27]."),
    (UI, "while step 3 waits for the node, or shows another result", "at step 3, since no Mint ran [D24-E20]."),
    (UI, "**Other Refugium cards** [D24-E24]", "for a Mint). They stand last on"),
    (UI, "**The summary before Mint** [D24-E25]", "\"Show details\") [D24-E25] (walk-2 PR 3 review r1 I-3)."),
    (UI, "**First-word checks** [D24-E25]", "cannot see your"),
    (UI, "**Tokens, not names.**", "lines above the kits are gone [D24-E28]."),
    (UI, "- Code 0 with a card (`Some(MintedCard)`)", "  saved [D24-E2]."),
    (UI, "**What step 5 shows** [D24-E28]", "No line mr printed is reworded; \"Kept at\" of §8 step 5 is not shown this round."),
    (UI, "stay, and \"Save as text file…\" (step 4's and step 5's [D24-E28])", "under is unticked; ticking it again enables Save"),
    (UI, "| 2 | ticks a letter that is not their seed's block", "| 2 | ticks a letter that is not their seed's block"),
    (UI, "| 4 | runs a command from the Minted text as printed", "| 5 | asks what one person gets |"),
    (FW, "| §5.5 keyboard operation, focus ring", "| §5.5 keyboard operation, focus ring"),
]

# In region lines that hold more than the plan's part, only the part from the first marker
# to the second counts.
CLIP = {
    "Create step 5's \"<token>: <name>\" lines are gone; each kit card names its":
        ("Create step 5's \"<token>: <name>\" lines are gone", "[D24-E28]."),
    "library (§4.1). This round's Create screens (§8.3) may add": ("This round's Create screens", "W-41)."),
    "can be pressed again, [D24-E2]); on step 5, \"Save as text file…\"": ("on step 5, \"Save as text file…\"", "[D24-E28]."),
    "Mint's gate (\"Gating this round\", below); step 5, Save's": ("step 5, Save's", "[D24-E28]."),
    "last, its heir-1 line. mr's description of the": ("mr's description of the preset is no longer on the card", "[D24-E33 (7), D24-E20]."),
    "while step 3 waits for the node, or shows another result":
        ("while step 3 waits for the node, or shows another result", "since no Mint ran [D24-E20]."),
    "**Other Refugium cards** [D24-E24]": ("Below step 3's \"Show details\"", "for a Mint)."),
    "**First-word checks** [D24-E25]": ("Step 4 shows, after \"What Mint makes\"", "[D24-E25], the text"),
    "**Tokens, not names.**": ("Each kit card of step 5", "[D24-E28]."),
    "stay, and \"Save as text file…\" (step 4's and step 5's [D24-E28])":
        ("\"Save as text file…\" (step 4's and step 5's [D24-E28])", "minted under is unticked;"),
    "| §5.5 keyboard operation, focus ring":
        ("**Selectable text** (UI §5.5 [D24-E30]) is a read-only `TextInput`", "would be a Tab stop per line (walk 1 I-1);"),
}

ROW_NAME = re.compile(r"^\|\s*`([a-z][a-z0-9_]*)`\s*\|")
def read(root, path):
    with open(os.path.join(root, path), encoding="utf-8") as f:
        return f.read()


def norm(s):
    return re.sub(r"\s+", " ", s).strip()


def region_text(root, region):
    """The region's text: a list of blocks, ("row", text) for a table row (its cells
    joined by " | ", the borders dropped) and ("prose", text) for the lines between
    rows, whitespace-normalised. A clipped region is one prose block."""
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
    part = lines[start : end + 1]
    clip = CLIP.get(first)
    if clip:
        text = norm(" ".join(part))
        a, b = clip
        i = text.find(a)
        j = text.find(b, i if i >= 0 else 0)
        if i < 0 or j < 0:
            return None, f"clip markers not found in region {first!r}"
        return [("prose", text[i : j + len(b)])], None
    blocks, prose = [], []
    for l in part:
        t = l.lstrip("> ").strip()
        if t.startswith("|"):
            if prose:
                blocks.append(("prose", norm(" ".join(prose))))
                prose = []
            cells = [c.strip() for c in t.strip("|").split(" | ")]
            if set(t) <= set("-:| "):
                continue
            blocks.append(("row", " | ".join(cells)))
        else:
            prose.append(l)
    if prose:
        blocks.append(("prose", norm(" ".join(prose))))
    return blocks, None


SPLIT = re.compile(r"(?<=[.!?])\s+(?=[A-Z\"“(`*])|(?<=[.!?][\")])\s+(?=[A-Z\"“(`*])|(?<=\.\))\s+(?=[A-Z])")
# Abbreviations and numbers that end in "." but end no sentence.
NOSPLIT = ("e.g.", "i.e.", "U1.", "v31.1", "v28.0", "v29.0", "v26.0", "v27.0", "§4.1.1.", "about Oct 2042\"", "M5 12l5 5 9-10`.")


def prose_sentences(text):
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


def sentences(blocks):
    """A table row is one sentence (the whole row: its rule), and each of its cells
    after the first that is longer than 60 characters adds its own sentences."""
    out = []
    for kind, text in blocks:
        if kind == "prose":
            out.extend(prose_sentences(text))
            continue
        out.append(text)
        for c in text.split(" | ")[1:]:
            if len(c) > 60:
                out.extend(prose_sentences(c))
    return out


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
    tag = re.compile(r"^(R-\d+|OP-\d+|not-this-plan: .+|rationale|header|provisional|existing:[a-z0-9_]+)$")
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
                if t[:2] in ("R-", "OP") and f"**{t}**" not in plan_text:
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
    i = spec.find("**Build impact (walk-2 PR 3)**")
    if i < 0:
        o.bad("impact: the spec header has no 'Build impact (walk-2 PR 3)' list")
        return
    body = spec[i : spec.find("\n> The fold table", i)]
    items = re.findall(r"^> (\d+)\. (D24-E\d+)", body, re.M)
    if [n for n, _ in items] != [str(k) for k in range(1, 13)]:
        o.bad(f"impact: the spec's items are {[n for n, _ in items]}, not 1 to 12")
    sec = section(plan_text, "## Build impact closure")
    if sec is None:
        o.bad("impact: the plan has no '## Build impact closure' section")
        return
    steps = set(re.findall(r"^### (S\d+[a-z]?)\. ", plan_text, re.M))
    bad = 0
    for n, e in items:
        m = re.search(rf"^\| {n} \| {e}[^|]*\| [^|]+\| (S\d+[a-z]?) \|", sec, re.M)
        if not m:
            o.bad(f"impact: item {n} ({e}) has no closure row")
            bad += 1
        elif m.group(1) not in steps:
            o.bad(f"impact: item {n} closes in {m.group(1)}, which the plan does not define")
            bad += 1
        else:
            body = dict(step_sections(plan_text)).get(m.group(1), "")
            if not re.search(rf"closes build\s+impact\s[^.]*\b{n}\b", body):
                o.bad(f"impact: {m.group(1)}'s GREEN commit message does not close item {n}")
                bad += 1
    if not bad:
        o.ok(f"impact: items 1 to 12 each close in their step's GREEN commit (steps {sorted(steps)})")


PROVISIONAL = ["P-7b", "P-14", "P-15", "P-16", "P-17", "P-18d", "P-20", "P-22", "P-23", "P-24"]


def check_provisional(o, root, plan_text):
    sec = section(plan_text, "## PROVISIONAL items")
    if sec is None:
        o.bad("provisional: no '## PROVISIONAL items' section")
        return
    miss = [p for p in PROVISIONAL if not re.search(rf"^\| {p} \|", sec, re.M)]
    spec = norm(re.sub(r"^> ?", "", read(root, UI), flags=re.M))
    head = spec[spec.find("**Signet walk 2, PR 3 (plain summaries)"):]
    m = re.search(r"items (P-7b, [^)]*?)(?:;|\))", head)
    listed = m.group(1) if m else ""
    if miss:
        o.bad(f"provisional: no row for {miss}")
    elif "P-7b, P-14 to P-17, P-18d, P-20 and P-22 to P-24" not in listed:
        o.bad(f"provisional: the spec header's PR 3 items read {listed!r}, not the plan's list")
    else:
        o.ok(f"provisional: {', '.join(PROVISIONAL)} each have a row (the spec header lists {listed})")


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


STEP = re.compile(r"^### (S\d+[a-z]?)\. ", re.M)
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

L_KEYS = "`--keys` is the field Plates and key records."
L_SC = "`--seat-check` is the field Seat checks."
L_DG = "`--digest` is the field Card digest."
L_SID = "`--set-id`: this version does not ask for it."
L_SEEDS = ("`--seeds`: Refugium never takes a seed on this computer (D13); give the seat's mk1 plate or "
           "key record instead.")
L_REPAIR = "`mr repair`: not part of this version: re-read the string from the steel and type it again."
L_KEYS_C = "`--keys` is the Key record field of each seat at step 3."
L_SC_C = "`--seat-check`: Create does not ask for it."
L_DG_C = "`--digest`: Create does not ask for it."
L_KEYS_M = "`--keys` (in the kit notes): the mk1 plates or key records each holder gives `mr` at their own kit."
L_SC_M = "`--seat-check` (in the kit notes): the seat-check values each holder's kit notes give."
L_DG_M = "`--digest` (in the kit notes): this card's digest, shown above as Card digest."
L_SID_M = "`--set-id` (in the kit notes): this card's set id, shown above as Set id."
L_SEEDS_M = ("`--seeds` (in the kit notes): a check each holder runs with `mr` and their own seed on their "
             "own offline computer. Refugium does not run it and cannot (D13). It must pass before the first deposit.")
FLAGS = ["--keys", "--seat-check", "--digest", "--set-id", "--seeds", "mr repair"]
ALL6 = "--keys --seat-check --digest --set-id --seeds mr repair"


def m_legend(ctx, text, mutant=None):
    """§4.1.1 "Create's legend lines" [D24-E29] (Default's lines as the fixed list)."""
    lines = {
        "Default": [L_KEYS, L_SC, L_DG, L_SID, L_SEEDS, L_REPAIR],
        "Create": [L_KEYS_C, L_SC_C, L_DG_C, L_SID, L_SEEDS, L_REPAIR],
        "Minted": [L_KEYS_M, L_SC_M, L_DG_M, L_SID_M, L_SEEDS_M, L_REPAIR],
    }[ctx][:]
    if ctx == "Create":
        if mutant == "create-as-default":
            lines[0] = L_KEYS
        if mutant == "create-seat-check-default":
            lines[1] = L_SC
        if mutant == "create-seeds-minted":
            lines[4] = L_SEEDS_M
    if ctx == "Minted":
        if mutant == "minted-keys-default":
            lines[0] = L_KEYS
        if mutant == "minted-set-id-default":
            lines[3] = L_SID
        if mutant == "minted-digest-create":
            lines[2] = L_DG_C
    return [l for f, l in zip(FLAGS, lines) if f in text]


DESC = {
    "owner-heir": "the owner spends any time, the heir after the epoch deadline",
    "2of3-heir": "2-of-3, or the heir after the deadline",
    "3of5-2heirs": ("3-of-5, or heir 1 after older(65535) (per UTXO: the quorum refreshes each within about "
                    "410 days), or heir 2 after the deadline"),
}
TITLE = {"owner-heir": "Owner and heir", "2of3-heir": "2-of-3 and heir", "3of5-2heirs": "3-of-5 and two heirs"}


def m_details(level, mutant=None):
    """§8.3 "Step 1's details": per offered preset "<name>: <description>", then the sentence."""
    names = []
    for w in ["owner-heir", "2of3-heir", "3of5-2heirs"]:
        names.append(w)
        if level == "Advanced" and mutant != "no-tr-lines":
            names.append(w + "-tr")
    lines = [f"{TITLE[n.replace('-tr', '')] if mutant == 'title-not-name' else n}: {DESC[n.replace('-tr', '')]}" for n in names]
    sent = HEIR1_S
    if mutant == "section-ref-shown":
        sent = sent.replace("rounded down, and", "rounded down (§5.4), and")
    if mutant == "marks-dropped":
        sent = sent.replace('"', "").replace("`", "")
    return [sent] + lines if mutant == "sentence-first" else lines + [sent]


# D24-E34 (1): the heir-1 wait sentence as shown (the template, then filled).
HEIR1_T = ("Heir 1's wait is 65,535 blocks (`older(65535)`): \"<W>\" as Refugium writes it, rounded down, and "
           "\"about 410 days\" as mr writes it; at 9 minutes per block it is 409.6 days.")
HEIR1_S = HEIR1_T.replace("<W>", "409 days")


W = "409 days"
D_NONE = "block 1,260,000"
D_LIVE = "block 1,260,000, about Oct 2042"
BLURB = {
    "owner-heir": "One seed for you, one for your heir. Simple, and a good first setup.",
    "2of3-heir": "Any two of three keys spend. An heir steps in if the keys are lost.",
    "3of5-2heirs": "Five key holders, and two heirs with different waits.",
}
LINES = {
    "owner-heir": ["You: any time", "Your heir: from <D>"],
    "2of3-heir": ["Any 2 of 3 keys: any time", "Your heir: from <D>"],
    "3of5-2heirs": ["Any 3 of 5 keys: any time", "Heir 1 alone: <W> after each deposit", "Heir 2 alone: from <D>"],
}
HEIR1 = ("Heir 1's wait starts again with each deposit: the key holders must move each deposit within <W>, "
         "or heir 1 can spend it.")


def m_spoken(preset, mutant=None):
    """§8.3 "Step 1's cards" [D24-E20]: the blurb, each line, the heir-1 line, joined by \\n."""
    base = preset.replace("-tr", "")
    parts = [BLURB[base]] + [l.replace("<D>", D_NONE).replace("<W>", W) for l in LINES[base]]
    if base == "3of5-2heirs":
        parts.append(HEIR1.replace("<W>", W))
    if mutant == "spoken-with-description":
        parts.append(DESC[base])
    return "\n".join(parts)


P0, P1 = "m/270028'/1'/0'", "m/270028'/1'/1'"


def m_see(state, seat, mutant=None):
    """§8.3 "The path for each seat": a seat's (path, "Path: see Show details")."""
    if state in ("waiting", "other"):
        hint = (state == "waiting" and mutant == "hint-while-waiting") or (state == "other" and mutant == "hint-on-other")
        return (None, hint)
    paths = {"fake": {0: P0}, "real": {0: P0, 1: P1}}[state]
    p = paths.get(seat)
    return (p, p is None or mutant == "hint-always")


ENT = "entered (mr reads it at Mint)"


def m_cell(record, mutant=None):
    """§8.3 "The summary before Mint", item 2's Key record column."""
    if record is None:
        return ("not yet", "N")
    if record.startswith("["):
        stop = "/" if mutant == "slash-only" else "/]"
        body = record[1:]
        k = min([body.find(c) for c in stop if body.find(c) >= 0] or [len(body)])
        fp = body[:k]
        ok = re.fullmatch(r"[0-9A-Fa-f]+" if mutant == "hex-any-length" else r"[0-9A-Fa-f]{8}", fp)
        if ok:
            return (fp if mutant == "upper-kept" else fp.lower(), "F")
    head = record[:3] if mutant == "mk1-lower-only" else record[:3].lower()
    if head == "mk1":
        return ("mk1 plate", "M")
    return (ENT, "E")


KITS = "Mint makes one card (mr1) and the kit notes of each person at step 2: "


def m_heirs(what, k=None, mutant=None):
    """§8.3 "The summary before Mint", items 3 and 4."""
    if what == "kits":
        if k == 1 and mutant != "one-kits":
            return KITS + "1 kit."
        return KITS + f"{k} kits."
    if what == "executor":
        return "Ben's card: kept by " + ("helper1" if mutant == "executor-row-token" else "Eve")
    if what == "open":
        return "Ben's card: open in their kit"
    if what == "lost":
        if mutant == "mode-fallback-sealed":
            return "Ben's card: sealed in a bag in their kit"
        return "Ben's card: no way of keeping it is chosen (step 2)"
    if what == "none":  # HeirCard::Executor(None), D24-E34 (6)
        if mutant == "none-no-line":
            return None
        if mutant == "none-kept-by-blank":
            return "Ben's card: kept by "
        return "Ben's card: no way of keeping it is chosen (step 2)"


COPY = ("What Mint makes\nOwner and heir\nYou: any time\nYour heir: from block 1,260,000\n"
        "Owner: seed B; held by Ann; key record 9a6a2580\nHeir: seed P; held by Ben; key record 5d388376\n"
        "Ben's card: sealed in a bag in their kit\nMint makes one card (mr1) and the kit notes of each person at "
        "step 2: 2 kits.")


def m_copy(what, mutant=None):
    """§8.3 "The summary before Mint", item 5's Copy text and an heir line, on the example."""
    if what == "heir":
        return ("heir1" if mutant == "heir-line-token" else "Ben") + "'s card: sealed in a bag in their kit"
    rows = [("Owner", "B", "Ann", "9a6a2580"), ("Heir", "P", "Ben", "5d388376")]
    out = [] if mutant == "copy-no-title" else ["What Mint makes"]
    out += ["Owner and heir", "You: any time", "Your heir: from block 1,260,000"]
    out += [f"{s}: seed {l}; held by {h}; key record {k}" for s, l, h, k in rows]
    out += [m_copy("heir", mutant), KITS + "2 kits."]
    return "\n".join(out)


REFUSED = "mr refused to mint this card."
REF_REASON = "mr refused: correct what its text names, then try again."
R1 = ("seat @0: record 1 is at m/270028'/1'/1', not at this seat's path m/270028'/1'/0'; seat @1: record 2 is at "
      "m/270028'/1'/0', not at this seat's path m/270028'/1'/1'; see \"If a seat's key is in doubt\" in `mr --help`")
R1B = ("seat @1: record 2 is at m/270028'/1'/0', not at this seat's path m/270028'/1'/1'; it is the same key as "
       "typed @0's: one key fills one seat; give each seat its own key; see \"If a seat's key is in doubt\" in "
       "`mr --help`")
R2 = "seats @0 and @1: equal master fingerprints need one letter, not B and C"
R3 = ("seat @0 and seat @1 are two different seeds with letter B: make a new seed for one of them with a free "
      "letter; an heir holding both could not tell them apart")
R4 = ("seats @0 and @1 hold one seed (equal master fingerprints) inside one `thresh`: one seed then supplies "
      "several of the signatures the path requires, so the quorum is weaker than it looks; pass `--same-seed` to accept")
R5 = ("role heir1 lists seed O, which no seat of this card uses and no bundle entry names; the seats of this card "
      "use letters B, P: a seed's letter is the block its word 1 falls in (`letter X: word 1 …`)")
RC = "create refused (constructed)"
R1X = "seat @5: record 1 is at m/270028'/1'/1', not at this seat's path m/270028'/1'/5'"
R5X = "role heir9 lists seed O, which no seat of this card uses"
LEAD1 = ("{}: the key record is not at the seat's path. Export each again from its seed's hardware wallet, at the "
         "path step 3 shows for its seat, and paste it there.")
LEAD2 = ("The key records for {a} and {b} come from one seed (they have the same master fingerprint), but step 2 "
         "gives the two seats different seeds, {l1} and {l2}. Paste each seat's key record from the hardware wallet "
         "that holds that seat's own seed. If one seed is meant to fill both seats, choose it for both at step 2 "
         "(Advanced).")
LEAD3 = ("{a} and {b} both have seed {l} at step 2, but their key records come from two different seeds. Choose "
         "another seed for one of them at step 2.")
LEAD4 = ("One seed fills {a} and {b}, which sign together, so the quorum is weaker than it looks. Choose another "
         "seed for one of them at step 2, or, in Advanced, tick `--same-seed` above to accept it.")
LEAD5 = "{t} ({tok})'s kit lists seed {l}, but no seat uses seed {l}. Choose seed {l} for a seat at step 2, or untick it."
SEATS = {0: "Owner", 1: "Heir"}
TOKENS = {"creator": "Ann", "heir1": "Ben"}


def m_lead(lines, mutant=None):
    """§8.3 code 1 [D24-E26]: the plain lead, its step and the reason line, on the example."""
    def name(i):
        n = SEATS.get(int(i))
        return "" if n is None and mutant == "seat-not-in-setup" else n

    def row(l):
        if l.startswith("seat @") and ", not at this seat's path " in l:
            seats = [re.match(r"seat @(\d+): ", c).group(1) for c in l.split("; ") if re.match(r"seat @(\d+): ", c)]
            names = [name(s) for s in seats]
            if any(n is None for n in names):
                return None
            return (LEAD1.format(", ".join(names)), 3)
        m = re.match(r"seats @(\d+) and @(\d+): equal master fingerprints need one letter, not ([A-P]) and ([A-P])", l)
        if m:
            a, b = name(m.group(1)), name(m.group(2))
            return None if None in (a, b) else (LEAD2.format(a=a, b=b, l1=m.group(3), l2=m.group(4)), 3)
        m = re.match(r"seat @(\d+) and seat @(\d+) are two different seeds with letter ([A-P])", l)
        if m:
            a, b = name(m.group(1)), name(m.group(2))
            return None if None in (a, b) else (LEAD3.format(a=a, b=b, l=m.group(3)), 2)
        m = re.match(r"seats @(\d+) and @(\d+) hold one seed", l)
        if m and "--same-seed" in l:
            a, b = name(m.group(1)), name(m.group(2))
            return None if None in (a, b) else (LEAD4.format(a=a, b=b), 2)
        m = re.match(r"role (\S+) lists seed ([A-P]), which no seat of this card uses", l)
        if m and m.group(1) in TOKENS:
            return (LEAD5.format(t=TOKENS[m.group(1)], tok=m.group(1), l=m.group(2)), 2)
        return None

    seq = lines[:1] if mutant == "first-line-only" else lines
    seq = list(reversed(seq)) if mutant == "last-match" else seq
    hit = next((r for r in map(row, seq) if r), None)
    if hit is None:
        return (REFUSED, None, REF_REASON)
    reason = REF_REASON if mutant == "reason-kept" else f"Correct it at step {hit[1]}, then press Mint again."
    return (f"{REFUSED} {hit[0]}", hit[1], reason)


SEAT_NAMES = {
    "owner-heir": ["Owner", "Heir"],
    "2of3-heir": ["Key 1 of 3", "Key 2 of 3", "Key 3 of 3", "Heir"],
    "3of5-2heirs": ["Key 1 of 5", "Key 2 of 5", "Key 3 of 5", "Key 4 of 5", "Key 5 of 5", "Heir 1", "Heir 2"],
}
COVER = {"owner-heir": [[0], [1]], "2of3-heir": [[0, 1, 2], [3]], "3of5-2heirs": [[0, 1, 2, 3, 4], [5], [6]]}


def m_who(preset, dating, mutant=None):
    """§8.3 Minted item 3: step 1's lines, each with the seats it covers."""
    if preset.endswith("-tr") and mutant == "tr-none":
        return []
    base = preset.replace("-tr", "")
    d = D_LIVE if dating == "live" else D_NONE
    out = []
    for k, l in enumerate(LINES[base]):
        cover = COVER[base][k]
        if mutant == "heir-covers-quorum" and k > 0:
            cover = COVER[base][0] + cover
        text = l.replace("<D>", d).replace("<W>", W)
        if mutant != "no-seat-names":
            text += " (" + ", ".join(SEAT_NAMES[base][j] for j in cover) + ")"
        out.append(text)
    return out


TODO_TAIL = (" with your own seed, on your own offline computer. The command is in mr's text (Show details, "
             "below) and in step 5's closing checklist.")
TODO_B = ("seat 0: letter B typed, not checked against a seed (block `avoid` … `cable`): the holder of that seed "
          "must run `mr verify`")


def m_todo(line, holders="Ann, Ben", mutant=None):
    """§8.3 Minted item 4: a seat line as a to-do, on seats Owner and Heir, B held by `holders`;
    D24-E34 (7): a seat the setup lacks, or a letter no kit holds, keeps the line verbatim."""
    m = re.match(r"seat (\d+): letter ([A-P]) typed, not checked against a seed", line)
    if not m:
        return line
    j, l = int(m.group(1)), m.group(2)
    names = ["Owner", "Heir"]
    if j >= len(names) and mutant != "unnamed-seat-blank":
        return line
    if not holders and mutant != "no-holder-blank":
        return line
    if mutant == "holders-token" and holders:
        holders = "creator, heir1"
    seat = f"seat {j}" if mutant == "seat-number" else (names[j] if j < len(names) else "")
    return f"{holders}: check {seat} (seed {l}){TODO_TAIL}"


TODO_B5 = "seat 5: letter B typed, not checked against a seed (block `avoid` … `cable`): …"


SET_END_A = "warning: slot 0 ends at epoch 7,610 (height 499,988,960, ≈ after the year 9999)"
SET_END_B = "warning: slots 0-16 end at epoch 7,610 (height 499,988,960, ≈ after the year 9999)"
SET_END_X = "warning: slot 0 ends at epoch 7,610 (height 499,988,960, ≈ after the year 2099)"


def m_set_end(line, mutant=None):
    """§8.3 Minted item 5: mr's set-end line."""
    if mutant == "prefix-only":
        return line.startswith("warning: slot")
    pat = (r"^warning: (slot [0-9]+ ends|slots [0-9, -]+ end) at epoch [0-9,]+ \(height [0-9,]+, ≈ after the "
           r"year 9999\)")
    return re.match(pat + ("" if mutant == "no-anchor" else "$"), line) is not None


PH = [
    (["MR1_CARD"], "L1"), (["NEW_CARD"], "L2"),
    (["SEEDS", "SEEDS_YOU_HOLD", "THEIR_SEED", "THEIR_OWN_SEED", "THEIR_SEEDS"], "L3"),
    (["THEIR_KIT_PLATES", "THEIR_KIT_MK1_PLATES"], "L4"),
    (["EXECUTOR_KIT_PLATES", "EXECUTOR_KIT_SEAT_CHECKS"], "L5"),
    (["KEY_1", "KEY_2"], "L6"), (["THEIR_KIT_SEAT_CHECKS"], "L7"), (["THEIR_KIT_SEAT_LINES"], "L8"),
    (["XPUB", "FP", "PATH"], "L9"), (["LANGUAGE"], "L10"), (["HEIGHT", "TIME"], "L11"), (["LEAD"], "L12"),
]


def m_ph(text, mutant=None):
    """§8.3 "Placeholder legend": intro, then each line one of whose words the text holds as a word."""
    flags = re.I if mutant == "case-blind" else 0

    def at(w):
        if mutant == "substring":
            i = text.find(w)
            return i if i >= 0 else None
        m = re.search(r"(?<![A-Z0-9_])" + re.escape(w) + r"(?![A-Z0-9_])", text, flags)
        return m.start() if m else None

    hits = []
    for words, line in PH:
        pos = [p for p in (at(w) for w in words) if p is not None]
        if pos:
            hits.append((min(pos), line))
    if mutant == "text-order":
        hits.sort()
    out = [l for _, l in hits]
    return (["I"] + out) if (out or mutant == "intro-always") else []


def m_save(set_id, mutant=None):
    """§8.3 Minted item 6: the save dialog's file name."""
    return "kit-notes.txt" if mutant == "default-name" else f"kit-notes-{set_id}.txt"


HEADER = re.compile(r"^kit (\S+) \((creator|co-signer|heir|helper)\):$")
MS1 = re.compile(r"^  ms1 plates: (none|seed [A-P](, seed [A-P])*)$")
MK1 = re.compile(r"^  mk1 plates: (none|seat @\d+|seats @\d+(, @\d+)+)$")
NOCARD = re.compile(r"^  card: none \(the card and the mk1 plates are with executor (\S+)\)$")
TOTAL = re.compile(r"^(\d+) kit mk1 plates? \+ (\d+) extra plates?$")
MK1LINE = re.compile(r"^kit mk1 plate for seat @\d+: .*\((kit (\S+)|kits ([^:]+): one plate each)\)$")


def m_kits(lines, titles, seat_names, letters, mutant=None):
    """§8.3 "What step 5 shows": (total, [(title, plain, plates, count line, notes)], other lines)."""
    kits, other, i = [], [], 0
    while i < len(lines):
        m = HEADER.match(lines[i])
        if m:
            block = [lines[i]]
            i += 1
            while i < len(lines) and lines[i].startswith("  "):
                block.append(lines[i])
                i += 1
            kits.append({"token": m.group(1), "lines": block, "later": []})
            continue
        line = lines[i]
        owners = []
        for k in kits:
            t = k["token"]
            colon = line.startswith(f"kit {t}: ") and mutant != "colon-form-missed"
            if line.startswith(f"kit {t}, ") or colon:
                owners.append(k)
        mm = MK1LINE.match(line)
        if mm:
            toks = [mm.group(2)] if mm.group(2) else [t.strip() for t in mm.group(3).split(",")]
            owners = [k for k in kits if k["token"] in toks]
        for k in owners:
            k["later"].append(line)
        if not owners:
            other.append(line)
        i += 1
    cards, plain_any = [], False
    for k in kits:
        t = k["token"]
        ms1 = next((l for l in k["lines"] if MS1.match(l)), None)
        mk1 = next((l for l in k["lines"] if MK1.match(l)), None)
        if t not in titles or ms1 is None or mk1 is None:
            plain_any = True
            notes = k["lines"] + ([] if mutant == "header-only-notes" else k["later"])
            cards.append(("Kit", True, "", "", notes))
            continue
        card = not any(NOCARD.match(l) for l in k["lines"])
        seeds = [] if ms1.endswith("none") else re.findall(r"seed ([A-P])", ms1)
        keys = [] if mk1.endswith("none") else [seat_names[int(j)] for j in re.findall(r"@(\d+)", mk1)]
        n = int(card) + len(seeds) + len(keys)
        word = (lambda n: "1 plate" if n == 1 else f"{n} plates")
        parts = (["the card"] if card else []) + \
            ([("seed plate " if len(seeds) == 1 else "seed plates ") + ", ".join(seeds)] if seeds else []) + \
            ([("key plate for " if len(keys) == 1 else "key plates for ") + ", ".join(keys)] if keys else [])
        cards.append((f"{titles[t]}'s kit", False, word(n), word(n) + ": " + "; ".join(parts), k["lines"] + k["later"]))
    total = None
    tl = next((TOTAL.match(l) for l in other if TOTAL.match(l)), None)
    if tl and (not plain_any or mutant == "plain-total-kept"):
        s = sum(int(c[2].split()[0]) for c in cards if not c[1])
        e = 0 if mutant == "extra-ignored" else int(tl.group(2))
        total = f"Plates to engrave: {s + e}"
    return (total, cards, other)


KIT_A = ["kit cosigner9 (co-signer):", "  ms1 plates: seed C", "  mk1 plates: none",
         "kit cosigner9, ms1 plate of seed C: engrave letter C as a plain label next to this ms1 plate",
         "1 kit mk1 plate + 0 extra plates"]
KIT_B = ["kit creator (creator):", "  mk1 plates: none"]
KIT_C = ["kit creator (creator):", "  ms1 plates: seed B", "  mk1 plates: seat @1"]
KIT_D = KIT_C + ["1 kit mk1 plate + 1 extra plate"]
KIT_E = KIT_C + ["kit creator: keep this"]
KIT_F = KIT_C + ["kit heir1 (heir):", "  ms1 plates: seed P", "  mk1 plates: seat @0",
                 "kit mk1 plate for seat @0: `mk encode …` (kits creator, heir1: one plate each)", "the policy has 2 keys"]
KCTX = ({"creator": "Ann", "heir1": "Ben"}, ["Owner", "Heir"], ["B", "P"])
C_CARD = ("Ann's kit", False, "3 plates", "3 plates: the card; seed plate B; key plate for Heir", KIT_C)


def m_kits_rules(case, mutant=None):
    return m_kits({"A": KIT_A, "B": KIT_B, "C": KIT_C, "D": KIT_D, "E": KIT_E, "F": KIT_F}[case], *KCTX, mutant=mutant)


KIT_MK1 = "kit mk1 plate for seat @0: `mk encode …` (kits creator, heir1: one plate each)"
SP_ANN = ["Creator · creator in mr's text", "3 plates: the card; seed plate B; key plate for Heir"]
SP_BEN = ["Heir · heir1 in mr's text", "SEALED", "3 plates: the card; seed plate P; key plate for Owner"]
SP_BEN_X = ["Heir · heir1 in mr's text", "The card and this heir's key plates are in Eve's kit.", "1 plate: seed plate P"]


def m_kspoken(kit, mutant=None):
    """D24-E34 (4): a kit card's accessible description: the role line, the tag or the no-card
    line, the count line, joined by line breaks."""
    parts = {"ann": SP_ANN, "ben": SP_BEN, "ben-executor": SP_BEN_X}[kit][:]
    if mutant == "spoken-no-tag" and "SEALED" in parts:
        parts.remove("SEALED")
    if mutant == "spoken-no-card-line":
        parts = [p for p in parts if not p.startswith("The card and this heir's")]
    return (" " if mutant == "spoken-space-joined" else "\n").join(parts)


MUTANT_ROWS = [
    # (row, model, cases [(args, expected)], mutants, plan values that must occur in the row)
    ("legend_create_lines", m_legend,
     [(("Create", ALL6), [L_KEYS_C, L_SC_C, L_DG_C, L_SID, L_SEEDS, L_REPAIR]), (("Create", "x --keys y"), [L_KEYS_C]),
      (("Default", ALL6), [L_KEYS, L_SC, L_DG, L_SID, L_SEEDS, L_REPAIR])],
     ["create-as-default", "create-seat-check-default", "create-seeds-minted"],
     [ALL6, L_KEYS_C, L_SC_C, L_DG_C, L_SID, L_SEEDS, L_REPAIR, "\"x --keys y\""]),
    ("legend_minted_lines", m_legend,
     [(("Minted", ALL6), [L_KEYS_M, L_SC_M, L_DG_M, L_SID_M, L_SEEDS_M, L_REPAIR])],
     ["minted-keys-default", "minted-set-id-default", "minted-digest-create"],
     [ALL6, L_KEYS_M, L_SC_M, L_DG_M, L_SID_M]),
    ("step1_details_lines", m_details,
     [(("Guided",), [f"{n}: {DESC[n]}" for n in ["owner-heir", "2of3-heir", "3of5-2heirs"]] + [HEIR1_S]),
      (("Advanced",), [f"{n}: {DESC[n.replace('-tr', '')]}" for n in
                       ["owner-heir", "owner-heir-tr", "2of3-heir", "2of3-heir-tr", "3of5-2heirs", "3of5-2heirs-tr"]] + [HEIR1_S])],
     ["no-tr-lines", "sentence-first", "title-not-name", "section-ref-shown", "marks-dropped"],
     ["\"owner-heir: the owner spends any time, the heir after the epoch deadline\"",
      "\"2of3-heir: 2-of-3, or the heir after the deadline\"", "\"3of5-2heirs: " + DESC["3of5-2heirs"] + "\"",
      "owner-heir, owner-heir-tr, 2of3-heir, 2of3-heir-tr, 3of5-2heirs, 3of5-2heirs-tr", "7 lines", HEIR1_S]),
    ("step1_preset_cards", m_spoken,
     [(("owner-heir",), m_spoken("owner-heir")), (("3of5-2heirs",), m_spoken("3of5-2heirs"))],
     ["spoken-with-description"],
     [m_spoken("owner-heir").replace("\n", "\\n"), m_spoken("3of5-2heirs").replace("\n", "\\n")]),
    ("step3_path_see_details", m_see,
     [(("fake", 0), (P0, False)), (("fake", 1), (None, True)), (("real", 0), (P0, False)), (("real", 1), (P1, False)),
      (("waiting", 0), (None, False)), (("waiting", 1), (None, False)), (("other", 0), (None, False)),
      (("other", 1), (None, False))],
     ["hint-while-waiting", "hint-on-other", "hint-always"],
     ["seat 0 `path` \"m/270028'/1'/0'\", `see_details` false", "seat 1 `path` `None`, `see_details` true",
      "both paths given, both `see_details` false", "Node not reachable: both `None`, both false",
      "`Fake::Refused(\"x\")`: both `None`, both false"]),
    ("mint_summary_key_record_cell", m_cell,
     [(("[9a6a2580/270028h/1h/0h]tpubDCCa6we",), ("9a6a2580", "F")), (("[9A6A2580]tpubDCCa6we",), ("9a6a2580", "F")),
      (("[9a6a258/270028h]tpubDCCa6we",), (ENT, "E")), (("[9a6a25801/270028h]tpubDCCa6we",), (ENT, "E")),
      (("[9g6a2580/270028h]tpubDCCa6we",), (ENT, "E")), (("tpubDCCa6we",), (ENT, "E")),
      (("MK1 QXYZ",), ("mk1 plate", "M")), (("mk1qxyz",), ("mk1 plate", "M")), ((None,), ("not yet", "N"))],
     ["upper-kept", "slash-only", "mk1-lower-only", "hex-any-length"],
     ["\"[9a6a2580/270028h/1h/0h]tpubDCCa6we…\"", "\"[9A6A2580]tpubDCCa6we…\"", "\"[9a6a258/270028h]tpubDCCa6we…\"",
      "\"[9a6a25801/270028h]tpubDCCa6we…\"", "\"[9g6a2580/270028h]tpubDCCa6we…\"", "\"MK1 QXYZ\"", "\"mk1qxyz\"",
      "(\"not yet\", `NotYet`)", ENT]),
    ("mint_summary_heir_modes", m_heirs,
     [(("executor",), "Ben's card: kept by Eve"), (("open",), "Ben's card: open in their kit"),
      (("lost",), "Ben's card: no way of keeping it is chosen (step 2)"), (("kits", 3), KITS + "3 kits."),
      (("kits", 1), KITS + "1 kit."), (("none",), "Ben's card: no way of keeping it is chosen (step 2)")],
     ["executor-row-token", "one-kits", "mode-fallback-sealed", "none-no-line", "none-kept-by-blank"],
     ["\"Ben's card: kept by Eve\"", "\"Ben's card: open in their kit\"",
      "\"Ben's card: no way of keeping it is chosen (step 2)\"", "at step 2: 3 kits.", KITS + "1 kit.",
      "`HeirCard::Executor(None)` → \"Ben's card: no way of keeping it is chosen (step 2)\" (D24-E34 (6))"]),
    ("mint_summary_example", m_copy,
     [(("copy",), COPY), (("heir",), "Ben's card: sealed in a bag in their kit")],
     ["copy-no-title", "heir-line-token"],
     [COPY.replace("\n", "\\n"), "[\"Ben's card: sealed in a bag in their kit\"]"]),
    ("mint_refusal_lead", m_lead,
     [(([R1],), (f"{REFUSED} " + LEAD1.format("Owner, Heir"), 3, "Correct it at step 3, then press Mint again.")),
      (([R1B],), (f"{REFUSED} " + LEAD1.format("Heir"), 3, "Correct it at step 3, then press Mint again.")),
      (([R2],), (f"{REFUSED} " + LEAD2.format(a="Owner", b="Heir", l1="B", l2="C"), 3,
                 "Correct it at step 3, then press Mint again.")),
      (([R3],), (f"{REFUSED} " + LEAD3.format(a="Owner", b="Heir", l="B"), 2, "Correct it at step 2, then press Mint again.")),
      (([R4],), (f"{REFUSED} " + LEAD4.format(a="Owner", b="Heir"), 2, "Correct it at step 2, then press Mint again.")),
      (([R5],), (f"{REFUSED} " + LEAD5.format(t="Ben", tok="heir1", l="O"), 2,
                 "Correct it at step 2, then press Mint again.")),
      (([RC],), (REFUSED, None, REF_REASON)), (([R1X],), (REFUSED, None, REF_REASON)),
      (([R5X],), (REFUSED, None, REF_REASON)),
      (([RC, R3],), (f"{REFUSED} " + LEAD3.format(a="Owner", b="Heir", l="B"), 2,
                     "Correct it at step 2, then press Mint again.")),
      (([R5, R3],), (f"{REFUSED} " + LEAD5.format(t="Ben", tok="heir1", l="O"), 2,
                     "Correct it at step 2, then press Mint again."))],
     ["last-match", "seat-not-in-setup", "reason-kept", "first-line-only"],
     [f"{REFUSED} " + LEAD1.format("Owner, Heir"), f"{REFUSED} " + LEAD2.format(a="Owner", b="Heir", l1="B", l2="C"),
      f"{REFUSED} " + LEAD3.format(a="Owner", b="Heir", l="B"), f"{REFUSED} " + LEAD4.format(a="Owner", b="Heir"),
      f"{REFUSED} " + LEAD5.format(t="Ben", tok="heir1", l="O"), "\"Correct it at step 3, then press Mint again.\"",
      REF_REASON, R2, "\"seat @5: record 1 is at m/270028'/1'/1', not at this seat's path m/270028'/1'/5'\"",
      "\"role heir9 lists seed O, which no seat of this card uses\"", "row 5's then row 3's → row 5's lead",
      "\"create refused (constructed)\" then row 3's → row 3's lead"]),
    ("minted_who_can_spend_rule", m_who,
     [(("owner-heir", "live"), ["You: any time (Owner)", "Your heir: from block 1,260,000, about Oct 2042 (Heir)"]),
      (("2of3-heir", "none"), ["Any 2 of 3 keys: any time (Key 1 of 3, Key 2 of 3, Key 3 of 3)",
                               "Your heir: from block 1,260,000 (Heir)"]),
      (("3of5-2heirs", "none"), ["Any 3 of 5 keys: any time (Key 1 of 5, Key 2 of 5, Key 3 of 5, Key 4 of 5, Key 5 of 5)",
                                 "Heir 1 alone: 409 days after each deposit (Heir 1)",
                                 "Heir 2 alone: from block 1,260,000 (Heir 2)"]),
      (("owner-heir-tr", "none"), ["You: any time (Owner)", "Your heir: from block 1,260,000 (Heir)"])],
     ["no-seat-names", "heir-covers-quorum", "tr-none"],
     ["\"Your heir: from block 1,260,000, about Oct 2042 (Heir)\"",
      "\"Any 2 of 3 keys: any time (Key 1 of 3, Key 2 of 3, Key 3 of 3)\"", "\"Your heir: from block 1,260,000 (Heir)\"",
      "\"Any 3 of 5 keys: any time (Key 1 of 5, Key 2 of 5, Key 3 of 5, Key 4 of 5, Key 5 of 5)\"",
      "\"Heir 1 alone: 409 days after each deposit (Heir 1)\"", "\"Heir 2 alone: from block 1,260,000 (Heir 2)\"",
      "`owner-heir-tr` as `owner-heir`"]),
    ("minted_todo_list", m_todo,
     [((TODO_B,), "Ann, Ben: check Owner (seed B)" + TODO_TAIL), (("seat 0: letter B typed, checked",),
                                                               "seat 0: letter B typed, checked"),
      ((TODO_B5,), TODO_B5), ((TODO_B, ""), TODO_B)],
     ["seat-number", "holders-token", "unnamed-seat-blank", "no-holder-blank"],
     ["\"Ann, Ben: check Owner (seed B) with your own seed, …\"", "\"seat 0: letter B typed, checked\"",
      "B → \"Ann, Ben\"", "[\"Owner\", \"Heir\"]", "\"" + TODO_B5 + "\"",
      "seat 0's line with B → \"\" (no kit holds B) → the line itself"]),
    ("minted_warnings_set_end", m_set_end,
     [((SET_END_A,), True), ((SET_END_B,), True), ((SET_END_X,), False), ((SET_END_A + " (again)",), False),
      (("warning: key @0 alone spends now",), False)],
     ["prefix-only", "no-anchor"],
     [SET_END_A, SET_END_B, SET_END_X, "the first line plus \" (again)\" false", "\"warning: key @0 alone spends now\" false"]),
    ("minted_placeholder_legend", m_ph,
     [(("run MR1_CARD now",), ["I", "L1"]), (("LEAD then MR1_CARD",), ["I", "L1", "L12"]), (("MR1_CARDS",), []),
      (("XMR1_CARD",), []), (("the lead",), []), (("",), []), (("EXECUTOR_KIT_SEAT_CHECKS",), ["I", "L5"]),
      (("FP",), ["I", "L9"]), (("KEY_3",), [])],
     ["substring", "text-order", "intro-always", "case-blind"],
     ["\"run MR1_CARD now\" → [intro, the MR1_CARD line]", "\"LEAD then MR1_CARD\" → [intro, the MR1_CARD line, the LEAD line]",
      "\"MR1_CARDS\" → []", "\"XMR1_CARD\" → []", "\"the lead\" → []", "\"\" → []",
      "\"EXECUTOR_KIT_SEAT_CHECKS\" → [intro, the EXECUTOR_KIT_PLATES line]", "\"FP\" → [intro, the XPUB line]",
      "\"KEY_3\" → []"]),
    ("minted_save_name_and_saved_to", m_save,
     [(("c28a084c0fcb06a1",), "kit-notes-c28a084c0fcb06a1.txt")],
     ["default-name"], ["home.join(\"kit-notes-c28a084c0fcb06a1.txt\")"]),
    ("step5_kit_cards_example", m_kspoken,
     [(("ann",), "\n".join(SP_ANN)), (("ben",), "\n".join(SP_BEN))],
     ["spoken-space-joined", "spoken-no-tag"],
     ["card 1's \"" + "\\n".join(SP_ANN) + "\"", "card 2's \"" + "\\n".join(SP_BEN) + "\""]),
    ("step5_kit_cards_executor", m_kspoken,
     [(("ben-executor",), "\n".join(SP_BEN_X))],
     ["spoken-no-card-line"],
     ["Ben's `spoken` \"" + "\\n".join(SP_BEN_X) + "\""]),
    ("step5_read_kits_rules", m_kits_rules,
     [(("A",), (None, [("Kit", True, "", "", KIT_A[:4])], ["1 kit mk1 plate + 0 extra plates"])),
      (("B",), (None, [("Kit", True, "", "", KIT_B)], [])),
      (("C",), (None, [C_CARD], [])),
      (("D",), ("Plates to engrave: 4", [C_CARD], ["1 kit mk1 plate + 1 extra plate"])),
      (("E",), (None, [C_CARD[:4] + (KIT_C + ["kit creator: keep this"],)], [])),
      (("F",), (None, [C_CARD[:4] + (KIT_C + [KIT_MK1],),
                       ("Ben's kit", False, "3 plates", "3 plates: the card; seed plate P; key plate for Owner",
                        KIT_F[3:6] + [KIT_MK1])], ["the policy has 2 keys"]))],
     ["plain-total-kept", "header-only-notes", "colon-form-missed", "extra-ignored"],
     ["\"kit cosigner9 (co-signer):\"", "\"1 kit mk1 plate + 0 extra plates\"", "`notes` its first four lines",
      "no `ms1 plates:` line → plain", "\"1 kit mk1 plate + 1 extra plate\"", "\"Plates to engrave: 4\" (3 + 1)",
      "\"kit creator: keep this\"", "(kits creator, heir1: one plate each)", "\"the policy has 2 keys\" → `other_lines`"]),
]


def check_mutants(o, plan_text):
    rows = dict(plan_rows(plan_text))
    for name, model, cases, mutants, values in MUTANT_ROWS:
        line = rows.get(name)
        if line is None:
            o.bad(f"mutants: {name} is not a RED row of the plan")
            continue
        wrong = [a for a, want in cases if model(*a) != want]
        if wrong:
            o.bad(f"mutants: {name}: the right model does not give the row's values (e.g. {wrong[0]!r})")
            continue
        for m in mutants:
            if f"({m})" not in line:
                o.bad(f"mutants: {name}: the row's Catches cell does not name mutant {m!r}")
            caught = [a for a, want in cases if model(*a, mutant=m) != want]
            if caught:
                o.ok(f"mutants: {name}: mutant {m} fails the row's values (e.g. {str(caught[0])[:70]})")
            else:
                o.bad(f"mutants: {name}: mutant {m} passes every value: the row cannot catch it")
        for v in values:
            if v not in line:
                o.bad(f"mutants: {name}: value {v[:70]!r} the model uses is not in the row")


BUILD_MUTANTS = re.compile(r"^Build mutants \((S\d+[a-z]?) GREEN\):(.*?)(?=^Filter: )", re.M | re.S)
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




TEXT_QUOTES = [
    "What Mint makes", "Card minted", "Who can spend, and when", "To do before the first deposit", "Keep a copy",
    "Path: see Show details", "mr refused to mint this card.", "Correct it at step <n>, then press Mint again.",
    "Plates to engrave: <total>", "Show this kit's notes", "Show the closing checklist",
    "Show mr's other plate lines", "Before the first deposit, every item of the closing checklist must be done.",
    "Create ends here in this version: engraving, the closing sitting, signer registration and the first address "
    "are not part of it.", "The card and this heir's key plates are in <the Executor row's title>'s kit.",
    "Mint makes one card (mr1) and the kit notes of each person at step 2: <k> kits.", "Copy What Mint makes",
    "entered (mr reads it at Mint)", "M12 5a7 7 0 1 1 0 14a7 7 0 1 1 0-14z", "M5 12l5 5 9-10",
    "Set <set id>, minted at block <h>.", "Saved to <path>.", "<role> · <token> in mr's text", "SEALED",
    "Heir 1's wait is 65,535 blocks", L_KEYS_C, L_SC_C, L_DG_C, L_KEYS_M, L_SC_M, L_DG_M, L_SID_M,
    "Save the card and its kit notes (Keep a copy, below): until you do, they exist only on this screen.",
    "Engrave the card and each kit's plates, and do every item of the closing checklist: step 5 shows both.",
    "Tick the consent again to save this card.",
    "Switch to Advanced and tick the consent again to save this card.", "kit-notes-c28a084c0fcb06a1.txt",
    "Correct what mr names before the paths can be shown.", "1 plate: seed plate P",
    "3 plates: the card; seed plate B; key plate for Heir", "3 plates: the card; seed plate P; key plate for Owner",
    HEIR1_T,
]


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


READINGS = {"R-1": ("walk2-pr3-spec-r1-deferred-minors", "M-4", "by the kit's token")}


def check_readings(o, plan_text):
    """R-1 cites walk2-pr3-spec-r1-deferred-minors M-4 with its fix text; every R-n cited is defined."""
    sec = section(plan_text, "## Readings adopted") or ""
    bad = 0
    for r, (entry, m, quote) in READINGS.items():
        item = re.search(rf"^- \*\*{r}\*\*(.*?)(?=^- \*\*R-|\Z)", sec, re.M | re.S)
        text = norm(item.group(1)) if item else ""
        if entry not in text or m not in text or quote not in text:
            o.bad(f"readings: {r} does not cite {entry} {m} with {quote!r}")
            bad += 1
    defined = set(re.findall(r"^- \*\*(R-\d+)\*\*", sec, re.M))
    cited = set(re.findall(r"\bR-\d+\b", plan_text))
    for r in sorted(cited - defined):
        o.bad(f"readings: {r} is cited but not defined")
        bad += 1
    if not bad:
        o.ok(f"readings: R-1 carries the brief's M-4; {len(defined)} readings, every cited one defined")


OPS = 9  # OP-1 to OP-9, erratum D24-E34 items (1) to (9)
E34_CITE = re.compile(r"D24-E34 ((?:\(\d+\)(?:,? and |, | to )?)+)")
OP_HEAD = "## Open points, decided by D24-E34"


def e34_cited(text):
    """The D24-E34 item numbers a text cites: "D24-E34 (2), (3) and (8)" or "(1) to (3)"."""
    out = set()
    for m in E34_CITE.finditer(text):
        nums = [int(n) for n in re.findall(r"\((\d+)\)", m.group(1))]
        seps = re.findall(r"\)(,? and |, | to )\(", m.group(1))
        out.update(nums)
        for k, sep in enumerate(seps):
            if sep == " to ":
                out.update(range(nums[k], nums[k + 1] + 1))
    return out


def check_open_points(o, root, plan_text, followups):
    """Erratum D24-E34 decides OP-1 to OP-9: the spec's header holds items (1) to (9), each
    marked once in the spec's text; each item has a PROVISIONAL row; "Open points, decided by
    D24-E34" maps OP-n to item (n), its steps (each citing the item in its opening paragraph)
    and its RED rows (each row's line citing the item); every item cited exists; every OP
    cited is mapped; FOLLOWUPS holds the nine OP lines and N-1's closing line; every deferred
    minor of the two spec reviews is placed (a reading, an open point, or the "not adopted"
    paragraph)."""
    sec = section(plan_text, OP_HEAD)
    if sec is None:
        o.bad(f"e34: no '{OP_HEAD}' section")
        return
    bad = 0
    spec = read(root, UI)
    hi = spec.find("**Walk-2 PR 3's open points: erratum D24-E34**")
    hj = spec.find("**Build impact (walk-2 PR 3)**", hi)
    if hi < 0 or hj < 0:
        o.bad("e34: the spec header has no erratum D24-E34 before 'Build impact (walk-2 PR 3)'")
        return
    pairs = re.findall(r"^> (?:D24-E34 )?\((\d+)\) \(OP-(\d+)", spec[hi:hj], re.M)
    if sorted(int(a) for a, _ in pairs) != list(range(1, OPS + 1)) or any(a != b for a, b in pairs):
        o.bad(f"e34: the spec's D24-E34 holds items {pairs}, not (1) to ({OPS}) each for its OP")
        bad += 1
    body = spec[spec.find("## 1. Goal"):]
    marked = re.findall(r"\[D24-E34 \((\d+)\)\]", body)
    if sorted(int(n) for n in marked) != list(range(1, OPS + 1)):
        o.bad(f"e34: the spec's text marks items {sorted(int(n) for n in marked)} [D24-E34 (n)], not each of (1) to ({OPS}) once")
        bad += 1
    prov = section(plan_text, "## PROVISIONAL items") or ""
    for n in range(1, OPS + 1):
        if not re.search(rf"^\| D24-E34 \({n}\) \| S\d", prov, re.M):
            o.bad(f"e34: D24-E34 ({n}) has no row in 'PROVISIONAL items'")
            bad += 1
    for n in sorted(e34_cited(norm(plan_text)) - set(range(1, OPS + 1))):
        o.bad(f"e34: the plan cites D24-E34 ({n}), which the spec's D24-E34 does not hold")
        bad += 1
    found = re.findall(r"^- \*\*OP-(\d+)\*\* → D24-E34 \((\d+)\) \(([^)]*)\)(.*?)(?=^- \*\*OP-|^\*\*Deferred|\Z)",
                       sec, re.M | re.S)
    nums = [int(a) for a, _, _, _ in found]
    if nums != list(range(1, OPS + 1)):
        o.bad(f"e34: '{OP_HEAD}' maps OP {nums}, not 1 to {OPS}")
        bad += 1
    steps = dict(step_sections(plan_text))
    all_rows = plan_rows(plan_text)
    red = {name for name, _ in all_rows}
    for a, b, where, rest in found:
        if a != b:
            o.bad(f"e34: OP-{a} maps to D24-E34 ({b}), not ({a})")
            bad += 1
        sts = re.findall(r"\bS\d+\b", where)
        if not sts:
            o.bad(f"e34: OP-{a} names no step")
            bad += 1
        for st in sts:
            if st not in steps:
                o.bad(f"e34: OP-{a} names step {st}, which the plan does not define")
                bad += 1
                continue
            first = norm(steps[st].split("\n\n")[1]) if steps[st].count("\n\n") else ""
            if int(b) not in e34_cited(first):
                o.bad(f"e34: OP-{a} → D24-E34 ({b}) names {st}, whose opening paragraph does not cite it")
                bad += 1
        rows = re.findall(r"`([a-z][a-z0-9_]*)`", rest.split("Row")[-1]) if "Row" in rest else []
        if not rows or any(r not in red for r in rows):
            o.bad(f"e34: OP-{a}'s rows {rows} are not all RED rows of the plan")
            bad += 1
        for r in rows:
            if not any(int(b) in e34_cited(norm(l)) for n, l in all_rows if n == r):
                o.bad(f"e34: OP-{a}'s row {r} does not cite D24-E34 ({b})")
                bad += 1
    defined = {f"OP-{a}" for a, _, _, _ in found}
    for c in sorted(set(re.findall(r"\bOP-\d+\b", plan_text)) - defined):
        o.bad(f"e34: {c} is cited but not mapped")
        bad += 1
    text = read(root, followups) if followups and os.path.exists(os.path.join(root, followups)) else ""
    if not text:
        o.bad(f"e34: no follow-ups file ({followups!r}; pass --followups <path>) to read the OP lines and deferred minors from")
        return
    fp = re.search(r"## walk2-fix-provisional\n(.*?)(?:\n## |\Z)", text, re.S)
    for n in range(1, OPS + 1):
        if not fp or not re.search(rf"^- OP-{n} \[PR 3, D24-E34 \({n}\)[;\]].*\(owed-to-brian\)", fp.group(1), re.M):
            o.bad(f"e34: FOLLOWUPS walk2-fix-provisional has no line OP-{n} [PR 3, D24-E34 ({n})] (owed-to-brian)")
            bad += 1
    r2 = re.search(r"## walk2-pr3-spec-r2-deferred-minors\n(.*?)(?:\n## |\Z)", text, re.S)
    if not r2 or not re.search(r"^- Closed by D24-E34 .*: N-1 \(OP-1", r2.group(1), re.M):
        o.bad("e34: FOLLOWUPS walk2-pr3-spec-r2-deferred-minors does not close N-1 by D24-E34 (OP-1)")
        bad += 1
    # Every deferred minor of the two spec reviews is placed.
    text = read(root, followups) if followups and os.path.exists(os.path.join(root, followups)) else ""
    if not text:
        o.bad(f"open points: no follow-ups file ({followups!r}; pass --followups <path>) to read the deferred minors from")
        return
    para = norm(sec.split("**Deferred minors not adopted**")[-1])
    r1, r2 = "`walk2-pr3-spec-r1-deferred-minors`", "`walk2-pr3-spec-r2-deferred-minors`"
    seg = {r1: para[para.find(r1): para.find(r2)], r2: para[para.find(r2):]}
    for entry, short, key in (("walk2-pr3-spec-r1-deferred-minors", "r1", r1),
                              ("walk2-pr3-spec-r2-deferred-minors", "r2", r2)):
        m = re.search(rf"## {entry}\n(.*?)(?:\n## |\Z)", text, re.S)
        if not m:
            o.bad(f"e34: FOLLOWUPS has no {entry}")
            bad += 1
            continue
        items = re.findall(r"^- ((?:M|N)-\d+)", m.group(1), re.M)
        concern = re.search(r"^- Design concern \(ungraded, r\d\): (.*)$", m.group(1), re.M)
        for it in items:
            placed = re.search(rf"\b{it}\b", seg[key]) or re.search(rf"\b{short} {it} is (R|OP)-\d+", para)
            if not placed:
                o.bad(f"e34: {entry} {it} is placed nowhere (reading, open point or not-adopted list)")
                bad += 1
        if concern and "none raised" not in concern.group(1) and "ungraded concern" not in seg[key]:
            o.bad(f"e34: {entry}'s ungraded concern is placed nowhere")
            bad += 1
    if not bad:
        o.ok(f"e34: the spec's D24-E34 holds items (1) to ({OPS}), each marked once in its text and a PROVISIONAL row; "
             f"OP-1 to OP-{OPS} each map to their item, the steps that cite it and rows that cite it; FOLLOWUPS holds "
             "the nine OP lines and closes r2 N-1; every deferred minor of spec r1 and r2 placed")


# ---- fonts and facts -------------------------------------------------------------------

FONTS = "crates/mr-gui/ui/fonts"
SANS4, SANS6, MONO = "IBMPlexSans-400.ttf", "IBMPlexSans-600.ttf", "IBMPlexMono-Regular.ttf"
CIN6, CIN7 = "Cinzel-600.ttf", "Cinzel-700.ttf"
CARD_MARK = "◊"  # D24-E34 (2), U+25CA
CONCEPT_MARK = "\u25c8"  # the concept's mark, in no shipped face


def cmap(path):
    """The code points a TrueType font maps (cmap formats 4 and 12), standard library only."""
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


# (text, face, the text is the spec's verbatim)
FONT_TEXTS = [
    ("Show details", SANS6, True), ("Hide details", SANS6, False), ("Path: see Show details", SANS4, True),
    (HEIR1_S, SANS4, False), (HEIR1_T, SANS4, True),
    ("What Mint makes", CIN6, True), ("Card minted", CIN6, True), ("Who can spend, and when", CIN6, True),
    ("To do before the first deposit", CIN6, True), ("Keep a copy", CIN6, True), ("Ann's kit", CIN6, False),
    ("Kit", CIN6, False), ("Seat Seed Held by Key record".upper(), SANS4, False),
    ("entered (mr reads it at Mint)", SANS4, True), ("not yet", SANS4, True), ("mk1 plate", SANS4, True),
    ("<row title>'s card: sealed in a bag in their kit", SANS4, True), ("<row title>'s card: open in their kit", SANS4, True),
    ("<row title>'s card: kept by <that Executor row's title>", SANS4, True),
    ("<row title>'s card: no way of keeping it is chosen (step 2)", SANS4, True),
    ("Mint makes one card (mr1) and the kit notes of each person at step 2: <k> kits.", SANS4, True),
    ("mr refused to mint this card.", SANS4, True), (LEAD2.format(a="<seat a>", b="<seat b>", l1="<L1>", l2="<L2>"), SANS4, True),
    (LEAD3.format(a="<seat a>", b="<seat b>", l="<L>"), SANS4, True), (LEAD4.format(a="<seat a>", b="<seat b>"), SANS4, True),
    (LEAD5.format(t="<row title>", tok="<token>", l="<L>"), SANS4, True),
    ("the key record is not at the seat's path. Export each again from its seed's hardware wallet, at the path step 3 "
     "shows for its seat, and paste it there.", SANS4, True),
    ("Correct it at step <n>, then press Mint again.", SANS4, True), ("Set <set id>, minted at block <h>.", SANS4, True),
    ("Save the card and its kit notes (Keep a copy, below): until you do, they exist only on this screen.", SANS4, True),
    ("check <seat j's name> (seed <L>) with your own seed, on your own offline computer. The command is in mr's text "
     "(Show details, below) and in step 5's closing checklist.", SANS4, True),
    ("Engrave the card and each kit's plates, and do every item of the closing checklist: step 5 shows both.", SANS4, True),
    ("The file holds the card, every kit's notes and the public keys: no seed, no passphrase and no names (people "
     "appear as creator, heir1 …). Whoever reads it can see every address and balance of this setup, so keep it as "
     "carefully as the kits. Each holder needs their own kit's part (step 5 shows which).", SANS4, True),
    ("Saved to <path>.", SANS4, True),
    ("A word in capitals in mr's commands is a placeholder: put its value in its place before running the command.",
     SANS4, True),
    ("MR1_CARD: this card's strings, as Card shows them (a card of several strings in one pair of quotes).", SANS4, True),
    ("KEY_1, KEY_2 …: each seat's key record or mk1 plate, in seat order, one quoted value each.", SANS4, True),
    ("LEAD: how far from the tip every lock must be when you receive, as `mr current` takes it (for example 2y or 30d).",
     SANS4, True),
    (L_KEYS_C, SANS4, True), (L_SC_C, SANS4, True), (L_DG_C, SANS4, True), (L_KEYS_M, SANS4, True), (L_SC_M, SANS4, True),
    (L_DG_M, SANS4, True), (L_SID_M, SANS4, True),
    ("Plates to engrave: <total>", SANS4, True), ("<role> · <token> in mr's text", SANS4, True),
    ("Creator Co-signer Heir Executor 3 plates 1 plate", SANS4, False), ("SEALED", SANS6, True),
    ("The card and this heir's key plates are in <the Executor row's title>'s kit.", SANS4, True),
    ("3 plates: the card; seed plates B, C; key plates for Owner, Heir", SANS4, False),
    ("Show this kit's notes", SANS6, True), ("Hide this kit's notes", SANS6, False),
    ("Before the first deposit, every item of the closing checklist must be done.", SANS4, True),
    ("Show the closing checklist", SANS6, True), ("Hide the closing checklist", SANS6, False),
    ("Show mr's other plate lines", SANS6, True), ("Hide mr's other plate lines", SANS6, False),
    ("Create ends here in this version: engraving, the closing sitting, signer registration and the first address "
     "are not part of it.", SANS4, True),
    ("MR1 MS1 MK1", MONO, False), ("ABCDEFGHIJKLMNOP" + CARD_MARK, CIN7, False), ("9a6a2580 5d388376", MONO, False),
    ("Save as text file…", SANS6, True), ("Copy", SANS6, True),
]
def check_fonts(o, root, mr_texts, card_mark=None):
    """Every character of every new text is in the face its role uses (but the open points'),
    and mr's printed text in Plex Mono (after for_mono) and its warning lines in Plex Sans."""
    faces = {}
    for f in os.listdir(os.path.join(root, FONTS)):
        if f.endswith(".ttf"):
            faces[f] = cmap(os.path.join(root, FONTS, f))
    spec = norm(read(root, UI))
    bad = 0
    texts = FONT_TEXTS if card_mark is None else [(t.replace(CARD_MARK, card_mark), f, v) for t, f, v in FONT_TEXTS]
    for text, face, verbatim in texts:
        if verbatim and norm(text) not in spec:
            o.bad(f"fonts: {text[:60]!r} is not the spec's text verbatim")
            bad += 1
        miss = sorted({c for c in text if not c.isspace() and ord(c) not in faces[face]})
        if miss:
            o.bad(f"fonts: {face} lacks {miss} of {text[:60]!r}")
            bad += 1
    # D24-E34 (2): the spec's card mark is CARD_MARK; the concept's is in no face and not in the spec.
    if f'"{CARD_MARK}" (U+25CA) on the card' not in spec:
        o.bad(f"fonts: the spec's card tile mark is not {CARD_MARK!r} (D24-E34 (2))")
        bad += 1
    have = [f for f, m in faces.items() if ord(CONCEPT_MARK) in m]
    if have or CONCEPT_MARK in spec:
        o.bad(f"fonts: the concept's U+25C8 is in {have} or in the spec: D24-E34 (2)'s reason no longer holds")
        bad += 1
    if mr_texts is not None:
        mono = faces[MONO]
        sans = faces[SANS4]
        for name, lines in mr_texts.items():
            miss = sorted({c for l in lines for c in l.replace("Δ", "∆") if not c.isspace() and ord(c) not in mono})
            if miss:
                o.bad(f"fonts: mr's {name} text lacks {miss} in Plex Mono after for_mono")
                bad += 1
            warn = [l for l in lines if l.startswith("warning: ")]
            miss = sorted({c for l in warn for c in l if not c.isspace() and ord(c) not in sans})
            if miss:
                o.bad(f"fonts: mr's {name} warning lines lack {miss} in Plex Sans")
                bad += 1
    if not bad:
        o.ok(f"fonts: {len(FONT_TEXTS)} new texts in their faces, D24-E34 (2)'s {CARD_MARK!r} in Cinzel 700 and the spec; "
             "the concept's U+25C8 in no shipped face and not in the spec; "
             + ("mr's texts in Plex Mono (after for_mono) and its warnings in Plex Sans"
                if mr_texts is not None else "mr's texts not measured (no mr)"))


R0 = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ"
R1_ = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn"
SS1 = "@1=[9a6a2580/270028h/1h/1h]tpubDCCa6we38HRkbQDvVVhC9dmXUnkV1W2NUrLw6otfULi1m1QmtPrrTDQbqUhLXc1DPBWZB8tzUJ6CeSCchtkvMNSnc2RrYBKrXCRmxVSTmkn"
SS2 = "@2=[8c7e2500/270028h/1h/2h]tpubDCMDpeEUw9snGqp9eGbtRkCX88y2TYPJRJsRusqSMPMpA2HBWqZSXL1QUJVi8C5ifeNPTid625WdoHXcUnsfY7P31t8SA7eUkRQydUaNdAG"
SS3 = "@3=[5d388376/270028h/1h/3h]tpubDCNt3mHoq5qgbtSseWrgu9NZQugzxD6ptgjnvxQBhuMuE9RwxYurwnNPVeSKgR7ua28eH1cm2XmcmFff9QCtsKKHwBGJBdzk5zenfY52vaK"
TIPARGS = ["--network", "signet", "--height", "324700", "--time", "1790985704", "--no-other-cards-on-these-paths"]
OH = ["--template-preset", "owner-heir", "--role", "creator=creator:B", "--role", "heir1=heir:P", "--seat-map", "B,P"]
RUNS = {
    "path": ["--preset", "none", *OH],
    "example": ["--preset", "none", *OH, "--keys", R0, "--keys", R1_],
    "executor": ["--preset", "none", *OH, "--role", "helper1=helper", "--heir-card", "heir1=executor:helper1",
                 "--keys", R0, "--keys", R1_],
    "classic": ["--preset", "classic", *OH, "--keys", R0, "--keys", R1_],
    "row1": ["--preset", "none", *OH, "--keys", "@0=" + R1_[3:], "--keys", "@1=" + R0[3:]],
    "row1b": ["--preset", "none", *OH, "--keys", R0, "--keys", "@1=" + R0[3:]],
    "row2": ["--preset", "none", "--template-preset", "2of3-heir", "--role", "creator=creator:B,C,G", "--role",
             "heir1=heir:P", "--seat-map", "B,C,G,P", "--keys", R0, "--keys", SS1, "--keys", SS2, "--keys", SS3],
    "row3": ["--preset", "none", "--template-preset", "owner-heir", "--role", "creator=creator:B", "--role",
             "heir1=heir:B", "--seat-map", "B,B", "--keys", R0, "--keys", R1_],
    "row4": ["--preset", "none", "--template-preset", "2of3-heir", "--role", "creator=creator:B,G", "--role",
             "heir1=heir:P", "--seat-map", "B,B,G,P", "--keys", R0, "--keys", SS1, "--keys", SS2, "--keys", SS3],
    "row5": ["--preset", "none", "--template-preset", "owner-heir", "--role", "creator=creator:B", "--role",
             "heir1=heir:P,O", "--seat-map", "B,P", "--keys", R0, "--keys", R1_],
}


def run_mr():
    """Each run: (code, stdout lines, stderr lines); None when no mr 922027fe is on PATH."""
    if not shutil.which("mr"):
        return None
    v = subprocess.run(["mr", "--version"], capture_output=True, text=True).stdout
    if "922027fe" not in v:
        return None
    out = {}
    for name, args in RUNS.items():
        p = subprocess.run(["mr", "create", *TIPARGS, *args], capture_output=True, text=True)
        out[name] = (p.returncode, p.stdout.splitlines(), p.stderr.splitlines())
    return out


def plate_lines(stdout):
    s = next(i for i, l in enumerate(stdout) if l.startswith("kit "))
    return stdout[s: stdout.index("closing checklist:")]


def check_facts(o, root, runs):
    """The mr facts the rows quote, and the contrasts of the tiles and the tag."""
    bad = 0

    def lum(h):
        c = [int(h[i: i + 2], 16) / 255 for i in (1, 3, 5)]
        c = [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c]
        return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]

    def ratio(a, b):
        la, lb = lum(a), lum(b)
        return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)

    for end in ["#E3EEF8", "#9FB3C8", "#F3E2C6", "#C9A46A", "#D4E9F7", "#7FA9C9"]:
        if ratio("#1D2A3C", end) < 5.8:
            o.bad(f"facts: #1D2A3C on {end} is {ratio('#1D2A3C', end):.2f}:1, under the spec's 5.8:1")
            bad += 1
    theme = read(root, "crates/mr-gui/ui/theme.slint")
    tok = dict(re.findall(r"out property <color> ([a-z-]+): (#[0-9A-Fa-f]{6});", theme))
    for bg in ("panel", "panel-raised"):
        if ratio(tok["heir"], tok[bg]) < 4.5:
            o.bad(f"facts: the tag's heir on {bg} is under 4.5:1")
            bad += 1
    if runs is None:
        print("NOTE facts: no mr 922027fe on PATH: the mr facts are not re-run")
        if not bad:
            o.ok("facts: the tiles' and the tag's contrasts (mr facts not run)")
        return
    fail = lambda name: [l[4:] for l in runs[name][1] + runs[name][2] if l.startswith("mr: ")]
    code, out, err = runs["path"]
    panel = out + err
    if not (code == 1 and len(panel) == 4 and panel[0] == "template preset owner-heir, in the stored numbering: "
            "wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))" and panel[1].startswith("privacy: every preset's lock "
            "is `after(1260000)`") and panel[2].startswith("tip = ") and panel[3].startswith(
            "mr: create needs a key for every seat:")):
        o.bad(f"facts: the path call's panel is not step3_path_line_panel's four lines: {panel}")
        bad += 1
    if m_legend("Create", "\n".join(panel)) != [L_KEYS_C]:
        o.bad("facts: the path call's panel names flags other than --keys")
        bad += 1
    for name, want in (("row1", R1), ("row1b", R1B), ("row2", R2), ("row3", R3), ("row4", R4), ("row5", R5)):
        got = fail(name)
        if runs[name][0] != 1 or got != [want]:
            o.bad(f"facts: {name}'s failure line is {got}, not the row's")
            bad += 1
    code, out, err = runs["example"]
    if code != 0 or m_ph("\n".join(out + err)) != ["I", "L1", "L2", "L3", "L4", "L6", "L7", "L8", "L9", "L10", "L11", "L12"]:
        o.bad(f"facts: the example's placeholder legend is {m_ph(chr(10).join(out + err))}, not the row's 12 lines")
        bad += 1
    if [l for l in out + err if l.startswith("warning: ") and not m_set_end(l)]:
        o.bad("facts: the example has a warning besides the set-end line")
        bad += 1
    titles = {"creator": "Ann", "heir1": "Ben", "helper1": "Eve"}
    total, cards, other = m_kits(plate_lines(out), titles, ["Owner", "Heir"], ["B", "P"])
    want = [("Ann's kit", "3 plates: the card; seed plate B; key plate for Heir", "kit mk1 plate for seat @1: "),
            ("Ben's kit", "3 plates: the card; seed plate P; key plate for Owner", "kit mk1 plate for seat @0: ")]
    got = [(c[0], c[3], c[4][-1][:27]) for c in cards]
    if total != "Plates to engrave: 6" or got != want or len(other) != 8 or other[0] != "2 kit mk1 plates + 0 extra plates" \
            or other[-1] != "the policy has 2 keys":
        o.bad(f"facts: the example's kit cards are {total}, {got}, {len(other)} other lines, not the row's")
        bad += 1
    code, out, err = runs["executor"]
    total, cards, other = m_kits(plate_lines(out), titles, ["Owner", "Heir"], ["B", "P"])
    shared = "(kits creator, helper1: one plate each)"
    got = {c[0]: (c[2], c[3], any(l.endswith(shared) for l in c[4])) for c in cards}
    if total != "Plates to engrave: 7" or got != {
            "Ann's kit": ("3 plates", "3 plates: the card; seed plate B; key plate for Heir", True),
            "Ben's kit": ("1 plate", "1 plate: seed plate P", False),
            "Eve's kit": ("3 plates", "3 plates: the card; key plates for Owner, Heir", True)}:
        o.bad(f"facts: the executor run's kit cards are {total}, {got}, not the row's")
        bad += 1
    for name in ("example", "executor", "classic"):
        tail = runs[name][1][next(i for i, l in enumerate(runs[name][1]) if l.startswith("kit ")):]
        if any("Δ" in l for l in tail):
            o.bad(f"facts: {name}'s kit, checklist or other lines hold Δ (R-5 says none does)")
            bad += 1
    code, out, err = runs["classic"]
    warns = [l for l in out + err if l.startswith("warning: ") and not m_set_end(l)]
    if code != 0 or len(warns) != 1 or not warns[0].startswith("warning: `--preset classic` repeats rows on this template:"):
        o.bad(f"facts: the classic run's warnings are {warns}, not the row's one")
        bad += 1
    if not bad:
        o.ok("facts: #1D2A3C at 5.8:1 or more on every tile ground, the tag's heir at 4.5:1 or more; mr 922027fe's "
             "path call panel, the five rows' failure lines, the example's 12 placeholder lines and kit cards, the "
             "executor run's kit cards and the classic run's one warning are the rows'; no kit, checklist or other line holds Δ")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("mode", choices=["check", "sentences", "filters"])
    ap.add_argument("--root", default=".")
    ap.add_argument("--plan", default=PLAN)
    ap.add_argument("--tsv", default=TSV)
    ap.add_argument("--wit", default=WIT)
    ap.add_argument("--followups", default=None,
                    help="the follow-ups file (not named here, so ci/code-docs-check.sh keeps it docs)")
    ap.add_argument("--card-mark", default=None,
                    help="check this card mark in place of D24-E34 (2)'s (the gate's red proof)")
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
    check_provisional(o, a.root, plan_text)
    check_existing(o, a.root, plan_text)
    check_names(o, a.root, plan_text)
    check_filters(o, a.root, plan_text)
    check_mutants(o, plan_text)
    check_screen_mutants(o, plan_text)
    check_witnesses(o, a.root, plan_text, a.wit)
    check_quotes(o, a.root, plan_text)
    check_readings(o, plan_text)
    check_open_points(o, a.root, plan_text, a.followups)
    runs = run_mr()
    texts = None if runs is None else {k: v[1] + v[2] for k, v in runs.items()}
    check_fonts(o, a.root, texts, a.card_mark)
    check_facts(o, a.root, runs)
    print(f"plan-walk2-pr3-check: {o.passes} passed, {o.fails} failed")
    return 1 if o.fails else 0


if __name__ == "__main__":
    sys.exit(main())
