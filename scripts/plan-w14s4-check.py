#!/usr/bin/env python3
"""plan-w14s4-check.py: machine checks of the W-14 stage-4 build plan (its static part).

Reads (paths from the environment):
  PLAN, SPEC, COV, FOLLOWUPS   the plan, the spec, the coverage TSV, the follow-ups file
Usage: plan-w14s4-check.py [--want-post-edits] [--filters]
  --filters  also print one line per FILTER (group crate binary feature n names...) for the gate
Run from the repository root. Exit 0 = all ok; exit 1 = at least one `FAIL` line printed.

Checks:
 1. the plan's row index equals the spec's tests (S4-3's table and S4-17's) plus the plan's
    `ADDED <row> <follow-up>` rows (each follow-up must exist), none twice;
 2. no `CHANGE` line (S4-3 and S4-17 both say no existing test changes);
 3. every FILTER line (`FILTER <group> <crate> <binary> <none|sitting> <names>`) names only
    index rows of its group and crate; every index row is in exactly one FILTER; GREENONLY
    names are index rows;
 4. the coverage TSV (quote, section, rows[, line]): the spec units of S4-1..S4-12 and S4-16
    (98) each have a line whose quote occurs in it; each quote occurs exactly once in the spec
    (a fourth field pins a line for a sentence the spec repeats); each row is an index row,
    `existing:<fn>` (a name in a spec `tests` block), `GATE:<id>` (an mr-cmd id, `cargo-gate`
    or `texts`), `STEP:<group>` (a `### <group>:` heading of the plan) or `NOT:<owner>`;
    every spec test is used; `ITEM 1..13` (S4-20) and `ERRATUM S4-E1..E9` (S4-18) have lines;
 5. every `## w14s4-` FOLLOWUPS entry has a `DISP <name> <applied|parked|closed> ...` line and
    every DISP line names an entry;
 6. `EDIT <id> :: <old> :: <new>`: the spec holds the old text (before) or the new (after,
    with --want-post-edits only the new).
Does not check: whether a row's expectation is what the spec means.
"""
import os
import re
import sys

fails = 0
UNITS = 98


def fail(msg):
    global fails
    fails += 1
    print("FAIL", msg)


def env(k):
    v = os.environ.get(k)
    if not v:
        print("FAIL missing environment variable", k)
        sys.exit(1)
    return v


post = "--want-post-edits" in sys.argv
show_filters = "--filters" in sys.argv
plan = open(env("PLAN"), encoding="utf-8").read()
spec = open(env("SPEC"), encoding="utf-8").read()
cov = open(env("COV"), encoding="utf-8").read()
fu = open(env("FOLLOWUPS"), encoding="utf-8").read()
lines = spec.split("\n")


def sec(a, b):
    s = next(i for i, l in enumerate(lines) if l.startswith(a))
    e = next((i for i, l in enumerate(lines) if l.startswith(b)), len(lines))
    return s, e


# ---- the spec's test tables ---------------------------------------------------------------
spec_rows = {}
for a, b in (("## S4-3 ", "## S4-4 "), ("## S4-17 ", "## S4-18 ")):
    s, e = sec(a, b)
    for l in lines[s:e]:
        m = re.match(r"^\| (w14s4_[a-z_0-9]+) \|", l)
        if m:
            spec_rows[m.group(1)] = True
if len(spec_rows) != 18:
    fail(f"spec has {len(spec_rows)} w14s4_ test rows in S4-3 and S4-17, expected 18")

# ---- 1. row index -------------------------------------------------------------------------
idx = {}
for m in re.finditer(r"^\| `(w14s4_[a-z_0-9]+)` \| (mr-codec|mr-gui) \| ([AB]\d) \|$", plan, re.M):
    if m.group(1) in idx:
        fail(f"row {m.group(1)} twice in the index")
    idx[m.group(1)] = (m.group(2), m.group(3))
