#!/usr/bin/env python3
"""plan-screens-check.py: machine checks of the screens-plan build plan (static part).

Paths come from the environment (no docs path is written here: ci/code-docs-check.sh):
  PLAN, SPEC, COV, FOLLOWUPS   the plan, the spec, the coverage TSV, the follow-ups file
Run from the repository root (CHANGE and HELPER checks read crates/*/tests/*.rs).
Usage: plan-screens-check.py        exit 0 = all ok, 1 = a FAIL line printed.

Checks:
 1. the spec's TRACE rows (SP-20 table) and the plan's rows (scpp_*, one table row each, five non-empty cells) are
    each the subject of exactly one FILTER name; a FILTER's count equals its names; its step equals the row's step;
    its package and target match the row (a `(gui)` row: mr-gui screens_plan_behaviour; a scpp_regtest_ row:
    refugium-view regtest_screens; every other row: refugium-view screens_plan); every FILTER step has a step heading;
    a CHANGE or HELPER name is a fn in its crate's test file at the current tree;
 2. the coverage TSV: each quote occurs in the spec (whitespace-normalised) and starts on the recorded line; each
    tag is a spec row, a plan row, GATE:<known> or NOT:<owner>; every spec row is used; every SP-14 text id, every
    SP-17 erratum E1..E12 and every SP-19 data row has a line;
 3. FOLLOWUPS: every `screens-plan-*` entry and every `lock-kind-*` entry present in the file is named in the plan;
    the four owed lock-kind names are named in the plan whether or not the file has them yet (a notice then);
 4. the plan has no code fence; its errata table lists E1..E12.
Does not check: whether a row's expectation is what the spec means; a spec sentence the coverage author did not list.
"""
import os, re, sys, glob


def env(k):
    v = os.environ.get(k)
    if not v:
        print("FAIL missing environment variable", k)
        sys.exit(1)
    return v


plan = open(env("PLAN"), encoding="utf-8").read()
spec = open(env("SPEC"), encoding="utf-8").read()
cov = open(env("COV"), encoding="utf-8").read().split("\n")
fol = open(env("FOLLOWUPS"), encoding="utf-8").read()
fails = []


def fail(m):
    fails.append(m)
    print("FAIL", m)


def ok(m):
    print("ok  ", m)


fold = lambda s: re.sub(r"\s+", " ", s).strip()

# ---- spec rows (SP-20) and text ids (SP-14)
s20 = spec[spec.index("## SP-20 TRACE rows"):spec.index("## SP-21")]
spec_rows = []
for m in re.finditer(r"^\| (scp_\w+) \| ([^|]*) \| ([^|]*) \|", s20, re.M):
    if m.group(1) in spec_rows:
        fail("spec row twice: " + m.group(1))
    spec_rows.append(m.group(1))
s14 = spec[spec.index("## SP-14 Texts"):spec.index("## SP-15")]
text_ids = re.findall(r"^\| (T-[A-Z]+-\d+) \|", s14, re.M)
ok("spec holds %d TRACE rows and %d text ids" % (len(spec_rows), len(text_ids)))

# ---- plan rows: `| name [(gui)] | step | expected | red | catches |`
plan_rows = {}   # name -> (gui, step)
spec_in_plan = {}
for ln in plan.split("\n"):
    m = re.match(r"^\| ((?:scpp?)_\w+)( \(gui\))? \|(.*)\|$", ln)
    if not m:
        continue
    name, gui, rest = m.group(1), bool(m.group(2)), m.group(3)
    cells = [c.strip() for c in rest.split("|")]
    if len(cells) != 4 or not all(cells):
        fail("row %s: needs step, expected, RED, catches, all non-empty (got %d cells)" % (name, len(cells)))
        continue
    step = cells[0]
    if name.startswith("scpp_"):
        if name in plan_rows:
            fail("plan row defined twice: " + name)
        plan_rows[name] = (gui, step)
    else:
        if name in spec_in_plan:
            fail("spec row appears twice in the plan's tables: " + name)
        if name not in spec_rows:
            fail("plan table names %s, not a spec row" % name)
        spec_in_plan[name] = (gui, step)
for r in spec_rows:
    if r not in spec_in_plan:
        fail("spec row has no plan table row: " + r)
ok("plan holds %d plan rows and %d spec-row entries" % (len(plan_rows), len(spec_in_plan)))
allrows = dict(plan_rows)
allrows.update(spec_in_plan)

# ---- 1. FILTER / CHANGE / HELPER
used = {}
steps_seen = set()
for ln in plan.split("\n"):
    m = re.match(r"^(FILTER|CHANGE|HELPER) ([A-GP]\d+[ab]?) (\S+) (\S+) (\d+)(?: (.+))?$", ln)
    if not m:
        continue
    kind, step, pkg, tgt, cnt, names = m.groups()
    names = (names or "").split()
    steps_seen.add(step)
    if int(cnt) != len(names):
        fail("%s %s %s: count %s but %d names" % (kind, step, tgt, cnt, len(names)))
    if int(cnt) == 0:
        fail("%s %s: zero count" % (kind, step))
    for n in names:
        if kind in ("CHANGE", "HELPER"):
            src = glob.glob("crates/%s/tests/%s.rs" % (pkg, tgt))
            if not src:
                fail("%s %s: no test file crates/%s/tests/%s.rs" % (kind, step, pkg, tgt))
                continue
            if not re.search(r"^\s*(?:async )?fn %s\b" % re.escape(n), open(src[0], encoding="utf-8").read(), re.M):
                fail("%s %s: no fn %s in %s" % (kind, step, n, src[0]))
            continue
        if n not in allrows:
            fail("FILTER %s names %s, in neither the spec nor the plan" % (step, n))
            continue
        gui, rstep = allrows[n]
        if n.startswith("scpp_regtest_"):
            want = ("refugium-view", "regtest_screens")
        elif gui:
            want = ("mr-gui", "screens_plan_behaviour")
        else:
            want = ("refugium-view", "screens_plan")
        if (pkg, tgt) != want:
            fail("FILTER %s: %s belongs to %s %s, not %s %s" % (step, n, want[0], want[1], pkg, tgt))
        if rstep != step:
            fail("FILTER %s names %s, whose table row says step %s" % (step, n, rstep))
        if n in used:
            fail("%s FILTERed twice (%s and %s)" % (n, used[n], step))
        used[n] = step
