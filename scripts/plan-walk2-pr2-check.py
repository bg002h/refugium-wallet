#!/usr/bin/env python3
"""The static checks of the walk-2 PR 2 plan (scripts/plan-gate-walk2-pr2.sh runs it).

Standard library only. From the repo root:

  python3 scripts/plan-walk2-pr2-check.py check [--plan P] [--tsv T] [--wit W] [--root R]
  python3 scripts/plan-walk2-pr2-check.py sentences     (prints the covered sentences)
  python3 scripts/plan-walk2-pr2-check.py filters       (each step's filter, for the gate)

`check` runs, each printing PASS or FAIL lines, and exits 1 on any FAIL:

  coverage   every sentence of the spec regions the plan covers (REGIONS below; a table
             row is one sentence, and each of its cells longer than 60 characters adds
             its own) holds a quote of the coverage map (design/PLAN_walk2_pr2-coverage.tsv);
             every quote occurs in its spec file; every target is a RED row of the
             plan, or an owner tag (R-n, not-this-plan: <owner>, rationale, header,
             provisional, existing:<test in the tree>); every RED row is named by a line.
  impact     the spec header's "Build impact (walk-2 PR 2)" items 1 to 7 each have a
             closure row naming a step the plan defines, whose GREEN commit closes it.
  provisional  P-6 to P-13, P-8b, P-8c, P-18c, P-19 and P-21 each have a row, and the
             spec header's PR 2 list is the one the plan read.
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
  witnesses  every line of the witness map (design/PLAN_walk2_pr2-witnesses.tsv: step,
             row, mutant, state) names a RED row of its step, its mutant is a fragment of
             that row's Catches cell or of the step's "Build mutants" text, its state a
             fragment of the row's Expected cell; every Catches item holds a witness
             line's mutant or a modelled tag; a row named k times in a step's "Build
             mutants" text has at least k witness lines from that text.
  quotes     every text the plan quotes as a spec text (TEXT_QUOTES) occurs in the spec
             and in the plan verbatim.
  readings   R-1 and R-2 cite the brief's adopted M-1 and M-2 with their fix texts; every
             R-n cited is defined.
  e33        erratum D24-E33 (the open points' decisions): the spec's header holds its
             items (1) to (17) and review r1's fold item (18) (E33_FOLD), each marked in
             the text; "Open points, decided by D24-E33" maps OP-1 to OP-17, in
             order, each to its own item, the steps that build it and at least one RED
             row, and names each fold item with its FOLLOWUPS label; each such step cites
             that item in its opening paragraph; every item has a "PROVISIONAL items"
             row; every D24-E33 item the plan cites is in the spec; every OP-n the plan
             cites is mapped.
  facts      Theme.caption is #8FA8C8 and its contrast is §5.1's; the fonts the roles use
             are shipped; Plex Sans's natural line height is 1.3 em (D24-E33 (5)); the check
             mark's path; the BIP-39 block words the rows use (from the registry's bip39
             2.2.2); mr's preset descriptions the cards speak (from the cargo git checkout of
             mnemonic-refugium 922027fe); Slint 1.18.1's FlexboxLayout (D24-E33 (14)).

Not covered (a reviewer's): whether a row's Expected is what the spec means, beyond the
quoted texts and the modelled rules; whether a witness line's state truly shows its
mutant's element; layout values, which only the build measures; whether a screen row can
fail (the build mutants at each GREEN show that).
"""

import argparse
import os
import re
import subprocess
import sys

UI = "design/SPEC_ui_refugium_wallet.md"
FW = "design/SPEC_framework_slint.md"
PLAN = "design/PLAN_walk2_pr2.md"
TSV = "design/PLAN_walk2_pr2-coverage.tsv"
WIT = "design/PLAN_walk2_pr2-witnesses.tsv"

# (file, first line starts with, last line starts with): inclusive line ranges whose
# sentences the plan must cover. The anchors are text, not line numbers, so a spec
# edit elsewhere does not move them; an anchor that is missing fails the check.
REGIONS = [
    (UI, "| `text-muted` | `#B7CBE4` |", "| `text-muted` | `#B7CBE4` |"),
    (UI, "**Type roles** [D24-E19]", "text holds)."),
    (UI, "| 2 People and roles |", "| 3 Seeds and keys |"),
    (UI, "**Numerals** [D24-E18]", "block (§5.5: a title's part)."),
    (UI, "**Each step's page** [D24-E21]", "Titles and intros are not selectable blocks (§5.5)."),
    (UI, "**The action bar** [D24-E21]", "keeps every entry (below)."),
    (UI, "**The rail** [D24-E21]", "Minted. Step 5 has no status. A step with none of these has no status."),
    (UI, "**Step 1's cards** [D24-E22]", "the rest titles, notes and hints)."),
    (UI, "**Step 2's page** [D24-E23]", "had chosen it has no seed again."),
    (UI, "**Seat names** [D24-E23]", "screen of Create shows \"Seat @<j>\" except mr's own text."),
    (UI, "**Step 2's gate** [D24-E23]", "that fails, each its own selectable block (§5.5 [D24-E32 (7)])."),
    (UI, "**An heir's seeds** [D24-E23]", "W-25)."),
    (UI, "**Cleared keys notice** [D24-E23]", "warning icon, and is a selectable block (§5.5 [D24-E32 (7)])."),
    (UI, "seed\". Step 3 shows, after its intro [D24-E24]", "names no `mr` command for making a record."),
    (UI, "**Other Refugium cards** [D24-E24]", "nothing."),
    (UI, "**First-word checks** [D24-E25]", "§5.5)."),
    (UI, "**Gating this round.**", "node state change (a Connect, or Node not reachable, §12.1 row E18): only a change to"),
    (UI, "**Key fields after a change.**", "heir seat holding the creator's key.)"),
    (UI, "| 2 | ticks a letter that is not their seed's block", "| 4 | ticks a first-word check without asking"),
    (UI, "The flow has a step rail of six steps", "gets no intro and no action bar (they are Create's, §8.3)."),
    (FW, "| §5.5 keyboard operation, focus ring", "| §5.5 keyboard operation, focus ring"),
    (FW, "| §5.1/§5.2 tokens |", "| §5.1/§5.2 tokens |"),
]