heads = re.findall(r"^## (w14s4-[a-z0-9-]+)$", fu, re.M)
added = {}
for m in re.finditer(r"^ADDED (w14s4_[a-z_0-9]+) (w14s4-[a-z0-9-]+)$", plan, re.M):
    added[m.group(1)] = m.group(2)
    if m.group(2) not in heads:
        fail(f"ADDED row {m.group(1)} cites {m.group(2)}, which is no FOLLOWUPS entry")
want = set(spec_rows) | set(added)
if set(spec_rows) & set(added):
    fail(f"ADDED rows already in the spec: {sorted(set(spec_rows) & set(added))}")
if set(idx) != want:
    fail(f"index rows differ from spec plus ADDED: only in plan {sorted(set(idx) - want)}, "
         f"only in spec/ADDED {sorted(want - set(idx))}")

# ---- 2. CHANGE ----------------------------------------------------------------------------
if re.search(r"^CHANGE", plan, re.M):
    fail("the plan has a CHANGE line; S4-3 and S4-17 say no existing test changes")

# ---- 3. FILTER lines ----------------------------------------------------------------------
green_only = set(re.findall(r"^GREENONLY (w14s4_[a-z_0-9]+)$", plan, re.M))
for g in green_only:
    if g not in idx:
        fail(f"GREENONLY names {g}, not an index row")
used = []
filters = []
for m in re.finditer(r"^FILTER ([AB]\d) (mr-codec|mr-gui) ([a-z_0-9]+) (none|sitting) ((?:w14s4_[a-z_0-9]+ ?)+)$",
                     plan, re.M):
    g, c, b, f, names = m.groups()
    nl = names.split()
    filters.append((g, c, b, f, nl))
    for n in nl:
        used.append(n)
        if n not in idx:
            fail(f"FILTER {g} names {n}, not an index row")
        elif idx[n] != (c, g):
            fail(f"FILTER {g} names {n}, whose index entry is {idx[n]}")
if sorted(used) != sorted(idx):
    fail(f"FILTER names differ from the index: {sorted(set(idx) ^ set(used))}")
if len(used) != len(set(used)):
    fail("a FILTER name twice")
if show_filters:
    for g, c, b, f, nl in filters:
        print("FILTER", g, c, b, f, len(nl), " ".join(nl))

# ---- 4. coverage map ----------------------------------------------------------------------
units, cur, fence, start = [], [], False, None


def flush():
    global cur, start
    if cur:
        units.append((start + 1, "\n".join(cur)))
    cur, start = [], None


for a, b in (("## S4-1 ", "## S4-13 "), ("## S4-16 ", "## S4-17 ")):
    s, e = sec(a, b)
    for i in range(s, e):
        l = lines[i]
        if l.startswith("```"):
            if not fence:
                flush()
                fence, cur, start = True, [l], i
                continue
            cur.append(l)
            fence = False
            flush()
            continue
        if fence:
            cur.append(l)
            continue
        if l.startswith("#") or not l.strip():
            flush()
            continue
        if re.match(r"^\|[-| ]+\|$", l):
            continue
        if re.match(r"^(- |\d+\. |\|)", l):
            flush()
        if start is None:
            start = i
        cur.append(l)
    flush()
if len(units) != UNITS:
    fail(f"the spec has {len(units)} units in S4-1..S4-12 and S4-16, the plan was written for {UNITS}")
gate_ids = set(re.findall(r"^```mr-cmd (\S+)", spec, re.M)) | {"cargo-gate", "texts"}
test_names = set()
for blk in re.findall(r"^```tests [^\n]*\n(.*?)^```", spec, re.M | re.S):
    test_names |= set(blk.split())