missing = [r for r in allrows if r not in used]
if missing:
    fail("rows with no FILTER: " + ", ".join(missing))
else:
    ok("every spec row and plan row is in exactly one FILTER (%d rows)" % len(used))
for st in sorted(steps_seen):
    if not re.search(r"^\*\*%s[ :(.]" % re.escape(st), plan, re.M):
        fail("no step heading for " + st)
ok("%d steps have headings" % len(steps_seen))

# ---- 2. coverage
specl = spec.split("\n")
norm = ""
starts = []
for i, l in enumerate(specl, 1):
    starts.append((len(norm), i))
    norm += fold(l) + " "


def line_of(off):
    ln = 1
    for s, i in starts:
        if s <= off:
            ln = i
        else:
            break
    return ln


GATE = {"errata", "pin", "followups", "changed-tests"}
cov_used = set()
nlines = 0
covered_ids = set()
sec_count = {}
quotes = []
for l in cov:
    if not l.strip() or l.startswith("#"):
        continue
    nlines += 1
    p = l.split("\t")
    if len(p) != 4:
        fail("coverage line with %d columns: %s" % (len(p), l[:60]))
        continue
    line, sec, quote, rows = p
    q = fold(quote)
    quotes.append(q)
    sec_count[sec] = sec_count.get(sec, 0) + 1
    if norm.count(q) < 1:
        fail("coverage quote not in the spec: " + q[:70])
        continue
    if line_of(norm.index(q)) != int(line):
        fail("coverage quote on line %d, recorded %s: %s" % (line_of(norm.index(q)), line, q[:50]))
    m = re.match(r"^\| (T-[A-Z]+-\d+) \|$", q)
    if m:
        covered_ids.add(m.group(1))
    for t in rows.split(","):
        t = t.strip()
        if t in spec_rows:
            cov_used.add(t)
        elif t in plan_rows:
            pass
        elif t.startswith("GATE:"):
            if t[5:] not in GATE:
                fail("unknown GATE tag " + t)
        elif t.startswith("NOT:"):
            if not t[4:].strip():
                fail("empty NOT owner")
        else:
            fail("coverage tag %r on line %s is not a row or owner" % (t, line))
unused = [r for r in spec_rows if r not in cov_used]
if unused:
    fail("spec rows no coverage line uses: " + ", ".join(unused))
nt = [t for t in text_ids if t not in covered_ids]
if nt:
    fail("text ids with no coverage line: " + ", ".join(nt[:12]) + (" ..." if len(nt) > 12 else ""))
for i in range(1, 13):
    if not any(re.match(r"^\*\*E%d " % i, q) for q in quotes):
        fail("no coverage line for erratum E%d" % i)
s19 = spec[spec.index("## SP-19 Tests that change"):spec.index("## SP-20")]
n19 = len(re.findall(r"^\| (?!file:line|---)", s19, re.M))
if sec_count.get("SP-19", 0) != n19:
    fail("SP-19 has %d data rows, coverage has %d SP-19 lines" % (n19, sec_count.get("SP-19", 0)))
if not [f for f in fails if f.startswith(("coverage", "spec rows no", "text ids", "no coverage", "SP-19"))]:
    ok("coverage: %d lines, every spec row used, %d text ids, E1..E12, %d SP-19 rows" % (nlines, len(text_ids), n19))

# ---- 3. FOLLOWUPS
names = re.findall(r"^## ((?:screens-plan|lock-kind)-\S+)", fol, re.M)
for n in names:
    blk = fol.split("## " + n + "\n", 1)[1].split("\n## ")[0]
    mine = n.startswith("screens-plan-") or "screens-plan build" in blk
    if mine and n not in plan:
        fail("FOLLOWUPS %s is not named in the plan" % n)
for n in ("lock-kind-coin-opening", "lock-kind-refresh-recompute", "lock-kind-height-floor", "lock-kind-unordered"):
    if n not in plan:
        fail("owed FOLLOWUPS line %s is not named in the plan" % n)
    if n not in names:
        print("note: %s is not in this branch's follow-ups file yet (on origin/main); built mode requires it" % n)
ok("FOLLOWUPS: %d screens-plan-* and lock-kind-* entries in the file checked against the plan" % len(names))

# ---- 4. slim, errata
if "```" in plan:
    fail("the plan holds a code fence")
else:
    ok("no code fence")
for i in range(1, 13):
    if not re.search(r"^\| E%d \|" % i, plan, re.M):
        fail("errata table lacks E%d" % i)
if not [f for f in fails if "errata table" in f]:
    ok("errata E1..E12 listed")

print("RESULT", "FAIL (%d)" % len(fails) if fails else "ok")
sys.exit(1 if fails else 0)