# In region lines that hold more than the plan's part, only the part after (or
# before) these markers counts.
CLIP = {
    "| `text-muted` | `#B7CBE4` |": ("`#8FA8C8` only for captions", "[D24-E19]"),
    "seed\". Step 3 shows, after its intro [D24-E24]": ("Step 3 shows, after its intro [D24-E24]", "making a record."),
    "| §5.5 keyboard operation, focus ring": ("**One-of-N choices**", "never checkboxes [F-I9]."),
    "The flow has a step rail of six steps": ("The rail discs show I to VI", "(they are Create's, §8.3)."),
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
    tag = re.compile(r"^(R-\d+|not-this-plan: .+|rationale|header|provisional|existing:[a-z0-9_]+)$")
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
    i = spec.find("**Build impact (walk-2 PR 2)**")
    if i < 0:
        o.bad("impact: the spec header has no 'Build impact (walk-2 PR 2)' list")
        return
    body = spec[i : spec.find("\n> The fold table", i)]
    items = re.findall(r"^> (\d+)\. (D24-E\d+):", body, re.M)
    if [n for n, _ in items] != [str(k) for k in range(1, 8)]:
        o.bad(f"impact: the spec's items are {[n for n, _ in items]}, not 1 to 7")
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
        else:
            body = dict(step_sections(plan_text)).get(m.group(1), "")
            if not re.search(rf"closes build\s+impact\s[^.]*\b{n}\b", body):
                o.bad(f"impact: {m.group(1)}'s GREEN commit message does not close item {n}")
                bad += 1
    if not bad:
        o.ok(f"impact: items 1 to 7 each close in their step's GREEN commit (steps {sorted(steps)})")


PROVISIONAL = ["P-6", "P-7", "P-8", "P-8b", "P-8c", "P-9", "P-10", "P-11", "P-12", "P-13", "P-18c", "P-19", "P-21"]


def check_provisional(o, root, plan_text):
    sec = section(plan_text, "## PROVISIONAL items")
    if sec is None:
        o.bad("provisional: no '## PROVISIONAL items' section")
        return
    miss = [p for p in PROVISIONAL if not re.search(rf"^\| {p} \|", sec, re.M)]
    spec = norm(read(root, UI))
    head = spec[spec.find("**Signet walk 2, PR 2 (Create look and flow)"):]
    m = re.search(r"items (P-6 to P-13, [^)]*)\)", head)
    listed = m.group(1) if m else ""
    if miss:
        o.bad(f"provisional: no row for {miss}")
    elif "P-6 to P-13, P-8b, P-18c, P-19 and P-21" not in listed:
        o.bad(f"provisional: the spec header's PR 2 items read {listed!r}, not the plan's list")
    else:
        o.ok(f"provisional: {', '.join(PROVISIONAL)} each have a row (the spec header lists {listed}; P-8c by its r2 fold)")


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

ADD = "Add a participant first."
MAKE = "Make one person the Creator: the one making this setup, who keeps a seed of it."
STEP1_NOTICE = "A change at step 1 cleared every key record at step 3: paste each again there."
CARDS_WAIT = "Mint waits for your answer about other cards (step 3)."
FIRST_WAIT = "Mint waits until you tick each seed's first-word check."
KEYS_WAIT = "Mint waits for a key record for every seat and a synced node (Node: Synced)."
MINT_LINE = "Refugium is minting the card."
D_LIVE = "block 1,260,000, about Oct 2042"
D_NONE = "block 1,260,000"
W = "409 days"
NAMES = {
    "owner-heir": ["Owner", "Heir"],
    "2of3-heir": ["Key 1 of 3", "Key 2 of 3", "Key 3 of 3", "Heir"],
    "3of5-2heirs": ["Key 1 of 5", "Key 2 of 5", "Key 3 of 5", "Key 4 of 5", "Key 5 of 5", "Heir 1", "Heir 2"],
}
SPENDS = {
    "owner-heir": ["Alone, any time", "Alone, from <D>"],
    "2of3-heir": ["With any 1 other key, any time"] * 3 + ["Alone, from <D>"],
    "3of5-2heirs": ["With any 2 other keys, any time"] * 5 + ["Alone, <W> after each deposit", "Alone, from <D>"],
}
ANY_TIME = {"owner-heir": ([0], 1), "2of3-heir": ([0, 1, 2], 2), "3of5-2heirs": ([0, 1, 2, 3, 4], 3)}
LABELS = {"Creator": "Creator", "Co-signer": "Co-signer", "Heir": "Heir", "Executor": "Executor"}
TOKENS = {"Creator": "creator", "Co-signer": "cosigner", "Heir": "heir", "Executor": "helper"}
# BIP-39's English list in blocks of 128 (mr_codec::seeds::block_bounds); the spec quotes
# A, B and P; check_facts reads the rest from the registry copy of bip39 2.2.2 when present.
BLOCKS = {"B": ("avoid", "cable"), "C": ("cactus", "copper"), "D": ("copy", "divide"),
          "O": ("theme", "useful"), "P": ("useless", "zoo")}


def wsh(preset):
    return preset[:-3] if preset.endswith("-tr") else preset


def m_start(mutant=None):
    """A new Create: (rows, the first row's title, step 2's gate reason)."""
    if mutant == "empty-start":
        return (0, None, ADD)
    if mutant == "unroled-start":
        return (1, "New participant", "Pick a role for New participant.")
    return (1, "Creator", "Tick the seeds Creator keeps, or remove them.")


def m_title(role, n, name, removed_before=False, mutant=None):
    if name:
        return name
    if role is None:
        return "New participant"
    if mutant == "token-title":
        return TOKENS[role] if role == "Creator" else f"{TOKENS[role]}{n}"
    if role == "Creator":
        return "Creator"
    if mutant == "no-number":
        return LABELS[role]
    if mutant == "renumber" and removed_before:
        n -= 1
    return f"{LABELS[role]} {n}"


def m_seat(kind, preset, seat, dating, mutant=None):
    if mutant == "tr-none" and preset.endswith("-tr"):
        return None
    base = wsh(preset)
    if seat >= len(NAMES[base]):
        return None
    if kind == "name":
        return f"Seat @{seat}" if mutant == "seat-number" else NAMES[base][seat]
    t = SPENDS[base][seat]
    if mutant == "quorum-off-by-one" and base == "2of3-heir":
        t = t.replace("any 1 other key", "any 2 other keys")
    return t.replace("<D>", D_LIVE if dating == "live" else D_NONE).replace("<W>", W)


def m_heir(preset, filled, mutant=None):
    if mutant == "tr-exempt" and preset.endswith("-tr"):
        return []
    base = wsh(preset)
    seats, thr = ANY_TIME[base]
    if mutant == "threshold-off" and base == "3of5-2heirs":
        thr = 2
    hit = [s for s in filled if s in seats]
    if len(hit) < thr:
        return []
    named = filled if mutant == "names-all-filled" else hit
    return [NAMES[base][s] for s in sorted(named)]


def titles(rows):
    out, count = [], {}
    for role, name, _ in rows:
        n = 0
        if role not in (None, "Creator"):
            count[role] = count.get(role, 0) + 1
            n = count[role]
        out.append(m_title(role, n, name))
    return out


def m_gate(preset, rows, seats, mutant=None):
    """Step 2's gate reason (None: it passes). rows: (role, name, letters)."""
    if not rows:
        return ADD
    t = titles(rows)
    names = NAMES[wsh(preset)]

    def role():
        for i, r in enumerate(rows):
            if r[0] is None:
                return f"Pick a role for {t[i]}."

    def no_creator():
        if not any(r[0] == "Creator" for r in rows):
            return MAKE

    def second():
        c = [i for i, r in enumerate(rows) if r[0] == "Creator"]
        if len(c) > 1:
            i = c[0] if mutant == "first-creator-named" else c[1]
            return f"Only one person can be the Creator: pick another role for {t[i]}."

    def seeds():
        for i, r in enumerate(rows):
            if (r[0] != "Executor" or mutant == "executor-needs-seed") and not r[2]:
                return f"Tick the seeds {t[i]} keeps, or remove them."

    def seat():
        for j, l in enumerate(seats):
            if l is None:
                return f"Choose the seed for {names[j]}."

    def letter():
        for i, r in enumerate(rows):
            for l in sorted(r[2]):
                if l not in seats:
                    return f"Seed {l} in {t[i]}'s kit fills no seat: choose it for a seat, or untick it."

    def heir():
        for i, r in enumerate(rows):
            if r[0] == "Heir":
                filled = [j for j, l in enumerate(seats) if l is not None and l in r[2]]
                hit = m_heir(preset, filled, mutant="names-all-filled" if mutant == "names-all-filled" else None)
                if hit:
                    return (f"An heir cannot keep seeds that spend at any time: {t[i]} keeps the seeds of "
                            f"{', '.join(hit)}. Untick some of them, or pick another role for {t[i]}.")

    order = [role, no_creator, second, seeds, seat, letter, heir]
    if mutant == "seat-first":
        order = [role, no_creator, second, seat, seeds, letter, heir]
    if mutant == "heir-before-letter":
        order = [role, no_creator, second, seeds, seat, heir, letter]
    for f in order:
        r = f()
        if r:
            return r
    return None


def m_notice(events, mutant=None):
    """The cleared-keys notice after events: ("s1", cleared_any), ("s2", [seats that held
    text]), ("open3",). owner-heir's seat names."""
    state = None
    order = []
    for e in events:
        if e[0] == "open3":
            state = None if mutant != "kept-after-open" else state
            order = [] if mutant != "kept-after-open" else order
        elif e[0] == "s1":
            if e[1] or mutant == "any-change" or (mutant == "any-step1-replaces" and state is not None):
                state, order = "step1", []
        else:
            if not e[1] and mutant != "any-change":
                continue
            if state == "step1" and mutant != "step2-replaces":
                continue
            if state == "step1":
                state, order = None, []
            state = "seats"
            order += [s for s in e[1] if s not in order]
    if state is None:
        return None
    if state == "step1":
        return STEP1_NOTICE
    names = NAMES["owner-heir"]
    seq = order if mutant == "change-order" else sorted(order)
    return f"A change cleared the key record of {', '.join(names[s] for s in seq)} at step 3: paste each again there."


GLANCE_G = "This shape has 2 seats. In Guided each seat needs its own seed phrase."
GLANCE_A = "This shape has 2 seats. One seed may fill several seats, with mr's consent at step 4."


def m_glance(state, level, mutant=None):
    """owner_heir() (Ann Creator B, Ben Heir P), Dating::Unknown: (rows, sentence, copy)."""
    seeds = {"before": [None, None], "chosen": ["B", "P"], "ben-b": ["B", "P"]}[state]
    kits = {"Ann": "B", "Ben": "BP" if state == "ben-b" else "P"}
    tok = {"Ann": "creator", "Ben": "heir1"}
    rows = []
    for j, (n, sp) in enumerate(zip(["Owner", "Heir"], ["Alone, any time", f"Alone, from {D_NONE}"])):
        l = seeds[j]
        held = [(tok[k] if mutant == "holders-by-token" else k) for k in ["Ann", "Ben"] if l and l in kits[k]]
        seed = l or ("" if mutant == "empty-seed" else "not chosen")
        rows.append((n, sp, seed, ", ".join(held) or "nobody yet"))
    sentence = GLANCE_G if level == "Guided" else GLANCE_A
    lines = ["Your setup at a glance"] + [f"{r[0]}: spends {r[1]}; seed {r[2]}; held by {r[3]}" for r in rows]
    if mutant != "copy-no-sentence":
        lines.append(sentence)
    return (rows, sentence, "\n".join(lines))


L1 = "mr: create needs a key for every seat: typed @0 at m/270028'/1'/0', typed @1 at m/270028'/1'/1'; `mr` never generates a seed"
L2 = "mr: create needs a key for every seat: typed @10 at m/270028'/1'/10', typed @1 at m/270028'/1'/1'; `mr` never generates a seed"


def m_path(line, j, mutant=None):
    if mutant == "no-at":
        i = line.find(f"typed @{j}")
        if i < 0:
            return None
        rest = line[line.find(" at ", i) + 4 :]
    else:
        key = f"typed @{j} at "
        i = line.find(key)
        if i < 0:
            return None
        rest = line[i + len(key) :]
    stops = [", ", ";"]
    if mutant == "greedy-semicolon":
        stops = [";"]
    if mutant == "comma-only":
        stops = [", "]
    ends = [rest.find(x) for x in stops if rest.find(x) >= 0]
    return rest[: min(ends)] if ends else rest


def m_mint(job, tick, firsts, keys, mutant=None):
    checks = [("job", job, MINT_LINE), ("cards", tick, CARDS_WAIT), ("first", firsts, FIRST_WAIT),
              ("keys", keys, KEYS_WAIT)]
    if mutant == "first-word-before-cards":
        checks = [checks[0], checks[2], checks[1], checks[3]]
    if mutant == "keys-before-ticks":
        checks = [checks[0], checks[3], checks[1], checks[2]]
    if mutant == "job-after-ticks":
        checks = [checks[1], checks[2], checks[0], checks[3]]
    for name, ok, text in checks:
        if (name == "job" and ok) or (name != "job" and not ok):
            return text
    return None


def m_first(seq, ticks, mutant=None):
    """First-word checks after the seat maps in seq, ticking `ticks` after the first."""
    ticked = set()
    order = []
    for k, seats in enumerate(seq):
        order = sorted(set(seats)) if mutant == "alphabetical" else (
            list(seats) if mutant == "per-seat" else list(dict.fromkeys(seats)))
        if mutant != "sticky":
            ticked &= set(seats)
        if k == 0:
            ticked |= set(ticks)
    return (order, sorted(l for l in ticked if l in order))


ROMAN = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"]


def m_kicker(flow, n, mutant=None):
    of = ("VI", "6") if flow == "restore" else ("IX", "9")
    if mutant == "create-of-six" and flow == "create":
        of = ("VI", "9")
    spoken_n = ROMAN[n] if mutant == "spoken-roman" else str(n)
    numeral = str(n) if mutant == "arabic-disc" else ROMAN[n]
    return (f"STEP {ROMAN[n]} OF {of[0]}", f"Step {spoken_n} of {of[1]}", numeral)


def m_rail(preset, gate, cleared, keys, tick, minted, stale, current, mutant=None):
    reached = [True, preset, preset and gate, preset and gate, minted]
    s = ["N"] * 5
    s[0] = "D" if preset else "N"
    s[1] = "D" if gate else "N"
    if cleared:
        s[2] = "A"
    elif keys and (tick or mutant == "done-keys-only"):
        s[2] = "D"
    if mutant == "sticky-attention" and stale:
        s[3] = "A"
    elif minted:
        s[3] = "D"
    elif stale:
        s[3] = "A"
    out = []
    for i in range(5):
        v = s[i] if (reached[i] or (mutant == "attention-unreached" and s[i] == "A")) else "N"
        if mutant == "current-no-status" and i + 1 == current:
            v = "N"
        out.append(v)
    return out


RAIL_TITLES = ["Setup", "People and roles", "Seeds and keys", "Check and mint", "Plate plan"]
PAGE_TITLES = ["Who can spend, and when?", "Who holds each seat?", "Bring each seat's public key",
               "Check, then mint the card", "What each kit gets"]


def m_bar(step, minted, mutant=None):
    back = f"Back to {RAIL_TITLES[step - 2]}" if step > 1 else None
    nxt = (lambda k: f"Continue to {PAGE_TITLES[k - 1]}") if mutant == "page-title-label" else (
        lambda k: f"Continue to {RAIL_TITLES[k - 1]}")
    if step <= 3:
        reason = {1: "PICK", 2: "GATE", 3: "GATE" if mutant == "reason-on-step3" else None}[step]
        return (back, nxt(step + 1), None, reason)
    if step == 4 and not minted:
        return (back, "Mint", None, "MINT")
    if step == 4:
        return (back, nxt(5), None if mutant == "no-mint-when-minted" else "Mint", "MINT")
    return (back, None, None, None)


CARD_TITLES = {"owner-heir": "Owner and heir", "2of3-heir": "2-of-3 and heir", "3of5-2heirs": "3-of-5 and two heirs"}
CARD_LINES = {
    "owner-heir": ["You: any time", "Your heir: from <D>"],
    "2of3-heir": ["Any 2 of 3 keys: any time", "Your heir: from <D>"],
    "3of5-2heirs": ["Any 3 of 5 keys: any time", "Heir 1 alone: <W> after each deposit", "Heir 2 alone: from <D>"],
}
HEIR1 = "Heir 1's wait starts again with each deposit: the key holders must move each deposit within <W>, or heir 1 can spend it."
CARD_BLURBS = {
    "owner-heir": "One seed for you, one for your heir. Simple, and a good first setup.",
    "2of3-heir": "Any two of three keys spend. An heir steps in if the keys are lost.",
    "3of5-2heirs": "Five key holders, and two heirs with different waits.",
}
# mr's preset descriptions (TEMPLATE_PRESETS' third field, mr-codec 922027fe
# `crates/mr-codec/src/app/create.rs` L82-113; each `-tr` form's is its `wsh` form's;
# re-read by check_facts when the cargo git checkout is present).
PRESET_DESC = {
    "owner-heir": "the owner spends any time, the heir after the epoch deadline",
    "2of3-heir": "2-of-3, or the heir after the deadline",
    "3of5-2heirs": "3-of-5, or heir 1 after older(65535) (per UTXO: the quorum refreshes each within about 410 days), "
                   "or heir 2 after the deadline",
}


def m_card(name, dating, mutant=None):
    base = wsh(name)
    title = name if mutant == "name-as-title" else CARD_TITLES[base]
    if name.endswith("-tr") and mutant != "no-taproot" and mutant != "name-as-title":
        title += " (taproot)"
    d = D_LIVE if dating == "live" else D_NONE
    lines = [l.replace("<D>", d).replace("<W>", W) for l in CARD_LINES[base]]
    note = HEIR1.replace("<W>", W) if (base == "3of5-2heirs" or mutant == "heir-note-all") else None
    parts = [CARD_BLURBS[base]] + lines + ([note] if note and mutant != "spoken-no-heir-note" else [])
    parts.append(PRESET_DESC[base])
    spoken = (" " if mutant == "spoken-space-joined" else "\n").join(parts)
    return (title, lines, note, spoken)


def m_per_row(width, mutant=None):
    n = (width if mutant == "no-plus-16" else width + 16) // 276
    return max(1, min(2 if mutant == "max-2" else 3, n))


OWNER_HEIR_ROWS = [("Creator", "Ann", "B"), ("Heir", "Ben", "P")]
# The two spoken descriptions the plan's step1_preset_cards row pins (`Dating::Unknown`),
# written out here, not built by the model.
SPOKEN_OH = ("One seed for you, one for your heir. Simple, and a good first setup.\nYou: any time\n"
             "Your heir: from block 1,260,000\nthe owner spends any time, the heir after the epoch deadline")
SPOKEN_35 = ("Five key holders, and two heirs with different waits.\nAny 3 of 5 keys: any time\n"
             "Heir 1 alone: 409 days after each deposit\nHeir 2 alone: from block 1,260,000\n"
             "Heir 1's wait starts again with each deposit: the key holders must move each deposit within 409 days, "
             "or heir 1 can spend it.\n3-of-5, or heir 1 after older(65535) (per UTXO: the quorum refreshes each "
             "within about 410 days), or heir 2 after the deadline")
MUTANT_ROWS = [
    # (row, model, cases [(args, expected)], mutants, plan values that must occur in the row)
    ("step2_starts_with_one_creator", m_start, [((), (1, "Creator", "Tick the seeds Creator keeps, or remove them."))],
     ["empty-start", "unroled-start"], ["Tick the seeds Creator keeps, or remove them.", "Add a participant first.",
                                        "New participant"]),
    ("step2_row_titles", m_title,
     [(("Creator", 0, "Ann"), "Ann"), (("Creator", 0, ""), "Creator"), (("Co-signer", 1, ""), "Co-signer 1"),
      (("Co-signer", 2, ""), "Co-signer 2"), (("Heir", 1, ""), "Heir 1"), (("Executor", 1, ""), "Executor 1"),
      ((None, 0, ""), "New participant"), (("Co-signer", 2, "", True), "Co-signer 2")],
     ["token-title", "no-number", "renumber"], ["\"Co-signer 1\", \"Co-signer 2\"", "\"Executor 1\"", "cosigner1",
                                                "the other still \"Co-signer 2\""]),
    ("step2_seat_names_and_spends", m_seat,
     [(("name", "owner-heir", 0, "live"), "Owner"),
      (("spends", "owner-heir", 1, "live"), "Alone, from block 1,260,000, about Oct 2042"),
      (("spends", "owner-heir", 1, "none"), "Alone, from block 1,260,000"),
      (("name", "2of3-heir", 2, "live"), "Key 3 of 3"),
      (("spends", "2of3-heir", 0, "live"), "With any 1 other key, any time"),
      (("name", "3of5-2heirs", 5, "live"), "Heir 1"),
      (("spends", "3of5-2heirs", 5, "live"), "Alone, 409 days after each deposit"),
      (("spends", "3of5-2heirs", 0, "live"), "With any 2 other keys, any time"),
      (("name", "owner-heir-tr", 1, "live"), "Heir"),
      (("name", "3of5-2heirs", 7, "live"), None)],
     ["seat-number", "tr-none", "quorum-off-by-one"],
     ["Alone, from block 1,260,000, about Oct 2042", "Alone, 409 days after each deposit",
      "With any 1 other key, any time", "@7 → `None`", "each `-tr` form the same"]),
    ("step2_gate_order", m_gate,
     [(("owner-heir", [], [None, None]), ADD),
      (("owner-heir", [("Creator", "Ann", "B"), (None, "", "")], ["B", None]), "Pick a role for New participant."),
      (("owner-heir", [("Heir", "Ann", "B")], ["B", None]), MAKE),
      (("owner-heir", [("Creator", "Ann", "B"), ("Creator", "Cy", "P")], ["B", "P"]),
       "Only one person can be the Creator: pick another role for Cy."),
      (("owner-heir", [("Creator", "Ann", ""), ("Heir", "Ben", "P")], [None, "P"]),
       "Tick the seeds Ann keeps, or remove them."),
      (("owner-heir", [("Creator", "Ann", "B"), ("Heir", "Ben", "P"), ("Executor", "Eve", "")], ["B", None]),
       "Choose the seed for Heir."),
      (("owner-heir", [("Creator", "Ann", "BC"), ("Heir", "Ben", "P")], ["B", "P"]),
       "Seed C in Ann's kit fills no seat: choose it for a seat, or untick it."),
      (("owner-heir", [("Creator", "Ann", "B"), ("Heir", "Ben", "BP")], ["B", "P"]),
       "An heir cannot keep seeds that spend at any time: Ben keeps the seeds of Owner. Untick some of them, or "
       "pick another role for Ben."),
      (("owner-heir", [("Creator", "Ann", "BC"), ("Heir", "Ben", "BP")], ["B", "P"]),
       "Seed C in Ann's kit fills no seat: choose it for a seat, or untick it."),
      (("owner-heir", OWNER_HEIR_ROWS, ["B", "P"]), None)],
     ["seat-first", "executor-needs-seed", "first-creator-named", "names-all-filled", "heir-before-letter"],
     ["Pick a role for New participant.", "pick another role for Cy.", "Tick the seeds Ann keeps, or remove them.",
      "Choose the seed for Heir.", "Eve (Executor), seats B, none", "Ann (B, C), Ben (B, P), seats B, P",
      "Ben keeps the seeds of Owner. Untick"]),
    ("step2_heir_seeds_rule", m_heir,
     [(("owner-heir", [0, 1]), ["Owner"]), (("owner-heir", [1]), []), (("2of3-heir", [1]), []),
      (("2of3-heir", [1, 2]), ["Key 2 of 3", "Key 3 of 3"]), (("3of5-2heirs", [1, 2]), []),
      (("3of5-2heirs", [1, 2, 3]), ["Key 2 of 5", "Key 3 of 5", "Key 4 of 5"]), (("3of5-2heirs", [5, 6]), []),
      (("owner-heir-tr", [0]), ["Owner"]), (("3of5-2heirs-tr", [0, 1, 2, 6]), ["Key 1 of 5", "Key 2 of 5", "Key 3 of 5"])],
     ["names-all-filled", "threshold-off", "tr-exempt"],
     ["`owner-heir` [0, 1] → [0]", "`3of5-2heirs` [1, 2] → []", "`owner-heir-tr` [0] → [0]",
      "Key 2 of 5, Key 3 of 5, Key 4 of 5", "`3of5-2heirs-tr` [0, 1, 2, 6] → [0, 1, 2]"]),
    ("step2_cleared_notice", m_notice,
     [(([("s2", [1])],), "A change cleared the key record of Heir at step 3: paste each again there."),
      (([("s2", [1]), ("s2", [0])],), "A change cleared the key record of Owner, Heir at step 3: paste each again there."),
      (([("s2", [1]), ("s2", [0]), ("s1", True)],), STEP1_NOTICE),
      (([("s1", True), ("s2", [0])],), STEP1_NOTICE),
      (([("s2", [1]), ("open3",)],), None),
      (([("s2", [])],), None),
      (([("s2", [0]), ("s2", [1]), ("s1", False)],),
       "A change cleared the key record of Owner, Heir at step 3: paste each again there.")],
     ["change-order", "step2-replaces", "kept-after-open", "any-change", "any-step1-replaces"],
     ["of Heir at step 3", "of Owner, Heir at step 3", STEP1_NOTICE, "`open_step(3)` → `None`",
      "(no key typed): seat 1 chooses O → `None`",
      "seat 0 chooses C and seat 1 chooses O",
      "(a step 1 change; both key fields show the Cleared text, none holds text) → still "
      "\"A change cleared the key record of Owner, Heir at step 3: paste each again there.\""]),
    ("step2_glance", m_glance,
     [(("before", "Guided"), ([("Owner", "Alone, any time", "not chosen", "nobody yet"),
                              ("Heir", "Alone, from block 1,260,000", "not chosen", "nobody yet")], GLANCE_G,
                             "Your setup at a glance\nOwner: spends Alone, any time; seed not chosen; held by nobody yet\n"
                             "Heir: spends Alone, from block 1,260,000; seed not chosen; held by nobody yet\n" + GLANCE_G)),
      (("chosen", "Guided"), ([("Owner", "Alone, any time", "B", "Ann"), ("Heir", "Alone, from block 1,260,000", "P", "Ben")],
                              GLANCE_G, "Your setup at a glance\nOwner: spends Alone, any time; seed B; held by Ann\n"
                              "Heir: spends Alone, from block 1,260,000; seed P; held by Ben\n" + GLANCE_G)),
      (("ben-b", "Guided"), ([("Owner", "Alone, any time", "B", "Ann, Ben"), ("Heir", "Alone, from block 1,260,000", "P", "Ben")],
                             GLANCE_G, "Your setup at a glance\nOwner: spends Alone, any time; seed B; held by Ann, Ben\n"
                             "Heir: spends Alone, from block 1,260,000; seed P; held by Ben\n" + GLANCE_G)),
      (("chosen", "Advanced"), ([("Owner", "Alone, any time", "B", "Ann"), ("Heir", "Alone, from block 1,260,000", "P", "Ben")],
                                GLANCE_A, "Your setup at a glance\nOwner: spends Alone, any time; seed B; held by Ann\n"
                                "Heir: spends Alone, from block 1,260,000; seed P; held by Ben\n" + GLANCE_A))],
     ["holders-by-token", "copy-no-sentence", "empty-seed"],
     ["\"not chosen\", \"nobody yet\"", "\"Ann, Ben\"", GLANCE_G, GLANCE_A,
      "Your setup at a glance\\nOwner: spends Alone, any time; seed B; held by Ann\\nHeir: spends Alone, from block "
      "1,260,000; seed P; held by Ben\\nThis shape has 2 seats."]),
    ("step3_seat_path_parse", m_path,
     [((L1, 0), "m/270028'/1'/0'"), ((L1, 1), "m/270028'/1'/1'"), ((L1, 2), None), ((L2, 1), "m/270028'/1'/1'")],
     ["greedy-semicolon", "comma-only", "no-at"],
     [L1, "\"typed @10 at m/270028'/1'/10', typed @1 at m/270028'/1'/1';\"", "`seat_path(L1, 2)` `None`"]),
    ("mint_gate_order", m_mint,
     [((True, False, False, False), MINT_LINE), ((False, False, False, False), CARDS_WAIT),
      ((False, True, False, False), FIRST_WAIT), ((False, True, True, False), KEYS_WAIT),
      ((False, True, True, True), None), ((False, False, True, False), CARDS_WAIT), ((True, True, True, True), MINT_LINE)],
     ["first-word-before-cards", "keys-before-ticks", "job-after-ticks"],
     [MINT_LINE, CARDS_WAIT, FIRST_WAIT, KEYS_WAIT, "with the tick unticked and a key missing → the other-cards text"]),
    ("first_word_checks_rule", m_first,
     [(([["C", "B", "C", "P"]], ["C", "P"]), (["C", "B", "P"], ["C", "P"])),
      (([["C", "B", "C", "P"], ["C", "B", "C", "O"]], ["C", "P"]), (["C", "B", "O"], ["C"])),
      (([["C", "B", "C", "P"], ["C", "B", "C", "O"], ["C", "B", "C", "P"]], ["C", "P"]), (["C", "B", "P"], ["C"]))],
     ["alphabetical", "per-seat", "sticky"],
     ["seats C, B, C, P", "C (ticked), B, O (unticked), P gone", "P unticked", "between cactus and copper",
      "between avoid and cable", "between useless and zoo"]),
    ("create_kickers_and_numerals", m_kicker,
     [(("create", 1), ("STEP I OF IX", "Step 1 of 9", "I")), (("create", 2), ("STEP II OF IX", "Step 2 of 9", "II")),
      (("create", 5), ("STEP V OF IX", "Step 5 of 9", "V")), (("restore", 6), ("STEP VI OF VI", "Step 6 of 6", "VI")),
      (("create", 9), ("STEP IX OF IX", "Step 9 of 9", "IX"))],
     ["arabic-disc", "spoken-roman", "create-of-six"],
     ["\"STEP I OF IX\"", "\"STEP II OF IX\"", "\"STEP V OF IX\"", "\"Step 2 of 9\"", "\"STEP VI OF VI\"",
      "\"Step 6 of 6\"", "numerals \"I\" to \"IX\""]),
    ("create_rail_statuses", m_rail,
     [((False, False, False, False, False, False, False, 1), ["N"] * 5),
      ((True, False, False, False, False, False, False, 1), ["D", "N", "N", "N", "N"]),
      ((True, True, False, False, False, False, False, 2), ["D", "D", "N", "N", "N"]),
      ((True, True, False, True, False, False, False, 3), ["D", "D", "N", "N", "N"]),
      ((True, True, False, True, True, False, False, 3), ["D", "D", "D", "N", "N"]),
      ((True, False, True, False, True, False, False, 2), ["D", "N", "N", "N", "N"]),
      ((True, True, True, True, True, False, False, 2), ["D", "D", "A", "N", "N"]),
      ((True, True, False, True, True, True, False, 4), ["D", "D", "D", "D", "N"]),
      ((True, True, False, True, True, False, True, 3), ["D", "D", "D", "A", "N"]),
      ((True, True, False, True, True, True, True, 4), ["D", "D", "D", "D", "N"])],
     ["attention-unreached", "done-keys-only", "sticky-attention", "current-no-status"],
     ["a new model → all `None`", "step 1 `Done` (it is the current step", "3 `Attention`", "4 `Attention`",
      "Mint again → 4 `Done`", "(gate failing) → 2 `None`, 3 `None` (not reached)"]),
    ("create_action_bar", m_bar,
     [((1, False), (None, "Continue to People and roles", None, "PICK")),
      ((2, False), ("Back to Setup", "Continue to Seeds and keys", None, "GATE")),
      ((3, False), ("Back to People and roles", "Continue to Check and mint", None, None)),
      ((4, False), ("Back to Seeds and keys", "Mint", None, "MINT")),
      ((4, True), ("Back to Seeds and keys", "Continue to Plate plan", "Mint", "MINT")),
      ((5, True), ("Back to Check and mint", None, None, None))],
     ["page-title-label", "no-mint-when-minted", "reason-on-step3"],
     ["\"Continue to People and roles\"", "\"Back to Setup\"", "\"Continue to Seeds and keys\"",
      "\"Back to People and roles\", \"Continue to Check and mint\" enabled, no reason", "\"Continue to Plate plan\"",
      "\"Back to Check and mint\", no primary", "Pick a shape for this setup first."]),
    ("step1_preset_cards", m_card,
     [(("owner-heir", "none"), ("Owner and heir", ["You: any time", "Your heir: from block 1,260,000"], None,
                                SPOKEN_OH)),
      (("2of3-heir", "none"), ("2-of-3 and heir", ["Any 2 of 3 keys: any time", "Your heir: from block 1,260,000"], None,
                               "Any two of three keys spend. An heir steps in if the keys are lost.\n"
                               "Any 2 of 3 keys: any time\nYour heir: from block 1,260,000\n"
                               "2-of-3, or the heir after the deadline")),
      (("3of5-2heirs", "none"), ("3-of-5 and two heirs", ["Any 3 of 5 keys: any time",
                                 "Heir 1 alone: 409 days after each deposit", "Heir 2 alone: from block 1,260,000"],
                                 HEIR1.replace("<W>", W), SPOKEN_35)),
      (("owner-heir-tr", "none"), ("Owner and heir (taproot)", ["You: any time", "Your heir: from block 1,260,000"], None,
                                   SPOKEN_OH)),
      (("owner-heir", "live"), ("Owner and heir", ["You: any time", "Your heir: from block 1,260,000, about Oct 2042"],
                                None, "One seed for you, one for your heir. Simple, and a good first setup.\n"
                                "You: any time\nYour heir: from block 1,260,000, about Oct 2042\n"
                                "the owner spends any time, the heir after the epoch deadline"))],
     ["no-taproot", "heir-note-all", "name-as-title", "spoken-no-heir-note", "spoken-space-joined"],
     ["\"Owner and heir (taproot)\"", "\"Heir 1 alone: 409 days after each deposit\"",
      "\"Your heir: from block 1,260,000, about Oct 2042\"", HEIR1.replace("<W>", W),
      SPOKEN_OH.replace("\n", "\\n"), SPOKEN_35.replace("\n", "\\n")]),
    ("create_step1_cards_per_row", m_per_row,
     [((536,), 2), ((535,), 1), ((812,), 3), ((811,), 2), ((1546,), 3)],
     ["no-plus-16", "max-2"], ["W 536 → 2 cards a row, 535 → 1, 812 → 3, 811 → 2", "at 1890, 3 per row"]),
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


TEXT_QUOTES = [
    "STEP <n in Roman> OF IX", "Step <n> of 9", "STEP <n in Roman> OF VI", "Step <n> of 6",
    "Pick a shape for this setup first.", CARDS_WAIT, FIRST_WAIT, ADD, MAKE, STEP1_NOTICE,
    "No other mr1 or md1 card of mine is on these paths",
    "Go back to any step you have reached: what you entered is kept, also through Back to start, until you close Refugium.",
    "Tick a seed letter for a person above first.", "Choose the seed that fills each seat.",
    "Add each person who keeps a seed, starting with yourself. Pick their role and type their name.",
    "Refugium cannot see your seeds, so it cannot check their letters. Tick each line once that seed's holder has "
    "checked that its first word falls between the two words shown:",
    "One seed for you, one for your heir. Simple, and a good first setup.",
    "Show the letter table", "Hide the letter table", "How this heir's card is kept", "Seeds this person keeps",
    "Your setup at a glance", "Export each seat's key at this path", "Other Refugium cards", "M5 12l5 5 9-10",
    "Owner and heir", "2-of-3 and heir", "3-of-5 and two heirs",
    "In Guided each seat has its own seed.", "Who can spend, and when?", "Who holds each seat?",
    "Check, then mint the card", "What each kit gets", "Key record",
    "mr: `--heir-card` value 1: the executor names no helper role (the run declares no helper role)",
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


READINGS = {
    "R-1": ("M-1", "the seats of that list it fills, in seat order"),
    "R-2": ("M-2", "under every Creator row after the first"),
}


def check_readings(o, plan_text):
    """The brief's adopted readings: R-1 and R-2 cite walk2-pr2-spec-r3-deferred-minors'
    M-1 and M-2 and carry their fix texts (FOLLOWUPS is not on CI's code-docs list, so the
    entry itself is checked by the author's report, not here); every R-n cited is defined."""
    sec = section(plan_text, "## Readings adopted") or ""
    bad = 0
    for r, (m, quote) in READINGS.items():
        item = re.search(rf"^- \*\*{r}\*\*(.*?)(?=^- \*\*R-|\Z)", sec, re.M | re.S)
        text = norm(item.group(1)) if item else ""
        if "walk2-pr2-spec-r3-deferred-minors" not in text or m not in text or quote not in text:
            o.bad(f"readings: {r} does not cite walk2-pr2-spec-r3-deferred-minors {m} with {quote!r}")
            bad += 1
    defined = set(re.findall(r"^- \*\*(R-\d+)\*\*", sec, re.M))
    cited = set(re.findall(r"\bR-\d+\b", plan_text))
    for r in sorted(cited - defined):
        o.bad(f"readings: {r} is cited but not defined")
        bad += 1
    if not bad:
        o.ok(f"readings: R-1 and R-2 carry the brief's M-1 and M-2; {len(defined)} readings, every cited one defined")


E33_ITEMS = 17  # OP-1 to OP-17, items (1) to (17)
# Items a review fold added (no OP): item number -> its FOLLOWUPS label (review r1's fold).
E33_FOLD = {18: "R1-1", 19: "STOP2-1"}
E33_ALL = set(range(1, E33_ITEMS + 1)) | set(E33_FOLD)
CITE = re.compile(r"D24-E33 ((?:\(\d+\)(?:,? and |, | to )?)+)")


def e33_cited(text):
    """The D24-E33 item numbers a text cites: "D24-E33 (8), (9) and (16)" or "(1) to (6)"."""
    out = set()
    for m in CITE.finditer(text):
        nums = [int(n) for n in re.findall(r"\((\d+)\)", m.group(1))]
        seps = re.findall(r"\)(,? and |, | to )\(", m.group(1))
        out.update(nums)
        for k, sep in enumerate(seps):
            if sep == " to ":
                out.update(range(nums[k], nums[k + 1] + 1))
    return out


def check_e33(o, root, plan_text):
    """Erratum D24-E33 decides OP-1 to OP-17: the spec holds its items; the plan's
    "Open points, decided by D24-E33" maps each OP-n to item (n), the steps that build it
    and its rows; each such step cites the item in its opening paragraph; every item the
    plan cites exists; every OP-n the plan cites is mapped."""
    spec = read(root, UI)
    bad = 0
    i = spec.find("**Walk-2 PR 2's open points: erratum D24-E33**")
    j = spec.find("**Build impact (walk-2 PR 2)**", i)
    if i < 0 or j < 0:
        o.bad("e33: the spec header has no erratum D24-E33 before 'Build impact (walk-2 PR 2)'")
        return
    items = {int(n) for n in re.findall(r"^> (?:D24-E33 )?\((\d+)\) \(OP-", spec[i:j], re.M)}
    for n, label in E33_FOLD.items():
        if re.search(rf"^> \({n}\) \({re.escape(label)}\): ", spec[i:j], re.M):
            items.add(n)
    if items != E33_ALL:
        o.bad(f"e33: the spec's D24-E33 holds items {sorted(items)}, not {sorted(E33_ALL)}")
        bad += 1
    body = spec[j:]
    marked = {int(n) for n in re.findall(r"\[D24-E33 \((\d+)\)\]", body)}
    if marked != E33_ALL:
        o.bad(f"e33: the spec's text marks items {sorted(marked)} [D24-E33 (n)], not {sorted(E33_ALL)}")
        bad += 1
    # Every item has a PROVISIONAL row (its switch in the build); a fold's item is named,
    # with its FOLLOWUPS label, in the open points' section.
    prov = section(plan_text, "## PROVISIONAL items") or ""
    for n in sorted(E33_ALL):
        if not re.search(rf"^\| D24-E33 \({n}\) \| S\d", prov, re.M):
            o.bad(f"e33: D24-E33 ({n}) has no row in 'PROVISIONAL items'")
            bad += 1
    ops = section(plan_text, "## Open points, decided by D24-E33") or ""
    for n, label in E33_FOLD.items():
        if f"D24-E33 ({n})" not in ops or f'"{label} [PR 2' not in ops:
            o.bad(f"e33: 'Open points, decided by D24-E33' does not name D24-E33 ({n}) and its line {label}")
            bad += 1
    cited = e33_cited(plan_text)
    for n in sorted(cited - items):
        o.bad(f"e33: the plan cites D24-E33 ({n}), which the spec's D24-E33 does not hold")
        bad += 1
    sec = section(plan_text, "## Open points, decided by D24-E33") or ""
    found = re.findall(r"^- \*\*OP-(\d+)\*\* → D24-E33 \((\d+)\) \(([^)]*)\)(.*?)(?=^- \*\*OP-|\Z)", sec, re.M | re.S)
    nums = [int(a) for a, _, _, _ in found]
    if nums != list(range(1, E33_ITEMS + 1)):
        o.bad(f"e33: 'Open points, decided by D24-E33' maps OP {nums}, not 1 to {E33_ITEMS}")
        bad += 1
    steps = dict(step_sections(plan_text))
    red = {name for name, _ in plan_rows(plan_text)}
    for a, b, where, rest in found:
        if a != b:
            o.bad(f"e33: OP-{a} maps to D24-E33 ({b}), not ({a})")
            bad += 1
        for st in re.findall(r"S\d", where):
            first = steps[st].split("\n\n")[1] if st in steps and steps[st].count("\n\n") else ""
            if st not in steps:
                o.bad(f"e33: OP-{a} names step {st}, which the plan does not define")
                bad += 1
            elif int(b) not in e33_cited(norm(first)):
                o.bad(f"e33: OP-{a} → D24-E33 ({b}) names {st}, whose opening paragraph does not cite it")
                bad += 1
        rows = re.findall(r"`([a-z][a-z0-9_]*)`", rest.split("Row")[-1]) if "Row" in rest else []
        if not rows or any(r not in red for r in rows):
            o.bad(f"e33: OP-{a}'s rows {rows} are not all RED rows of the plan")
            bad += 1
    defined = {f"OP-{a}" for a, _, _, _ in found}
    for c in sorted(set(re.findall(r"\bOP-\d+\b", plan_text)) - defined):
        o.bad(f"e33: {c} is cited but not mapped")
        bad += 1
    if not bad:
        o.ok(f"e33: the spec's D24-E33 holds items (1) to ({max(E33_ALL)}), each marked in its text and a PROVISIONAL row; OP-1 to "
             f"OP-{E33_ITEMS} each map to their item, the steps that cite it and their rows; the plan's "
             f"{len(cited)} cited items exist")


def check_facts(o, root):
    """Facts the plan states about the tree, measured: the kicker colour token, the shipped
    font weights the roles use, Plex Sans's natural line height (D24-E33 (5)), the check mark's
    path, the contrast figures §5.1 gives for #8FA8C8, and the block words the rows use."""
    import struct
    theme = read(root, "crates/mr-gui/ui/theme.slint")
    tok = dict(re.findall(r"out property <color> ([a-z-]+): (#[0-9A-Fa-f]{6});", theme))
    bad = 0
    if tok.get("caption", "").upper() != "#8FA8C8":
        o.bad(f"facts: Theme.caption is {tok.get('caption')}, not #8FA8C8")
        bad += 1

    def lum(h):
        c = [int(h[i : i + 2], 16) / 255 for i in (1, 3, 5)]
        c = [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c]
        return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]

    def ratio(a, b):
        la, lb = lum(a), lum(b)
        return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)

    for bg, want in (("ground", 8.1), ("glow", 5.9), ("panel", 7.4)):
        r = ratio("#8FA8C8", tok[bg])
        if abs(r - want) > 0.05:
            o.bad(f"facts: #8FA8C8 on {bg} is {r:.2f}:1, the spec says {want}:1")
            bad += 1
    fonts = os.listdir(os.path.join(root, "crates/mr-gui/ui/fonts"))
    for f in ["IBMPlexSans-400.ttf", "IBMPlexSans-500.ttf", "IBMPlexSans-600.ttf", "Cinzel-600.ttf",
              "IBMPlexMono-Regular.ttf"]:
        if f not in fonts:
            o.bad(f"facts: the font {f} the type roles need is not shipped")
            bad += 1
    data = open(os.path.join(root, "crates/mr-gui/ui/fonts/IBMPlexSans-400.ttf"), "rb").read()
    n = struct.unpack(">H", data[4:6])[0]
    tables = {}
    for k in range(n):
        tag, _, off, ln = struct.unpack(">4sIII", data[12 + 16 * k : 28 + 16 * k])
        tables[tag.decode()] = data[off : off + ln]
    upm = struct.unpack(">H", tables["head"][18:20])[0]
    asc, desc, gap = struct.unpack(">hhh", tables["hhea"][4:10])
    if (asc - desc + gap) / upm != 1.3:
        o.bad(f"facts: Plex Sans's natural line height is {(asc - desc + gap) / upm} em, not 1.3 (D24-E33 (5))")
        bad += 1
    if 'check: "M5 12l5 5 9-10"' not in read(root, "crates/mr-gui/ui/wizard/parts.slint"):
        o.bad("facts: WizIcons.check is not M5 12l5 5 9-10")
        bad += 1
    import glob
    reg = glob.glob(os.path.expanduser("~/.cargo/registry/src/*/bip39-2.2.2/src/language/english.rs"))
    if reg:
        words = re.findall(r'"([a-z]+)"', open(reg[0]).read())
        for l, (a, b) in BLOCKS.items():
            i = ord(l) - 65
            if (words[128 * i], words[128 * i + 127]) != (a, b):
                o.bad(f"facts: block {l} is {words[128 * i]} … {words[128 * i + 127]}, not {a} … {b}")
                bad += 1
    else:
        print("NOTE facts: no registry copy of bip39 2.2.2: the block words are not re-read")
    src = glob.glob(os.path.expanduser("~/.cargo/git/checkouts/mnemonic-refugium-*/922027f/crates/mr-codec/src/app/create.rs"))
    if src:
        text = open(src[0]).read()
        for name, desc in PRESET_DESC.items():
            for n in (name, name + "-tr"):
                m = re.search(r'\(\s*"' + re.escape(n) + r'",\s*"[^"]*",\s*"([^"]*)",\s*\)', text)
                if not m or m.group(1) != desc:
                    o.bad(f"facts: mr's description of {n} is {m.group(1) if m else None!r}, not {desc!r}")
                    bad += 1
    else:
        print("NOTE facts: no cargo git checkout of mnemonic-refugium 922027fe: mr's descriptions are not re-read")
    be = glob.glob(os.path.expanduser("~/.cargo/registry/src/*/i-slint-compiler-1.18.1/builtin_elements.rs"))
    if be:
        if "Use `FlexboxLayout` when the items should wrap" not in open(be[0]).read():
            o.bad("facts: Slint 1.18.1's builtin_elements.rs has no wrapping FlexboxLayout (D24-E33 (14))")
            bad += 1
    else:
        print("NOTE facts: no registry copy of i-slint-compiler 1.18.1: FlexboxLayout is not re-read")
    if not bad:
        o.ok("facts: Theme.caption #8FA8C8 (8.07, 5.90, 7.42:1 on ground, glow, panel); the role fonts shipped; "
             "Plex Sans line height 1.3 em; the check mark path; the block words; mr's preset descriptions; "
             "Slint 1.18.1's FlexboxLayout")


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
    check_provisional(o, a.root, plan_text)
    check_existing(o, a.root, plan_text)
    check_names(o, a.root, plan_text)
    check_filters(o, a.root, plan_text)
    check_mutants(o, plan_text)
    check_screen_mutants(o, plan_text)
    check_witnesses(o, a.root, plan_text, a.wit)
    check_quotes(o, a.root, plan_text)
    check_readings(o, plan_text)
    check_e33(o, a.root, plan_text)
    check_facts(o, a.root)
    print(f"plan-walk2-pr2-check: {o.passes} passed, {o.fails} failed")
    return 1 if o.fails else 0


if __name__ == "__main__":
    sys.exit(main())