groups = set(re.findall(r"^### ([AB]\d)\b", plan, re.M))
covered, rows_used = set(), set()
for n, raw in enumerate(l for l in cov.split("\n") if l):
    parts = raw.split("\t")
    if len(parts) not in (3, 4):
        fail(f"coverage line {n + 1} does not have 3 or 4 fields")
        continue
    q, sc, rows = parts[:3]
    pin = int(parts[3]) if len(parts) == 4 else None
    c = spec.count(q)
    if pin is None and c != 1:
        fail(f"coverage quote on line {n + 1} occurs {c} times in the spec (need 1): {q[:50]!r}")
        continue
    if pin is not None:
        if q not in lines[pin - 1]:
            fail(f"coverage line {n + 1}: the quote is not at spec line {pin}")
            continue
        hit = [i for i, (ln, t) in enumerate(units) if ln == pin]
    else:
        hit = [i for i, (ln, t) in enumerate(units) if q in t]
    if len(hit) != 1:
        fail(f"coverage quote on line {n + 1} is in {len(hit)} units: {q[:50]!r}")
        continue
    covered.add(hit[0])
    for r in rows.split(","):
        if r.startswith("NOT:"):
            if len(r) < 8:
                fail(f"coverage line {n + 1}: NOT: without an owner")
        elif r.startswith("existing:"):
            rows_used.add(r[9:])
            if r[9:] not in test_names:
                fail(f"coverage line {n + 1}: {r[9:]} is in no spec `tests` block")
        elif r.startswith("GATE:"):
            if r[5:] not in gate_ids:
                fail(f"coverage line {n + 1}: {r} is not a spec gate row")
        elif r.startswith("STEP:"):
            if r[5:] not in groups and r[5:] != "B7":
                fail(f"coverage line {n + 1}: {r} names no plan group")
        elif r in idx:
            rows_used.add(r)
        else:
            fail(f"coverage line {n + 1}: {r!r} is not in the index")
for i, (ln, t) in enumerate(units):
    if i not in covered:
        fail(f"spec unit at line {ln} has no coverage line: {t[:60]!r}")
for r in sorted(set(spec_rows) - rows_used):
    fail(f"spec test {r} is used by no coverage line")
for k in range(1, 14):
    if not re.search(rf"^ITEM {k} \S+", plan, re.M):
        fail(f"no `ITEM {k}` line (S4-20 item {k})")
n_items = len(re.findall(r"^\d+\. ", spec[spec.index("## S4-20 "):spec.index("## S4-21 ")], re.M))
if n_items != 13:
    fail(f"S4-20 has {n_items} numbered items, the plan covers 13")
for k in range(1, 10):
    if not re.search(rf"^ERRATUM S4-E{k} \S+", plan, re.M):
        fail(f"no `ERRATUM S4-E{k}` line (S4-18)")
n_err = len(set(re.findall(r"^- \*\*S4-E(\d+)\*\*", spec, re.M)))
if n_err != 9:
    fail(f"S4-18 has {n_err} errata, the plan covers 9")

# ---- 5. FOLLOWUPS dispositions ------------------------------------------------------------
disp = dict(re.findall(r"^DISP (w14s4-[a-z0-9-]+) (applied|parked|closed)\b", plan, re.M))
for h in heads:
    if h not in disp:
        fail(f"FOLLOWUPS entry {h} has no DISP line")
for d in disp:
    if d not in heads:
        fail(f"DISP line names {d}, which is no FOLLOWUPS entry")

# ---- 6. spec edits ------------------------------------------------------------------------
edits = re.findall(r"^EDIT (PE-\d) :: (.*?) :: (.*)$", plan, re.M)
if not edits:
    fail("no EDIT line")
for eid, old, newt in edits:
    co, cn = spec.count(old), spec.count(newt)
    if post:
        if co != 0 or cn < 1:
            fail(f"spec edit {eid} after B0: old x{co}, new x{cn}")
    elif co < 1 or cn != 0:
        fail(f"spec edit {eid} before B0: old x{co}, new x{cn}")

print(f"plan check: {len(idx)} rows, {len(filters)} FILTER, {len(units)} spec units, "
      f"{len([1 for l in cov.split(chr(10)) if l])} coverage lines, {len(heads)} follow-ups, {fails} failure(s)")
sys.exit(1 if fails else 0)
